use std::{
    fs,
    net::TcpListener,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use blocking::unblock;
use futures::FutureExt;
use model::{Consent, Failure, FailureKind};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use ureq::Agent;

use crate::{
    http::{self, Answer, Reply, failed},
    oauth,
    service::Service,
};

/// An access token is renewed this long before Google says it ends.
const MARGIN: Duration = Duration::from_secs(60);
/// How long the user has to agree in the browser.
const CONSENT_WAIT: Duration = Duration::from_secs(300);

/// The sign-in and every call made with it.
pub(crate) struct Inner {
    pub service: Service,
    file: PathBuf,
    state: Mutex<State>,
    /// One renewal at a time: the others then find the new token.
    renewal: Mutex<()>,
    /// A sign-in or sign-out changes the state and the file together, never two at once.
    transition: Mutex<()>,
}

/// What stays between runs: enough to ask Google for a new access token. Only on disk sealed for this Windows user.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Saved {
    pub refresh_token: String,
    pub email: String,
}

#[derive(Default)]
struct State {
    saved: Option<Saved>,
    access: Option<(String, Instant)>,
    /// Counts the sign-ins and sign-outs: a call that began under one never goes on under another (another account's).
    epoch: u64,
}

/// Ends the wait for the browser when the sign-in's future is dropped.
struct Stop(Arc<AtomicBool>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub(crate) fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

impl Inner {
    pub fn open(service: Service, file: PathBuf) -> Self {
        let state = State { saved: disk::read_sealed(&file), ..State::default() };
        Self { service, file, state: Mutex::new(state), renewal: Mutex::new(()), transition: Mutex::new(()) }
    }

    pub fn account(&self) -> Option<String> {
        self.state.lock().saved.as_ref().map(|saved| saved.email.clone())
    }

    /// What a call that starts now is bound to.
    pub fn epoch(&self) -> u64 {
        self.state.lock().epoch
    }

    fn signed_out() -> Failure {
        failed(FailureKind::SignedOut, "the sign-in changed")
    }

    /// The access token of the sign-in `epoch` names; renewed when it ended.
    fn token(&self, epoch: u64) -> Result<String, Failure> {
        // The token while it lasts, else the sign-in to renew it with.
        let held = || {
            let state = self.state.lock();
            if state.epoch != epoch {
                return Err(Self::signed_out());
            }
            let token = state.access.as_ref().filter(|(_, until)| Instant::now() < *until).map(|(token, _)| token.clone());
            let saved = token.is_none().then(|| state.saved.clone()).flatten();
            Ok((token, saved))
        };
        if let (Some(token), _) = held()? {
            return Ok(token);
        }
        let _one = self.renewal.lock();
        let saved = match held()? {
            (Some(token), _) => return Ok(token),
            (None, saved) => saved.ok_or_else(Self::signed_out)?,
        };
        match oauth::refresh(&self.service, &saved.refresh_token) {
            Ok(tokens) => {
                let mut state = self.state.lock();
                if state.epoch != epoch {
                    return Err(Self::signed_out());
                }
                state.access = Some((tokens.access_token.clone(), Instant::now() + Self::lasts(&tokens)));
                Ok(tokens.access_token)
            }
            Err(failure) => {
                // Google no longer honors it: asking again would never work. Not a sign-in made since.
                if failure.kind == FailureKind::SignedOut {
                    self.forget(Some(epoch));
                }
                Err(failure)
            }
        }
    }

    fn lasts(tokens: &oauth::Tokens) -> Duration {
        Duration::from_secs(tokens.expires_in).saturating_sub(MARGIN)
    }

    /// Ends the sign-in, only the one `only` names when given. What was kept.
    fn forget(&self, only: Option<u64>) -> Option<Saved> {
        let _alone = self.transition.lock();
        let saved = {
            let mut state = self.state.lock();
            if only.is_some_and(|epoch| epoch != state.epoch) {
                return None;
            }
            state.epoch += 1;
            state.access = None;
            state.saved.take()
        };
        if let Err(e) = disk::found(fs::remove_file(&self.file)) {
            log::warn!("the sign-in file not removed: {e}");
        }
        saved
    }

    /// A call of the sign-in `epoch` names with its access token: renewed once on a 401, retried after a pause while the
    /// service is busy.
    pub fn call(&self, epoch: u64, request: impl Fn(&Agent, &str) -> Result<Answer, ureq::Error>) -> Result<Reply, Failure> {
        http::read(self.answer(epoch, request)?)
    }

    /// `call`, its good answer's body unread: the caller streams it.
    pub fn answer(&self, epoch: u64, request: impl Fn(&Agent, &str) -> Result<Answer, ureq::Error>) -> Result<Answer, Failure> {
        let (mut renewed, mut waits) = (false, self.service.retry_ms.iter());
        loop {
            let token = self.token(epoch)?;
            let answer = http::send(|agent| request(agent, &token))?;
            if answer.status().is_success() {
                return Ok(answer);
            }
            let reply = http::read(answer)?;
            if reply.status == 401 && !renewed {
                renewed = true;
                let mut state = self.state.lock();
                if state.epoch == epoch {
                    state.access = None;
                }
            } else if http::busy(&reply)
                && let Some(ms) = waits.next()
            {
                thread::sleep(Duration::from_millis(*ms));
            } else {
                return Err(http::failure(reply.status, &reply.body));
            }
        }
    }

    pub fn sign_in(self: &Arc<Self>) -> Result<Consent, Failure> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| failed(FailureKind::Internal, format!("listen: {e}")))?;
        let port = listener.local_addr().map_err(|e| failed(FailureKind::Internal, format!("listen: {e}")))?.port();
        let redirect = format!("http://127.0.0.1:{port}");
        let (verifier, state) = (oauth::random(32), oauth::random(16));
        let url = oauth::consent_url(&self.service, &redirect, &oauth::challenge(&verifier), &state);
        let (inner, cancel) = (self.clone(), Arc::new(AtomicBool::new(false)));
        let stop = Stop(cancel.clone());
        let done = async move {
            let _stop = stop;
            unblock(move || inner.agreed(&listener, &state, &verifier, &redirect, &cancel)).await
        };
        Ok(Consent { url, done: done.boxed() })
    }

    /// Waits for the browser, trades its code for the tokens and keeps them. The account's address.
    fn agreed(&self, listener: &TcpListener, state: &str, verifier: &str, redirect: &str, cancel: &AtomicBool) -> Result<String, Failure> {
        let code = oauth::wait_for_code(listener, state, cancel, CONSENT_WAIT)?;
        let tokens = oauth::exchange(&self.service, &code, verifier, redirect)?;
        // Google lets the user untick a permission and still go on.
        if !tokens.scope.split(' ').any(|scope| scope == oauth::DRIVE_SCOPE) {
            return Err(failed(FailureKind::Refused, "the folder permission was not given"));
        }
        let refresh_token = tokens.refresh_token.clone().ok_or_else(|| failed(FailureKind::Internal, "no refresh token"))?;
        // The address names the account whose store the app's records are about: without it nothing is kept.
        let email = tokens.id_token.as_deref().and_then(oauth::email_of).ok_or_else(|| failed(FailureKind::Refused, "no address came"))?;
        let saved = Saved { refresh_token, email: email.clone() };
        let _alone = self.transition.lock();
        // The user gave up while Google was answering: no sign-in comes of it. Checked under the lock, so a
        // sign-out that follows the give-up cannot come before the sign-in it meant to end.
        if cancel.load(Ordering::Relaxed) {
            return Err(failed(FailureKind::Refused, "the sign-in was given up"));
        }
        disk::write_sealed(&self.file, &saved).map_err(|e| failed(FailureKind::Internal, format!("keep the sign-in: {e:#}")))?;
        let mut state = self.state.lock();
        state.epoch += 1;
        state.access = Some((tokens.access_token.clone(), Instant::now() + Self::lasts(&tokens)));
        state.saved = Some(saved);
        Ok(email)
    }

    pub fn sign_out(&self) {
        if let Some(saved) = self.forget(None)
            && let Err(failure) = oauth::revoke(&self.service, &saved.refresh_token)
        {
            log::warn!("the sign-in not revoked: {failure}");
        }
    }
}
