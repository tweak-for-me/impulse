//! A pack another shared, read and checked, then taken in over the map or given up.

use std::{path::PathBuf, rc::Rc};

use anyhow::{Result, ensure};
use model::{Map, Ref};
use rustc_hash::FxHashSet as HashSet;

use super::{Pack, PackCounts, PackFound, PackInfo};
use crate::{
    map::{
        media,
        state::{
            Saved, pack_of,
            records::{flip, is_on, stamp},
            stack::key,
        },
    },
    storage::MapFiles,
};

/// A pack file read and checked, as the import shows it.
pub struct PackFile {
    pub about: PackInfo,
    pub title: String,
    pub counts: PackCounts,
    pub(crate) map: String,
    pub(crate) file: PathBuf,
    /// `pack.json` as read: the import takes the file only while it still holds this.
    pub(crate) json: Vec<u8>,
    pub(crate) found: Option<PackFound>,
    /// Its media in the file: name and size; one it names but lacks shows nothing, as a file gone from the disk.
    pub(crate) media: Vec<(String, u64)>,
}

impl PackFile {
    /// `json` checked as a pack, with its `found` and the sizes of the media `file` holds (`held`).
    pub(crate) fn new(file: PathBuf, json: Vec<u8>, found: Option<PackFound>, held: impl Fn(&str) -> Option<u64>) -> Result<Self> {
        let pack = Pack::parse(&json)?;
        ensure!(!pack.deleted, "a removed pack");
        let mut media = Vec::new();
        for (name, icon) in pack.media() {
            let Some(size) = held(name) else { continue };
            ensure!(!icon || size <= media::ICON_BYTES, "an icon too large");
            media.push((name.to_owned(), size));
        }
        let (about, title, counts, map) = (pack.about.clone(), pack.title.clone(), pack.counts(), pack.map.clone());
        Ok(Self { about, title, counts, map, file, json, found, media })
    }

    pub fn has_progress(&self) -> bool {
        self.found.is_some()
    }

    /// Writes the pack where the map's state keeps it, stamped now. Blocking.
    pub(crate) fn keep(&self, files: &MapFiles) -> Result<()> {
        let mut pack = Pack::parse(&self.json)?;
        pack.updated = stamp(0);
        pack.write(files)
    }
}

/// What taking a pack in would do; `takes`: whether it is taken at all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PackFit {
    /// It is another map's.
    Elsewhere,
    /// My map's own, exported here: taking it in puts My map back as it was (`restore`).
    Own,
    New,
    /// It replaces the one kept, of that revision.
    Newer(u64),
    Older(u64),
    Same,
}

impl PackFit {
    pub fn takes(self) -> bool {
        self != Self::Elsewhere
    }
}

impl Saved {
    /// What taking `offer` in on `map` would do.
    pub fn fit(&self, offer: &PackFile, map: &Ref) -> PackFit {
        if offer.map != map.to_string() {
            return PackFit::Elsewhere;
        }
        if self.exported().is_some_and(|mine| mine.id == offer.about.id) {
            return PackFit::Own;
        }
        match self.packs.iter().find(|pack| pack.about.id == offer.about.id) {
            None => PackFit::New,
            Some(kept) if offer.about.revision > kept.about.revision => PackFit::Newer(kept.about.revision),
            Some(kept) if offer.about.revision < kept.about.revision => PackFit::Older(kept.about.revision),
            Some(_) => PackFit::Same,
        }
    }

    /// `offer`, kept on disk by `pack::install`, in place of the one of its id, whose found marks stay; its progress
    /// when `progress`, found only added (the map's pins `map` has, and its own, as `progress.mine` keeps a pack's).
    pub fn add_pack(&mut self, map: &Map, offer: &PackFile, progress: bool) -> Result<()> {
        let pack = Rc::new(Pack::parse(&offer.json)?.scoped());
        if let Some(found) = offer.found.as_ref().filter(|_| progress) {
            let own: HashSet<&str> = pack.layer.pins.iter().map(|pin| &*pin.id).collect();
            self.add_found(map, found, |id| Some(key(&pack.about.id, id)).filter(|id| own.contains(id.as_str())));
        }
        match self.packs.binary_search_by(|kept| kept.about.id.cmp(&pack.about.id)) {
            Ok(at) => self.packs[at] = pack,
            Err(at) => self.packs.insert(at, pack),
        }
        Ok(())
    }

    /// `found`'s marks, only added: the map's pins `map` has, and the pins `own` names by their key here.
    pub(super) fn add_found(&mut self, map: &Map, found: &PackFound, own: impl Fn(&str) -> Option<String>) {
        let pins: HashSet<&str> = map.pins.iter().map(|pin| pin.id.as_str()).collect();
        for id in found.map.iter().filter(|id| pins.contains(id.as_str())) {
            self.set_found(id, true);
        }
        // Only those still off: a store asked for mutably is saved.
        let off: Vec<String> = found.pins.iter().filter_map(|id| own(id)).filter(|id| !is_on(&self.progress.mine, id)).collect();
        if !off.is_empty() {
            let flags = &mut self.progress.get_mut().mine;
            off.iter().for_each(|id| flip(flags, id));
        }
    }

    /// REMOVE PACK: its file becomes a tombstone, then it goes, on again when taken in again; its found marks stay.
    pub fn remove_pack(&mut self, files: &MapFiles, id: &str) -> Result<()> {
        let Some(at) = self.packs.iter().position(|pack| pack.about.id == id) else { return Ok(()) };
        let kept = &self.packs[at];
        let about = PackInfo { id: kept.about.id.clone(), revision: kept.about.revision, ..PackInfo::default() };
        Pack { about, map: kept.map.clone(), updated: stamp(kept.updated), deleted: true, ..Pack::default() }.write(files)?;
        self.packs.remove(at);
        let view = self.view.get_mut();
        view.hidden_presets.remove(id);
        if view.active.as_deref().and_then(pack_of) == Some(id) {
            view.active = None;
        }
        Ok(())
    }
}
