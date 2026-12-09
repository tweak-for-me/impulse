//! Wand as a source: the user's WeMod account handed off from Wand, its catalog, trainers, maps, folder and caches.

mod setup;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use blocking::unblock;
use futures::{
    FutureExt, StreamExt,
    channel::mpsc::{self, UnboundedSender},
    future::{self, BoxFuture, Shared},
    stream::{self, BoxStream},
};
use model::{Account, Clear, Failure, FailureKind, Folder, Form, Game, Locale, MapOffer, Offer, Ref, SignIn, Snapshot, SourceId, Store};

use crate::{
    binary,
    catalog::{self, Mark},
    install::{self, files, folder::Setting},
    locale, lock, map, overlay,
    run::Host,
    session::{self, Session, Source, account},
    store,
    texts::*,
    trainer::{self, Stamp, Trainer},
    transport::{self, Transport},
};

type Link = Result<(Arc<Session>, Transport, Source), Failure>;

const MAPS: &str = "maps";
const CATALOG: &str = "catalog";
const TRAINERS: &str = "trainers";
const TRAINER_FILES: &str = "trainer-files";
const BRIDGE: &str = "bridge";
const WEMOD: &str = "wemod.com";
const SIGN_UP: &str = "https://www.wemod.com/join";
// An account made with Google gets its first password here too.
const RESET: &str = "https://www.wemod.com/forgot";

pub struct Wand {
    data_dir: PathBuf,
    transport: Result<Transport, Failure>,
    // Shared by every caller; a failed or rejected connection is tried again by the next. The flag: it refreshes,
    // so a refresh that failed is tried again as one. A sign-in through the form puts its session here.
    session: Arc<Mutex<(Shared<BoxFuture<'static, Link>>, bool)>>,
    folder: Arc<Setting>,
    host: Host,
    marks: catalog::Marks,
    archives: map::Archives,
    // The hotkeys the user changed in Wand, read when a trainer first needs them.
    hotkeys: Shared<BoxFuture<'static, Arc<store::Custom>>>,
}

impl Wand {
    /// The source id of everything it mints.
    pub const SOURCE: &str = crate::SOURCE;
    /// The signers of the DLLs it puts into a game.
    pub const PUBLISHERS: &[&str] = install::PUBLISHERS;

    /// Starts the browser bridge at once: it takes a moment to come up.
    pub fn new(data_dir: PathBuf) -> Self {
        let folder = Arc::new(Setting::load(&data_dir));
        // On some networks WeMod's edge turns away a client that names itself otherwise; the bridge's name too.
        fetch::name_as(WEMOD, install::name_agent(folder.install().as_ref()));
        let transport = Transport::spawn(data_dir.clone()).map_err(|e| {
            log::error!("Transport: {e:#}");
            Failure::from(e)
        });
        // Old copies of our files and ended downloads go once, off this thread.
        let dir = data_dir.clone();
        unblock(move || files::prune(&dir)).detach();
        Self {
            session: Arc::new(Mutex::new((connect(&transport, &data_dir, false), false))),
            host: Host::new(data_dir.clone(), folder.clone()),
            marks: catalog::Marks::default(),
            archives: map::Archives::default(),
            transport,
            folder,
            data_dir,
            hotkeys: async {
                unblock(store::hotkeys).await.map(Arc::new).unwrap_or_else(|e| {
                    log::warn!("Wand's own hotkeys: {e:#}");
                    Arc::default()
                })
            }
            .boxed()
            .shared(),
        }
    }

    fn session(&self) -> Shared<BoxFuture<'static, Link>> {
        let mut guard = lock(&self.session);
        let (link, refreshes) = &mut *guard;
        let refresh = match link.peek() {
            Some(Err(_)) => Some(*refreshes),
            Some(Ok((session, ..))) if session.needs_refresh() => Some(true),
            _ => None,
        };
        if let Some(refresh) = refresh {
            (*link, *refreshes) = (connect(&self.transport, &self.data_dir, refresh), refresh);
        }
        link.clone()
    }
}

impl model::Source for Wand {
    fn id(&self) -> SourceId {
        crate::source()
    }

    fn bundled(&self) -> bool {
        true
    }

    fn name(&self) -> model::Text {
        model::Text::Plain(install::NAME.to_owned())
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
                Err(failure) => return send(&tx, SignIn::Failed(failure)),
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
        Some(Form { sign_up: SIGN_UP.to_owned(), reset: RESET.to_owned(), notes })
    }

    fn log_in(&self, login: String, password: String) -> BoxStream<'static, SignIn> {
        let (transport, dir, link) = (self.transport.clone(), self.data_dir.clone(), self.session.clone());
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
            let session = match signed.await {
                Ok(session) => Arc::new(session),
                Err(e) => {
                    log::warn!("sign-in: {e:#}");
                    return send(&tx, SignIn::Failed(Failure::from(e)));
                }
            };
            log::info!("Session: new from the sign-in form, expires in {} d", session.expires_in().as_secs() / 86_400);
            let ready: Link = Ok((session.clone(), transport.clone(), Source::Wand));
            *lock(&link) = (future::ready(ready).boxed().shared(), false);
            send(&tx, SignIn::Cleared);
            announce(&session, &transport, &dir, &tx).await;
        })
    }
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

