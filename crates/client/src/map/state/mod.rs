//! What the user did on a map, a folder per map: `view.json` (filters, layers, the camera) and `views.json` (kept
//! filters), this device's; `progress.json` (found pins) and `presets/<id>.json` (the user's categories, groups, icons and
//! pins), whose records carry ids and change stamps and a delete leaves a tombstone, so two copies can merge record by record.

mod files;
mod import;
mod layers;
mod own;
mod packs;
mod pins;
mod records;
mod replica;
mod stack;
#[cfg(test)]
pub(crate) mod tests;
mod view;

use std::{cell::OnceCell, rc::Rc};

use model::{Map, Ref};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

pub(crate) use self::{
    files::last_look,
    replica::{Replica, Unread, readable},
};
pub use self::{
    files::{Claim, Known, claim, kept, known, wait},
    import::Imported,
    layers::{Category, Face, Group, GroupDiff, Hide, Layers, Tally},
    own::{IconRef, Link, OwnCategory, OwnGroup, OwnIcon},
    packs::{Added, Changes, Export, Pack, PackCounts, PackFile, PackFit, PackFound, PackInfo, PackShare},
    pins::{Origin, PinEdit, UserPin},
    replica::{Merge, Merged},
    stack::pack_of,
    view::{Builtin, CurrentView, Filters, LayerChange, Look, SavedView, View},
};
use self::{
    files::{Ident, Parts, take_over},
    records::{Flags, flip, is_on},
    view::Views,
};
// The sync's tests merge without a claim; the app goes through `Claim::merge`.
#[cfg(test)]
pub(crate) use self::replica::merge_files;
use crate::storage::{Paths, Stored};

/// Colors of the user's own pins, new ones taking the next.
pub const PALETTE: [u32; 6] = [0x10BDDB, 0xF5C542, 0xFF6B6B, 0x7BD88F, 0xB28DFF, 0xF2F5EE];

/// The palette's color for the `nth` of something, round again past its end.
pub fn palette(nth: usize) -> u32 {
    PALETTE[nth % PALETTE.len()]
}

/// The preset new pins go to.
const MINE: &str = "mine";

/// A map's state as its board holds it; changes wait for `flush`. The default is kept in memory only.
#[derive(Clone, Default)]
pub struct Saved {
    view: Stored<View>,
    views: Stored<Views>,
    progress: Stored<Progress>,
    mine: Stored<Preset>,
    ident: Stored<Ident>,
    /// By id; changed only by a whole pack.
    packs: Vec<Rc<Pack>>,
    /// ORIGINAL while comparing: no pack on; in memory only.
    original: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Progress {
    /// The map's pins.
    found: Flags,
    /// The map's pins the user hid (gone from the game, or moved to a copy).
    hidden: Flags,
    /// The user's pins made by hand: a record apart from the pin, so an edit made elsewhere does not undo it.
    #[serde(skip_serializing_if = "Flags::is_empty")]
    mine: Flags,
    /// The map's pins the user shows though a pack hides them (SHOW ANYWAY).
    #[serde(skip_serializing_if = "Flags::is_empty")]
    shown: Flags,
}

impl Progress {
    /// Every kind of mark, always in this order: what goes over all of them (a merge, a check, a delete) misses none.
    fn marks(&self) -> [&Flags; 4] {
        [&self.found, &self.hidden, &self.mine, &self.shown]
    }

    fn marks_mut(&mut self) -> [&mut Flags; 4] {
        [&mut self.found, &mut self.hidden, &mut self.mine, &mut self.shown]
    }
}

/// A layer of the user's over the map: own categories, groups and pins; its file's name is its id.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Preset {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    categories: Vec<OwnCategory>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    groups: Vec<OwnGroup>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    icons: Vec<OwnIcon>,
    pins: Vec<UserPin>,
    /// First live slot per ID. Edits do not move pins.
    #[serde(skip)]
    slots: OnceCell<Rc<FxHashMap<Rc<str>, usize>>>,
    /// My map as last exported as a pack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pack: Option<PackInfo>,
}

