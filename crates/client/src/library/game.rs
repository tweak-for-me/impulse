//! A game of the list: its install, its record, the trainer in use, and what follows from them.

use std::{mem, path::Path, sync::Arc};

use launchers::{Found, Store};
use model::{EngineId, Image, Install, MapOffer, Match, Offer, Origin, Ref, SourceId, StoreId};

use super::{Choice, GameId, Tab};

#[derive(Clone, Copy, PartialEq)]
pub enum Support {
    Ready,
    /// The installed build is newer than the trainer knows.
    UpdatePending,
    /// There is a trainer, but the game version could not be read.
    Unverified,
    /// The trainer names no builds, so none is checked.
    NotChecked,
    NoTrainer,
}

/// What a trainer copy was asked for: it is asked for again when any of it changes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Stamp {
    /// The trainer in use, its own record's or the one the user chose.
    pub trainer: Option<Ref>,
    pub revision: Option<String>,
    /// The installed build.
    pub build: Option<u32>,
    /// The release the user chose, in place of the one that fits the build; set by whoever asks, never by the library.
    pub version: Option<String>,
}

#[derive(Clone)]
pub struct Game {
    pub id: GameId,
    /// Original spelling; the text role controls capitalization.
    pub name: Arc<str>,
    /// Lower-case display name, then the launcher's label if different, one per line.
    pub search: String,
    /// The launcher's name in upper case; `None` for a picked executable.
    pub store: Option<Arc<str>>,
    pub support: Support,
    pub mods: u32,
    pub stamp: Stamp,
    /// Portrait, 2:3.
    pub cover: Option<Image>,
    pub hero: Option<Image>,
    /// The banner's when the hero does not load.
    pub spare: Option<Image>,
    pub thumbnail: Option<Image>,
    /// The catalog's record it shows, for asking for the trainer and the maps; `None`: no catalog names the install.
    pub record: Option<Arc<model::Game>>,
    /// The engine in use; `None` until the list resolved it: its own trainer's.
    pub engine: Option<EngineId>,
    /// What it has of each engine.
    pub tabs: Vec<Tab>,
    /// The title's releases with a trainer, one per trainer (`others`).
    pub releases: Vec<Release>,
    /// The records of its installs that are different editions, and those with an edition's file; none for one game.
    pub parts: Vec<Arc<model::Game>>,
    /// The edition the user picked, by its file; it may be gone from the install. Read by `Library::select`.
    pub picked: Option<Arc<str>>,
    /// The program its trainers attach to in place of the one each names, by its file name, as the user chose.
    pub process: Option<Arc<str>>,
    /// The install in use, with the records it is: a launcher's, or an executable the user picked; `None` for a
    /// catalog game (`browse`).
    pub install: Option<Found>,
    /// The other one, when the game has both.
    pub other: Option<Found>,
    /// The install's page in its launcher: the launcher's name and the URI.
    pub page: Option<(&'static str, String)>,
    /// Where to get a game not installed: a page per store of the title (`browse`).
    pub stores: Vec<(&'static Store, String)>,
}

impl Game {
    pub fn installed(&self) -> bool {
        self.install.is_some()
    }

    pub fn record_id(&self) -> Option<&Ref> {
        self.record.as_ref().map(|record| &record.id)
    }

    /// What it has of the engine in use.
    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|tab| Some(&tab.engine) == self.engine.as_ref())
    }

    /// The trainer used there instead of its own, as the user chose (`Library::relink`).
    pub fn trainer_from(&self) -> Option<&Choice> {
        self.choice_for(self.engine.as_ref()?)
    }

    /// Its record's maps.
    pub fn maps(&self) -> &[MapOffer] {
        self.record.as_ref().map_or(&[], |record| &record.maps)
    }

    /// The folder of the install in use.
    pub fn location(&self) -> Option<&Path> {
        self.install.as_ref().map(|found| found.install.location.as_path())
    }

    /// What the trainer's record reads of the install in use.
    pub fn matched(&self) -> Option<&Match> {
        self.matched_in(self.install.as_ref()?)
    }

    pub fn install_in_use(&self) -> Option<&Install> {
        Some(&self.install.as_ref()?.install)
    }

    /// The file its trainer needs and the install in use lacks (`Found::unread`).
    pub fn unread(&self) -> Option<&str> {
        self.install.as_ref()?.unread.as_deref()
    }

    pub(super) fn launcher_install(&self) -> Option<&Found> {
        [&self.install, &self.other].into_iter().flatten().find(|found| !found.install.origin.is_picked())
    }