impl model::Games for Wand {
    fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>> {
        let (dir, marks) = (self.data_dir.clone(), self.marks.clone());
        channel(|tx| async move {
            let cached = {
                let (dir, marks) = (dir.clone(), marks.clone());
                unblock(move || catalog::cached(&dir, &marks)).await
            };
            let have_copy = cached.is_some();
            send(&tx, Snapshot::Cached(cached));
            match unblock(move || catalog::refresh(&dir, have_copy, &marks)).await {
                Ok(Some(games)) => {
                    log::info!("catalog updated");
                    send(&tx, Snapshot::Fresh(Ok(games)));
                }
                Ok(None) => log::debug!("catalog is up to date"),
                Err(e) => {
                    log::warn!("catalog not refreshed: {e:#}");
                    send(&tx, Snapshot::Fresh(Err(e.into())));
                }
            }
        })
    }
}

impl model::Overlays for Wand {
    fn enter(&self, game: &Ref, process: &model::Process) -> Result<model::Canvas, Failure> {
        overlay::enter(&self.marks, &self.folder, game, process).map_err(Failure::from)
    }
}

impl model::Trainers for Wand {
    /// The API is asked only when the disk copy is missing or was fetched for another trainer, build or locale.
    fn trainer(
        &self,
        offer: &Offer,
        build: Option<u32>,
        locale: &Locale,
        version: Option<&str>,
    ) -> BoxStream<'static, Snapshot<model::Trainer>> {
        let stamp = Stamp::new(offer.revision.clone(), build, version, locale::served(locale).to_owned());
        let version = version.map(str::to_owned);
        // A trainer's id is its game's.
        let (dir, id, session, host) = (self.data_dir.clone(), offer.id.id().to_owned(), self.session(), self.host.clone());
        let (hotkeys, mark) = (self.hotkeys.clone(), self.marks.of(offer.id.id()));
        channel(|tx| async move {
            let copy = {
                let (dir, id, version) = (dir.clone(), id.clone(), version.clone());
                unblock(move || trainer::cached(&dir, &id, version.as_deref())).await
            };
            let custom = hotkeys.await;
            let custom = custom.get(&*id);
            let snapshot = |trainer| snapshot(trainer, &host, custom, mark);
            let fresh = copy.as_ref().is_some_and(|(_, found)| *found == stamp);
            send(&tx, Snapshot::Cached(copy.map(|(trainer, _)| snapshot(trainer))));
            if fresh {
                return;
            }
            let fetched = async {
                let (session, transport, _) = session.await?;
                trainer::fetch(&session, &transport, &dir, &id, version.as_deref(), stamp).await
            }
            .await;
            if let Err(e) = &fetched {
                log::warn!("trainer {id}: {e:#}");
            }
            send(&tx, Snapshot::Fresh(fetched.map(snapshot).map_err(Failure::from)));
        })
    }

    /// Asked of the API each time: the list is short, and the menu that shows it opens rarely.
    fn versions(&self, offer: &Offer, _locale: &Locale) -> BoxFuture<'static, Result<Vec<model::TrainerVersion>, Failure>> {
        let (id, session) = (offer.id.id().to_owned(), self.session());
        async move {
            let (session, transport, _) = session.await?;
            trainer::history(&session, &transport, &id).await.map_err(|e| {
                log::warn!("trainer {id} history: {e:#}");
                Failure::from(e)
            })
        }
        .boxed()
    }
}

impl model::Maps for Wand {
    /// The API is asked only when the disk copy is missing or was fetched for another revision or locale.
    fn map(&self, offer: &MapOffer, locale: &Locale) -> BoxStream<'static, Snapshot<model::Map>> {
        let (dir, offer, session) = (self.data_dir.clone(), offer.clone(), self.session());
        let served = locale::served(locale);
        channel(|tx| async move {
            let mut copy = {
                let (dir, id) = (dir.clone(), offer.id.id().to_owned());
                unblock(move || map::cached(&dir, &id)).await
            };
            let fresh = copy.as_ref().is_some_and(|copy| copy.stamp == offer.revision && copy.locale == served);
            let mut icons = copy.as_mut().and_then(|copy| copy.icons.take());
            send(&tx, Snapshot::Cached(copy.map(|copy| copy.map)));
            if !fresh {
                let mut fetched = async {
                    let (session, transport, _) = session.await?;
                    map::fetch(&session, &transport, &dir, offer.id.id(), offer.revision.clone(), served).await
                }
                .await;
                if let Err(e) = &fetched {
                    log::warn!("map {}: {e:#}", offer.id);
                }
                if let Ok(copy) = &mut fetched {
                    icons = copy.icons.take();
                }
                send(&tx, Snapshot::Fresh(fetched.map(|copy| copy.map).map_err(Failure::from)));
            }
            if let Some(icons) = icons
                && let Some(map) = unblock(move || icons.download(&dir)).await
            {
                send(&tx, Snapshot::Fresh(Ok(map)));
            }
        })
    }
}

