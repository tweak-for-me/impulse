//! What `bindings.json` keeps: a layer of choices per trainer and one of the app's own, each choice stamped, so another
//! PC's copy merges in by the later stamp.

use std::{
    collections::{BTreeMap, HashMap},
    ops::Not,
};

use model::{Chord, Key, Ref};
use serde::{Deserialize, Serialize};

use super::Global;

/// A slot's choice as kept, over its layer's base. Ordered for a merge's tie: the last wins.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kept {
    /// Virtual keys.
    Bound(Vec<u16>),
    Unbound,
    /// The base's key, even in a blank layer: a tombstone another PC's older choice does not outlive.
    Base,
}

impl Kept {
    pub fn bound(vks: impl Iterator<Item = u8>) -> Self {
        Self::Bound(vks.map(u16::from).collect())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Record {
    pub keys: Kept,
    pub at: u64,
}

/// How a cheat's key acts, beside its keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flags {
    /// The press is hidden from the game.
    #[serde(skip_serializing_if = "Not::not")]
    pub block: bool,
    /// A toggle is on only while its key is held.
    #[serde(skip_serializing_if = "Not::not")]
    pub hold: bool,
    pub at: u64,
}

impl Flags {
    /// Whether it acts otherwise than a plain key.
    pub fn any(&self) -> bool {
        self.block || self.hold
    }
}

/// A value key, whole: a merge takes it as one, so one PC's value never meets another's keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Valued {
    /// `None` once removed: a tombstone the merge carries.
    pub value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternate: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<u16>>,
    #[serde(default, skip_serializing_if = "Not::not")]
    pub block: bool,
    pub at: u64,
}

impl Valued {
    /// A merge's order: the later, a removal at the same stamp, then any fixed order.
    pub fn rank(&self) -> impl Ord + '_ {
        (self.at, self.value.is_none(), self.value.map(f64::to_bits), self.alternate.map(f64::to_bits), &self.keys, self.block)
    }
}

/// Value keys by cheat id, then by the stamp each was made at: never reused, so an old record cannot bind to a new key.
pub(super) type Values = BTreeMap<String, BTreeMap<u64, Valued>>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Layer {
    /// Its defaults are off ("Unset all").
    #[serde(skip_serializing_if = "Not::not")]
    pub blank: bool,
    /// The last reset or unset of the whole layer: a record stamped before it is gone.
    pub since: u64,
    /// By slot (`slot_key`).
    pub slots: BTreeMap<String, Record>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub flags: BTreeMap<String, Flags>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub values: Values,
}

impl Layer {
    /// A whole layer anew, as of `at`.
    pub fn fresh(blank: bool, at: u64) -> Self {
        Self { blank, since: at, ..Self::default() }
    }

    /// `cheat`'s value keys in force past `floor`, oldest first.
    pub fn valued(&self, cheat: &str, floor: u64) -> impl Iterator<Item = (u64, &Valued)> {
        let floor = self.since.max(floor);
        let keys = self.values.get(cheat).into_iter().flatten();
        keys.filter(move |(_, valued)| valued.at > floor && valued.value.is_some()).map(|(&id, valued)| (id, valued))
    }

    /// Whether its defaults are off, past `floor` (a reset of every layer like it).
    pub fn blank(&self, floor: u64) -> bool {
        self.blank && self.since > floor
    }

    /// `slot`'s choice in force past `floor`.
    pub fn kept(&self, slot: &str, floor: u64) -> Option<&Kept> {
        self.slots.get(slot).filter(|record| record.at > self.since.max(floor)).map(|record| &record.keys)
    }

    /// `slot`'s flags in force past `floor`.
    pub fn flags(&self, slot: &str, floor: u64) -> Flags {
        self.flags.get(slot).copied().filter(|flags| flags.at > self.since.max(floor)).unwrap_or_default()
    }

    /// Whether anything of it differs from its defaults past `floor`.
    pub fn chose(&self, floor: u64) -> bool {
        self.blank(floor)
            || self.slots.keys().any(|slot| self.kept(slot, floor).is_some_and(|kept| *kept != Kept::Base))
            || self.flags.keys().any(|slot| self.flags(slot, floor).any())
            || self.values.keys().any(|cheat| self.valued(cheat, floor).next().is_some())
    }

    /// The latest stamp in it.
    pub fn latest(&self) -> u64 {
        let flags = self.flags.values().map(|flags| flags.at);
        let values = self.values.values().flat_map(|keys| keys.values().map(|valued| valued.at));
        self.slots.values().map(|record| record.at).chain(flags).chain(values).fold(self.since, u64::max)
    }

    /// `slot`'s chord: the choice in force, else the base's `default` unless the layer is blank.
    pub fn chord(&self, slot: &str, floor: u64, default: Option<Chord>) -> Option<Chord> {
        match self.kept(slot, floor) {
            Some(Kept::Bound(vks)) => Chord::from_vks(vks),
            Some(Kept::Unbound) => None,
            Some(Kept::Base) => default,
            None => default.filter(|_| !self.blank(floor)),
        }
    }

    pub fn key(&self, global: Global) -> Option<Key> {
        let default = global.default_key().map(Key::chord);
        let key = self.chord(global.name(), 0, default).and_then(|chord| global.key(chord));
        key.or_else(|| global.default_key().filter(|_| global.required()))
    }

    pub fn extra(&self, id: &str) -> Option<Key> {
        self.chord(id, 0, None).and_then(super::global::shortcut)
    }
}

/// A cheat's slot in its trainer's layer: the cheat id is read back up to the last `/`.
pub(super) fn slot_key(cheat: &str, slot: usize) -> String {
    format!("{cheat}/{slot}")
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Saved {
    /// Hotkeys fire during a run.
    pub enabled: bool,
    /// Hotkeys fire only while the game owns the foreground window.
    pub game_only: bool,
    /// The app's own, by `Global::name` or a runtime shortcut's qualified id.
    pub global: Layer,
    #[serde(with = "crate::storage::by_ref")]
    pub trainers: HashMap<Ref, Layer>,
    /// The last reset of every trainer's keys: a layer before it is gone.
    pub trainers_since: u64,
}

impl Default for Saved {
    fn default() -> Self {
        Self { enabled: true, game_only: false, global: Layer::default(), trainers: HashMap::new(), trainers_since: 0 }
    }
}

impl Saved {
    /// The latest stamp in it: the clock's floor.
    pub fn latest(&self) -> u64 {
        self.trainers.values().map(Layer::latest).fold(self.global.latest().max(self.trainers_since), u64::max)
    }
}