    pub(super) fn launcher_ids(&self) -> impl Iterator<Item = (&model::Game, &StoreId)> + Clone {
        let pair = self.record.as_deref().zip(self.launcher_install());
        pair.into_iter().flat_map(|(record, found)| store_ids(found).map(move |id| (record, id)))
    }

    /// The records its installs are.
    pub(super) fn matches(&self) -> impl Iterator<Item = &Match> {
        [&self.install, &self.other].into_iter().flatten().flat_map(|found| &found.matches)
    }

    /// The trainer in use: the chosen one, else its own when the engine in use is its own's.
    pub fn offer(&self) -> Option<&Offer> {
        match &self.engine {
            Some(engine) => self.offer_for(engine),
            None => self.record.as_ref()?.trainer.as_ref(),
        }
    }

    /// An engine's tab chosen with no trainer has none, whatever another engine offers.
    pub fn trained(&self) -> bool {
        self.offer().is_some() && self.support != Support::NoTrainer
    }

    /// Whether the source of the trainer in use gave it up.
    pub fn retired(&self) -> bool {
        self.offer().is_some_and(|offer| offer.retired)
    }

    /// Whether the trainer in use is to be updated for the installed build: a retired one never is.
    pub fn update_pending(&self) -> bool {
        self.support == Support::UpdatePending && !self.retired()
    }

    /// What a trainer link names for the trainer in use: its record, else the import's offer; `None` without one.
    pub fn trainer_link(&self) -> Option<&Ref> {
        match self.trainer_from() {
            Some(from) => Some(from.names()),
            None => self.record.as_ref().filter(|_| self.offer().is_some()).map(|record| &record.id),
        }
    }

    pub(super) fn switch(&mut self) {
        if let (Some(install), Some(other)) = (&mut self.install, &mut self.other) {
            mem::swap(install, other);
            self.picked = None;
            self.judge();
        }
    }

    /// Forgets the picked executable. `false`: it was the only install.
    pub(super) fn unpick(&mut self) -> bool {
        if self.install.as_ref().is_some_and(|found| found.install.origin.is_picked()) {
            let Some(launcher) = self.other.take() else { return false };
            self.install = Some(launcher);
            self.picked = None;
            self.judge();
        }
        self.other = None;
        true
    }

    /// What follows from the install and the trainer in use: the store, the build's support, the mods, the stamp.
    pub(super) fn judge(&mut self) {
        (self.support, self.mods, self.stamp) = self.verdict(self.offer(), self.trainer_from());
        let launcher = self.install.as_ref().map(|found| self.launcher(found));
        self.store = launcher.map_or_else(|| self.record.as_deref().map(|record| store_of(record).into()), |id| id.map(store_name));
        self.page = launcher.flatten().and_then(launchers::page);
    }
}

/// Another record of a game's title, whose trainer the game may use instead of its own.
#[derive(Clone)]
pub struct Release {
    pub record: Arc<model::Game>,
    /// Its store and edition, as the app prints them.
    pub store: Arc<str>,
}

impl Release {
    pub(super) fn of(record: &model::Game) -> Self {
        Self { store: release_of(record).into(), record: Arc::new(record.clone()) }
    }
}

/// The launcher ids `found`'s folder is recorded under: its own, its aliases, the other launchers' there.
pub(super) fn store_ids(found: &Found) -> impl Iterator<Item = &StoreId> + Clone {
    let install = &found.install;
    let others = found.matches.iter().filter_map(|matched| matched.via.as_ref());
    install.origin.store_id().into_iter().chain(&install.aliases).chain(others)
}

/// A catalog's title: two sources' titles never mix.
pub(super) type Title<'a> = (&'a SourceId, &'a str);

pub(super) fn title(record: &model::Game) -> Title<'_> {
    (record.id.source(), &record.title_id)
}

pub(super) fn trainer_id(record: &model::Game) -> Option<&Ref> {
    record.trainer.as_ref().map(|offer| &offer.id)
}

/// A record's first store in upper case, as the app prints it.
pub fn store_of(record: &model::Game) -> String {
    record.store_ids.first().map_or(String::new(), |id| launchers::store_name(id.store()))
}

/// `store_of` with the record's edition: what tells a title's releases apart.
pub fn release_of(record: &model::Game) -> String {
    let store = store_of(record);
    record.edition.as_ref().map_or(store.clone(), |edition| format!("{store} {edition}").trim_start().to_owned())
}

/// The launcher's name; `None` for a picked executable.
pub(super) fn store(origin: &Origin) -> Option<Arc<str>> {
    origin.store_id().map(store_name)
}

fn store_name(id: &StoreId) -> Arc<str> {
    launchers::store_name(id.store()).into()
}