impl Saved {
    /// Map `id`'s state; one without any hides what its source hides by default. The first load of a map takes over
    /// the file older builds kept (blocking, tiny).
    pub fn load(paths: &Paths, id: &Ref, map: &Map) -> Self {
        wait(id);
        let files = paths.map_files(id);
        // Kept in memory only: the older file stays for the next load to try again, nothing written over it.
        if let Err(failed) = take_over(paths, id, &files) {
            let (e, parts) = *failed;
            log::warn!("map state not taken over: {e:#}");
            return Self::memory(parts.unwrap_or_else(|| Parts { view: View::first(map), ..Parts::default() }));
        }
        let mut ident = Ident::load(files.ident(), id);
        // A folder of an older build is named now, not at the next change.
        if files.dir().is_dir() {
            ident.flush();
        }
        let first = !files.view().exists();
        let mut view = Stored::<View>::load(files.view());
        if first {
            *view.get_mut() = View::first(map);
        }
        let (views, progress, mine) = (Stored::load(files.views()), Stored::load(files.progress()), Stored::load(files.preset(MINE)));
        Self { view, views, progress, mine, ident, packs: packs::load(&files, id), original: false }
    }

    /// Map `id`'s files for a change made with no map at hand, the state of an older build taken over first: none when
    /// that cannot be, and the map is left to its next load. Blocking.
    pub(crate) fn open(paths: &Paths, id: &Ref) -> Option<Self> {
        let files = paths.map_files(id);
        if let Err(failed) = take_over(paths, id, &files) {
            log::warn!("map state not taken over: {:#}", failed.0);
            return None;
        }
        let mut saved = Self::read_marks(paths, id);
        saved.ident = Ident::load(files.ident(), id);
        Some(saved)
    }

    /// Writes the marks, records and identity, or says why not: what no board holds is changed with this.
    pub fn commit(&mut self) -> anyhow::Result<()> {
        self.progress.try_flush()?;
        self.mine.try_flush()?;
        self.ident.try_flush()
    }

    fn memory(Parts { view, progress, mine }: Parts) -> Self {
        let mut saved = Self::default();
        *saved.view.get_mut() = view;
        *saved.progress.get_mut() = progress;
        *saved.mine.get_mut() = mine;
        saved
    }

    /// Whether what changes reaches the disk: not while the state is kept in memory only.
    pub fn writes(&self) -> bool {
        self.progress.saves()
    }

    /// What the marks or the records hold has not reached the disk.
    pub fn unsaved(&self) -> bool {
        self.progress.unsaved() || self.mine.unsaved()
    }

    /// Writes what changed (blocking, tiny); whether marks or records reached the disk.
    pub fn flush(&mut self) -> bool {
        let before = [self.progress.unsaved(), self.mine.unsaved()];
        // A view before the file naming it as the one on.
        self.views.flush();
        self.view.flush();
        self.progress.flush();
        self.mine.flush();
        self.ident.flush();
        // A flush only cleans: what differs was written.
        before != [self.progress.unsaved(), self.mine.unsaved()]
    }

    /// What the map is called now, kept for lists that cannot ask its source.
    pub fn set_title(&mut self, title: &str) {
        Ident::set_title(&mut self.ident, title);
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn view_mut(&mut self) -> &mut View {
        self.view.get_mut()
    }

    /// Of the map's pin `id`.
    pub fn found(&self, id: &str) -> bool {
        is_on(&self.progress.found, id)
    }

    pub fn toggle_found(&mut self, id: &str) {
        flip(&mut self.progress.get_mut().found, id);
    }

    /// Marks the map's pin `id` found or not; a pin already so keeps its stamp. Whether it changed.
    pub fn set_found(&mut self, id: &str, on: bool) -> bool {
        let changes = self.found(id) != on;
        if changes {
            self.toggle_found(id);
        }
        changes
    }

    /// Whether the user hid the map's pin `id`; whether it shows: `hides`.
    pub fn hidden(&self, id: &str) -> bool {
        is_on(&self.progress.hidden, id)
    }

    /// HIDE, or UNHIDE; a pin the user hides no longer shows despite a pack.
    pub fn toggle_hidden(&mut self, id: &str) {
        let progress = self.progress.get_mut();
        flip(&mut progress.hidden, id);
        if progress.hidden[id].on && is_on(&progress.shown, id) {
            flip(&mut progress.shown, id);
        }
    }

    /// `toggle_hidden` unless it is so already, keeping its stamp.
    fn set_hidden(&mut self, id: &str, on: bool) {
        if self.hidden(id) != on {
            self.toggle_hidden(id);
        }
    }
}
