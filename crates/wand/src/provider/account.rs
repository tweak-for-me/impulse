//! `model::Accounts` for Wand: the session every ask shares, and signing in, with Wand's own sign-in or through the form.

use std::{path::Path, sync::Arc};

use blocking::unblock;
use futures::{
    FutureExt,
    channel::mpsc::UnboundedSender,
    future::{self, BoxFuture, Shared},
    stream::BoxStream,
};
use model::{Account, Failure, FailureKind, Form, SignIn, channel};

use parking_lot::Mutex;

use super::{Wand, send};
use crate::{
    session::{self, Session, Source, account},
    store,
    texts::{FORM_GOOGLE, FORM_WINE, LOGIN_UNFINISHED, text},
    transport::Transport,
};

const SIGN_UP: &str = "https://www.wemod.com/join";
// An account made with Google gets its first password here too.
const RESET: &str = "https://www.wemod.com/forgot";

type Link = Result<(Arc<Session>, Transport, Source), Failure>;

/// Shared by every caller; a failed or rejected one is tried again by the next. A sign-in through the form puts its
/// session here.
pub(super) struct Connection {
    link: Shared<BoxFuture<'static, Link>>,
    /// It refreshes the session: failed, it is tried again as a refresh.
    refreshes: bool,
}

impl Connection {
    pub(super) fn open(transport: &Result<Transport, Failure>, data_dir: &Path, refresh: bool) -> Self {
        let (transport, dir) = (transport.clone(), data_dir.to_owned());
        let link = async move {
            let transport = transport?;
            let (session, source) = session::connect(&transport, dir, refresh).await.map_err(|e| {
                let failure = Failure::from(e);
                // No Wand, no sign-in or no network is the user's setup, not a fault.
                match failure.kind {
                    FailureKind::Internal => log::error!("Session: {failure}"),
                    _ => log::warn!("Session: {failure}"),
                }
                failure
            })?;
            let how = match source {
                Source::Restored => "restored",
                Source::Refreshed => "refreshed",
                Source::Wand => "Wand's",
            };
            log::info!("Session: {how}, expires in {} h", session.expires_in().as_secs() / 3600);
            Ok((Arc::new(session), transport, source))
        }
        .boxed()
        .shared();
        Self { link, refreshes: refresh }
    }
}

impl Wand {
    pub(super) fn session(&self) -> Shared<BoxFuture<'static, Link>> {
        let mut connection = self.connection.lock();
        let again = match connection.link.peek() {
            Some(Err(_)) => Some(connection.refreshes),
            Some(Ok((session, ..))) if session.needs_refresh() => Some(true),
            _ => None,
        };
        if let Some(refresh) = again {
            *connection = Connection::open(&self.transport, &self.data_dir, refresh);
        }
        connection.link.clone()
    }
}

