//! Packs: layers others shared over the map, each kept as taken in at `packs/<id>.json`; and My map as one to share.
//! What crosses threads (`Export`, `PackFile`) holds no `Rc`: the pack itself is read again where the state lives.

mod changes;
mod export;
mod import;
mod restore;

use std::{fs, path::PathBuf, rc::Rc};

use anyhow::{Context, Result, ensure};
use model::Ref;
use rustc_hash::FxHashSet as HashSet;
use serde::{Deserialize, Serialize};

use super::{Preset, SavedView, records::Record};
use crate::storage::MapFiles;
pub use changes::{Added, Changes};
pub use export::{Export, PackShare};
pub use import::{PackFile, PackFit};
pub(super) use restore::retire;

/// The format of a pack's file; a newer one is refused.
const FORMAT: u32 = 1;

/// A layer shared over a map: categories, groups, icons and pins as My map keeps them, and the map's pins it hides.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    #[serde(flatten)]
    pub about: PackInfo,
    /// The map's `Ref` as text, and the map's name when it was made.
    pub map: String,
    pub title: String,
    /// When this device took it in.
    #[serde(skip_serializing_if = "is_zero")]
    pub updated: u64,
    #[serde(flatten)]
    pub(super) layer: Preset,
    /// The map's pins it hides.
    #[serde(skip_serializing_if = "HashSet::is_empty")]
    pub hidden: HashSet<String>,
    /// The author's views, when shared.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) views: Vec<SavedView>,
    /// Removed here: a tombstone, for a later sync.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) deleted: bool,
    /// In memory: the initials it is marked with.
    #[serde(skip)]
    pub badge: Rc<str>,
}

/// A pack's id, the author's revision (one more each export), and its words.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PackInfo {
    pub id: String,
    pub revision: u64,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub author: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// A pack's found marks: the map's pins and its own.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PackFound {
    pub map: Vec<String>,
    pub pins: Vec<String>,
}

/// What a pack holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackCounts {
    pub categories: usize,
    pub groups: usize,
    pub pins: usize,
    pub hidden: usize,
    pub views: usize,
}

#[derive(Serialize, Deserialize)]
struct Wire<P> {
    format: u32,
    #[serde(flatten)]
    pack: P,
}

impl Pack {
    /// A pack's `json`, checked: ids, places and file names; a tombstone, a signature and an account's id are dropped.
    pub(crate) fn parse(json: &[u8]) -> Result<Self> {
        let Wire { format, mut pack } = serde_json::from_slice::<Wire<Self>>(json).context("not a pack")?;
        ensure!(format <= FORMAT, "a pack of a newer format");
        ensure!(pack.about.id.len() == 32 && pack.about.id.bytes().all(|byte| byte.is_ascii_hexdigit()), "a pack without an id");
        ensure!(Ref::parse(&pack.map).is_some(), "a pack of no map");
        let layer = &mut pack.layer;
        layer.pack = None;
        clean(&mut layer.categories)?;
        clean(&mut layer.groups)?;
        clean(&mut layer.icons)?;
        clean(&mut layer.pins)?;
        unique(pack.views.iter().map(|view| view.id.as_str()))?;
        layer.check()?;
        layer.pins.iter_mut().for_each(|pin| pin.account = None);
        Ok(pack)
    }

    pub(crate) fn counts(&self) -> PackCounts {
        let layer = &self.layer;
        let (categories, groups, pins) = (layer.categories.len(), layer.groups.len(), layer.pins.len());
        PackCounts { categories, groups, pins, hidden: self.hidden.len(), views: self.views.len() }
    }

    /// The files its pins and icons show, each once, icons marked.
    pub(super) fn media(&self) -> Vec<(&str, bool)> {
        let mut seen = HashSet::default();
        let pins = self.layer.pins.iter().flat_map(|pin| pin.media.iter().map(|name| (name.as_str(), false)));
        let icons = self.layer.icons.iter().map(|icon| (&*icon.media, true));
        pins.chain(icons).filter(|(name, _)| seen.insert(*name)).collect()
    }

    fn write(&self, files: &MapFiles) -> Result<()> {
        let serde_json::Value::Object(object) = serde_json::to_value(Wire { format: FORMAT, pack: self })? else {
            unreachable!("a pack is an object")
        };
        disk::write_versioned(&files.pack(&self.about.id), object)
    }
}

/// The packs `files` keeps for map `id`, by id: each in the file of its id; one that does not read is passed over.
/// Blocking.
pub(super) fn load(files: &MapFiles, id: &Ref) -> Vec<Rc<Pack>> {
    let Ok(dir) = fs::read_dir(files.packs()) else { return Vec::new() };
    let (map, read) = (id.to_string(), |file: &PathBuf| fs::read(file).ok());
    let parse = |file: PathBuf| {
        let pack = Pack::parse(&read(&file)?).inspect_err(|e| log::warn!("a pack not read: {e:#}")).ok()?;
        (file == files.pack(&pack.about.id) && pack.map == map && !pack.deleted).then_some(pack)
    };
    let mut packs: Vec<Rc<Pack>> = dir.flatten().map(|entry| entry.path()).filter_map(parse).map(|pack| Rc::new(pack.scoped())).collect();
    packs.sort_by(|a, b| a.about.id.cmp(&b.about.id));
    packs
}

/// Drops the tombstones; the ids left must be `unique`.
fn clean<T: Record>(records: &mut Vec<T>) -> Result<()> {
    records.retain(|record| !record.deleted());
    unique(records.iter().map(Record::id))
}

/// Ids within a file: unique, and short words of letters, digits, `-` and `_`.
pub(super) fn unique<'a>(ids: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut seen = HashSet::default();
    for id in ids {
        let word = (1..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        ensure!(word && seen.insert(id), "a repeated or odd id");
    }
    Ok(())
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}
