//! Wand as a source: the user's WeMod account handed off from Wand, its catalog, trainers, maps, folder and caches.

mod account;
mod setup;

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use blocking::unblock;
use futures::{
    FutureExt,
    channel::mpsc::UnboundedSender,
    future::{BoxFuture, Shared},
    stream::BoxStream,
};
use model::{Clear, Failure, Folder, Game, Locale, MapOffer, Offer, Ref, Snapshot, SourceId, Store, channel};
use parking_lot::Mutex;

use crate::{
    binary,
    catalog::{self, Mark},
    install::{self, files, folder::Setting},
    locale, map, overlay,
    run::Host,
    session, store,
    texts::*,
    trainer::{self, Stamp, Trainer},
    transport::{self, Transport},
};
use account::Connection;

const MAPS: &str = "maps";
const CATALOG: &str = "catalog";
const TRAINERS: &str = "trainers";
const TRAINER_FILES: &str = "trainer-files";
const BRIDGE: &str = "bridge";
const WEMOD: &str = "wemod.com";

pub struct Wand {
    data_dir: PathBuf,
    transport: Result<Transport, Failure>,
    connection: Arc<Mutex<Connection>>,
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

    /// Starts the browser bridge at once: it takes a moment to come up.
    pub fn new(data_dir: PathBuf) -> Self {
        let folder = Arc::new(Setting::load(&data_dir));
        // On some networks WeMod's edge turns away a client that names itself otherwise; the bridge's name too.
        fetch::name_as(WEMOD, install::name_agent(folder.install().as_ref()));
        let transport = Transport::shared(data_dir.clone()).map_err(|e| {
            log::error!("Transport: {e:#}");
            Failure::from(e)
        });
        // Old copies of our files and ended downloads go once, off this thread.
        let dir = data_dir.clone();
        unblock(move || files::prune(&dir)).detach();
        Self {
            connection: Arc::new(Mutex::new(Connection::open(&transport, &data_dir, false))),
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

    /// What the user turns on or off as an engine.
    pub fn engine() -> model::Engine {
        let (name, tag, hint, about) = (app_text(ENGINE), app_text(ENGINE_TAG), app_text(ENGINE_HINT), app_text(ENGINE_ABOUT));
        let needs = ENGINE_NEEDS.map(app_text).into();
        model::Engine { id: crate::engine(), source: crate::source(), name, tag, hint, about, needs }
    }

    /// Turned off: the bridge lets its browser go and fails what waits on it; what this asks after fails at once.
    pub fn retire(&self) {
        if let Ok(transport) = &self.transport {
            transport.close();
        }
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

/// The tiles of the maps kept in PMTiles archives, and the pictures of games' icon fonts.
impl model::Downloads for Wand {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        map::picture(&self.data_dir, url).unwrap_or_else(|| self.archives.tile(url))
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
                store(CATALOG, STORE_CATALOG, STORE_CATALOG_HINT, catalog::size(&dir) + session::account::size(&dir), Clear::Now),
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
                session::account::forget(&dir);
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

// The receiver is gone only when nobody listens any more.
fn send<T>(tx: &UnboundedSender<T>, item: T) {
    let _ = tx.unbounded_send(item);
}
