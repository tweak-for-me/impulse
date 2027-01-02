//! The keys as the sync carries them between the user's PCs: the app's and the trainers' layers, not the switches, which
//! are each PC's. Taking another PC's in only adds: per layer the later reset or unset, per slot the later choice.

use std::{cmp::Ordering, collections::BTreeMap};

use model::Ref;
use serde::{Deserialize, Serialize};

use super::{
    Global, Store,
    layer::{Layer, Saved},
};

/// The wire's format: a document of a newer one is left as it is. 2: value keys. 3: a value key's alternate.
pub const VERSION: u32 = 3;

/// Whether `document`, of this format or an older one, is one `Store::merge` takes.
pub fn readable(document: &[u8]) -> serde_json::Result<()> {
    serde_json::from_slice::<Wire>(document).map(drop)
}

/// Trainers by `Ref` text, sorted: the same keys are the same bytes, so an unchanged document is not sent again.
#[derive(Serialize, Deserialize)]
struct Wire {
    v: u32,
    global: Layer,
    trainers: BTreeMap<String, Layer>,
    trainers_since: u64,
}

/// A merge can change the document without changing any active shortcut.
pub struct Changes {
    pub native: bool,
    pub extras: bool,
    pub trainers: bool,
}

impl Store {
    /// What this PC holds, for its others.
    pub fn document(&self) -> Vec<u8> {
        let trainers = self.saved.trainers.iter().map(|(trainer, layer)| (trainer.to_string(), layer.clone())).collect();
        let wire = Wire { v: VERSION, global: self.saved.global.clone(), trainers, trainers_since: self.saved.trainers_since };
        serde_json::to_vec(&wire).unwrap_or_default()
    }

    /// Takes in the other PCs' `documents`; whether a key here changed. One that is not a document is skipped; a file this
    /// build cannot save refuses them all.
    pub fn merge(&mut self, documents: &[Vec<u8>]) -> anyhow::Result<bool> {
        Ok(self.merge_layers(documents)?.is_some())
    }

    /// Reports the affected bindings separately so unrelated holds survive a sync.
    pub fn merge_layers(&mut self, documents: &[Vec<u8>]) -> anyhow::Result<Option<Changes>> {
        let wires: Vec<Wire> = documents
            .iter()
            .filter_map(|document| match serde_json::from_slice::<Wire>(document) {
                Ok(wire) if wire.v <= VERSION => Some(wire),
                Ok(_) => None,
                Err(e) => {
                    log::warn!("another PC's hotkeys not read: {e}");
                    None
                }
            })
            .collect();
        if wires.is_empty() {
            return Ok(None);
        }
        let changed = self.saved.try_edit(|saved| {
            let before = saved.clone();
            wires.into_iter().for_each(|wire| saved.merge(wire));
            let trainers = saved.trainers_since != before.trainers_since || saved.trainers != before.trainers;
            if !trainers && saved.global == before.global {
                return None;
            }
            let native = Global::ALL.into_iter().any(|g| before.global.key(g) != saved.global.key(g));
            let extras = self.extras.iter().any(|id| before.global.extra(id) != saved.global.extra(id));
            Some(Changes { native, extras, trainers })
        })?;
        self.clock = self.clock.max(self.saved.latest());
        Ok(changed)
    }
}

impl Saved {
    fn merge(&mut self, wire: Wire) {
        self.trainers_since = self.trainers_since.max(wire.trainers_since);
        self.global.merge(wire.global);
        for (trainer, layer) in wire.trainers {
            if let Some(trainer) = Ref::parse(&trainer) {
                self.trainers.entry(trainer).or_default().merge(layer);
            }
        }
        let floor = self.trainers_since;
        self.trainers.retain(|_, layer| {
            if layer.since <= floor {
                (layer.since, layer.blank) = (0, false);
            }
            layer.prune(floor);
            layer.latest() > floor
        });
    }
}

impl Layer {
    /// The later reset or unset of the whole layer (an unset at the same stamp), then per slot the later choice (a
    /// tombstone at the same stamp); what a reset covers goes.
    fn merge(&mut self, other: Layer) {
        match other.since.cmp(&self.since) {
            Ordering::Greater => (self.since, self.blank) = (other.since, other.blank),
            Ordering::Equal => self.blank |= other.blank,
            Ordering::Less => {}
        }
        for (slot, record) in other.slots {
            if self.slots.get(&slot).is_none_or(|ours| (record.at, &record.keys) > (ours.at, &ours.keys)) {
                self.slots.insert(slot, record);
            }
        }
        for (slot, flags) in other.flags {
            if self.flags.get(&slot).is_none_or(|ours| (flags.at, flags.block, flags.hold) > (ours.at, ours.block, ours.hold)) {
                self.flags.insert(slot, flags);
            }
        }
        for (cheat, keys) in other.values {
            let ours = self.values.entry(cheat).or_default();
            for (id, valued) in keys {
                if ours.get(&id).is_none_or(|kept| valued.rank() > kept.rank()) {
                    ours.insert(id, valued);
                }
            }
        }
        self.prune(self.since);
    }

    /// Drops what a reset at `floor` covers: the same keys are then the same bytes, whatever order PCs merged in.
    fn prune(&mut self, floor: u64) {
        self.slots.retain(|_, record| record.at > floor);
        self.flags.retain(|_, flags| flags.at > floor);
        self.values.retain(|_, keys| {
            keys.retain(|_, valued| valued.at > floor);
            !keys.is_empty()
        });
    }
}