impl model::AccountMaps for Wand {
    fn account_map(&self, map: &Ref) -> BoxFuture<'static, Result<model::AccountMap, Failure>> {
        let (id, session) = (map.id().to_owned(), self.session());
        async move {
            let (session, transport, _) = session.await?;
            map::account(&session, &transport, &id).await.map_err(|e| {
                log::warn!("map {id} account: {e:#}");
                Failure::from(e)
            })
        }
        .boxed()
    }
}

/// The tiles of the maps kept in PMTiles archives.
impl model::Downloads for Wand {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        self.archives.tile(url)
    }
}

impl model::Folders for Wand {
    fn folders(&self) -> BoxFuture<'static, Vec<Folder>> {
        let folder = self.folder.clone();
        unblock(move || vec![folder.folder()]).boxed()
    }

    // Wand has one folder.
    fn set_folder(&self, _id: &Ref, path: PathBuf) -> BoxFuture<'static, Folder> {
        let (folder, call) = (self.folder.clone(), self.folder.call());
        unblock(move || folder.set(call, path)).boxed()
    }
}

impl model::Caches for Wand {
    fn stores(&self) -> BoxFuture<'static, Vec<Store>> {
        let dir = self.data_dir.clone();
        unblock(move || {
            let id = |id| Ref::new(&crate::source(), id);
            let store = |store, name, hint, bytes, clear| Store { id: id(store), name: text(name), hint: text(hint), bytes, clear };
            let (profile, asked) = transport::profile(&dir);
            vec![
                store(MAPS, STORE_MAPS, STORE_MAPS_HINT, map::size(&dir), Clear::Now),
                store(CATALOG, STORE_CATALOG, STORE_CATALOG_HINT, catalog::size(&dir) + account::size(&dir), Clear::Now),
                store(TRAINERS, STORE_TRAINERS, STORE_TRAINERS_HINT, trainer::size(&dir), Clear::Now),
                store(TRAINER_FILES, STORE_TRAINER_FILES, STORE_TRAINER_FILES_HINT, binary::size(&dir), Clear::Now),
                store(BRIDGE, STORE_BROWSER, STORE_BROWSER_HINT, profile, Clear::NextStart { asked }),
            ]
        })
        .boxed()
    }

    fn clear(&self, id: &Ref) -> BoxFuture<'static, ()> {
        let (dir, id) = (self.data_dir.clone(), id.id().to_owned());
        unblock(move || match id.as_str() {
            MAPS => map::forget(&dir),
            CATALOG => {
                catalog::forget(&dir);
                account::forget(&dir);
            }
            TRAINERS => trainer::forget(&dir),
            TRAINER_FILES => binary::forget(&dir),
            BRIDGE => transport::clear_profile_on_start(&dir),
            _ => {}
        })
        .boxed()
    }
}

/// The cheat list with a runner for exactly its plan.
/// `custom` holds the hotkeys the user changed in Wand for this game.
fn snapshot(trainer: Trainer, host: &Host, custom: Option<&HashMap<String, store::Slots>>, mark: Mark) -> model::Trainer {
    let mut trainer = trainer.into_model(|load| host.runner(load));
    // A title's map flags say it too: many blueprints leave their own bits out.
    trainer.location |= mark.live;
    trainer.teleport |= mark.teleport;
    if let Some(custom) = custom {
        store::customize(&mut trainer.cheats, custom);
    }
    trainer
}

fn connect(transport: &Result<Transport, Failure>, data_dir: &Path, refresh: bool) -> Shared<BoxFuture<'static, Link>> {
    let (transport, dir) = (transport.clone(), data_dir.to_owned());
    async move {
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
            Source::Wand => "new from Wand",
        };
        let days = session.expires_in().as_secs().saturating_add(43_200) / 86_400;
        log::info!("Session: {how}, expires in {days} d");
        Ok((Arc::new(session), transport, source))
    }
    .boxed()
    .shared()
}

/// A stream of what `body` sends; polling the stream runs the body.
fn channel<T, F>(body: impl FnOnce(UnboundedSender<T>) -> F) -> BoxStream<'static, T>
where
    T: Send + 'static,
    F: Future<Output = ()> + Send + 'static,
{
    let (tx, rx) = mpsc::unbounded();
    stream::select(rx.map(Some), stream::once(body(tx)).map(|()| None)).filter_map(future::ready).boxed()
}

// The receiver is gone only when nobody listens any more.
fn send<T>(tx: &UnboundedSender<T>, item: T) {
    let _ = tx.unbounded_send(item);
}