impl model::Accounts for Wand {
    fn sign_in(&self) -> BoxStream<'static, SignIn> {
        let (session, dir) = (self.session(), self.data_dir.clone());
        channel(|tx| async move {
            let cached = {
                let dir = dir.clone();
                unblock(move || account::cached(&dir)).await
            };
            let had_cached = cached.is_some();
            let known = cached.as_ref().is_some_and(|(_, fresh)| *fresh);
            if let Some((account, _)) = cached {
                send(&tx, SignIn::Account(Account { name: account.username }));
            }
            let (session, transport, source) = match session.await {
                Ok(link) => link,
                Err(failure) => {
                    let out = unblock(move || session::is_out(&dir)).await;
                    return send(&tx, if out { SignIn::Out } else { SignIn::Failed(failure) });
                }
            };
            // A new session from Wand may be another account than the one kept.
            if known && !matches!(source, Source::Wand) {
                return;
            }
            if had_cached && matches!(source, Source::Wand) {
                send(&tx, SignIn::Cleared);
            }
            announce(&session, &transport, &dir, &tx).await;
        })
    }

    fn form(&self) -> Option<Form> {
        // Under Wine Wand does not run, but its sign-in copied from Windows does.
        let notes = [FORM_GOOGLE].into_iter().chain(agent::wine().then_some(FORM_WINE)).map(text).collect();
        Some(Form { sign_up: SIGN_UP.to_owned(), reset: RESET.to_owned(), notes, app: store::has_profile() })
    }

    fn log_in(&self, login: String, password: String) -> BoxStream<'static, SignIn> {
        let (transport, dir, connection) = (self.transport.clone(), self.data_dir.clone(), self.connection.clone());
        channel(|tx| async move {
            let transport = match transport {
                Ok(transport) => transport,
                Err(failure) => return send(&tx, SignIn::Failed(failure)),
            };
            let asked = {
                let tx = tx.clone();
                move || send(&tx, SignIn::Confirming(true))
            };
            let signed = async {
                let turnstile = transport.challenge(asked).await.map_err(unfinished)?;
                send(&tx, SignIn::Confirming(false));
                session::log_in(&transport, dir.clone(), &login, &password, &turnstile).await
            };
            taken(signed.await, "the sign-in form", transport.clone(), &connection, &dir, &tx).await;
        })
    }

    fn adopt(&self) -> BoxStream<'static, SignIn> {
        let (transport, dir, connection) = (self.transport.clone(), self.data_dir.clone(), self.connection.clone());
        channel(|tx| async move {
            match transport {
                Ok(transport) => taken(session::adopt(dir.clone()).await, "Wand, as asked", transport, &connection, &dir, &tx).await,
                Err(failure) => send(&tx, SignIn::Failed(failure)),
            }
        })
    }

    fn sign_out(&self) -> BoxFuture<'static, Result<(), Failure>> {
        let (transport, dir, connection) = (self.transport.clone(), self.data_dir.clone(), self.connection.clone());
        unblock(move || {
            session::sign_out(&dir)?;
            // The session in use goes too: whoever asks next is told there is none.
            *connection.lock() = Connection::open(&transport, &dir, false);
            log::info!("Session: signed out");
            Ok(())
        })
        .boxed()
    }
}

/// A session the user asked for: every ask shares it from now on.
async fn taken(
    session: anyhow::Result<Session>,
    from: &str,
    transport: Transport,
    connection: &Mutex<Connection>,
    dir: &Path,
    tx: &UnboundedSender<SignIn>,
) {
    let session = match session {
        Ok(session) => Arc::new(session),
        Err(e) => {
            log::warn!("sign-in: {e:#}");
            return send(tx, SignIn::Failed(Failure::from(e)));
        }
    };
    log::info!("Session: new from {from}, expires in {} h", session.expires_in().as_secs() / 3600);
    let ready: Link = Ok((session.clone(), transport.clone(), Source::Wand));
    *connection.lock() = Connection { link: future::ready(ready).boxed().shared(), refreshes: false };
    send(tx, SignIn::Cleared);
    announce(&session, &transport, dir, tx).await;
}

/// The session's account; one the service refuses at once is no session after all.
async fn announce(session: &Session, transport: &Transport, dir: &Path, tx: &UnboundedSender<SignIn>) {
    match account::fetch(session, transport, dir).await {
        Ok(account) => send(tx, SignIn::Account(Account { name: account.username })),
        Err(e) => {
            log::warn!("account: {e:#}");
            let failure = Failure::from(e);
            if failure.kind == FailureKind::SignedOut {
                send(tx, SignIn::Failed(failure));
            }
        }
    }
}

/// A check that never gave a token: the bridge's own mark (no browser) stays.
fn unfinished(e: anyhow::Error) -> anyhow::Error {
    let e = e.context("security check");
    match e.downcast_ref::<Failure>() {
        Some(failure) if failure.kind == FailureKind::NoBrowser => e,
        _ => e.context(Failure::new(FailureKind::Offline).saying(text(LOGIN_UNFINISHED))),
    }
}
