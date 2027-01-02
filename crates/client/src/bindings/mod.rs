//! `bindings.json`: every hotkey the user chose over the defaults (the app's own, `Global`, and each trainer's cheats'),
//! and whether and where hotkeys fire. Each choice is stamped, so another PC's copy can merge in by the later one.

mod clashes;
mod global;
mod layer;
mod legacy;
mod numpad;
#[cfg(test)]
mod tests;
mod wire;

use std::sync::Arc;

use model::{Cheat, Chord, Key, Kind, Ref, Trigger};

pub use clashes::Bound;
pub use global::{Global, Pinning};
pub use layer::Flags;
pub use numpad::Adapted;
pub use wire::Changes;
pub(crate) use wire::{VERSION as WIRE, readable};

use self::layer::{Kept, Layer, Record, Saved, Valued, slot_key};
use crate::storage::{Paths, Stored, stamp};

/// A hotkey of the app's or of a trainer's cheat. An id, not an index: a newer cheat list may arrive meanwhile.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Target {
    Global(Global),
    /// A runtime app shortcut, by its qualified name in the global layer.
    Extra(Arc<str>),
    /// One of the trainer's own slots (`Kind::slots`).
    Cheat {
        trainer: Ref,
        cheat: String,
        slot: usize,
    },
    /// A value key the user added (`ValueKey::id`).
    Value {
        trainer: Ref,
        cheat: String,
        id: u64,
    },
    /// A collection's, kept with it (`profile::Collection`).
    Collection {
        trainer: Ref,
        id: u32,
    },
}

impl Target {
    /// The trainer whose key it is.
    pub fn trainer(&self) -> Option<&Ref> {
        match self {
            Self::Global(_) | Self::Extra(_) => None,
            Self::Cheat { trainer, .. } | Self::Value { trainer, .. } | Self::Collection { trainer, .. } => Some(trainer),
        }
    }
}

/// Sets `value` on every press, or switches between `value` and `alternate`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueKey {
    pub id: u64,
    pub value: f64,
    pub alternate: Option<f64>,
    pub chord: Option<Chord>,
    /// The press is hidden from the game.
    pub block: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Bound(Chord),
    Unbound,
    /// Back to the default: the source's key or the app's own.
    Default,
}

/// A whole layer of keys: the app's own, or a trainer's.
#[derive(Clone, PartialEq, Debug)]
pub enum Scope {
    Global,
    Trainer(Ref),
}

pub struct Store {
    saved: Stored<Saved>,
    extras: Vec<Arc<str>>,
    /// The latest stamp given or seen: the next is past it.
    clock: u64,
}

impl Store {
    pub fn load(paths: &Paths) -> Self {
        let file = paths.bindings();
        let missing = file.try_exists().is_ok_and(|there| !there);
        let mut saved = Stored::<Saved>::load(file);
        if missing && let Some(taken) = legacy::take_over(paths) {
            saved.edit(|saved| *saved = taken);
            log::info!("the hotkeys of hotkeys.json and overlay.json taken over");
        }
        let clock = saved.latest();
        Self { saved, clock, extras: Vec::new() }
    }

    fn stamp(&mut self) -> u64 {
        self.clock = stamp(self.clock);
        self.clock
    }

    pub fn enabled(&self) -> bool {
        self.saved.enabled
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.saved.edit(|saved| saved.enabled = on);
    }

    pub fn game_only(&self) -> bool {
        self.saved.game_only
    }

    pub fn set_game_only(&mut self, on: bool) {
        self.saved.edit(|saved| saved.game_only = on);
    }

    /// `global`'s key; the overlay's own always has one.
    pub fn global(&self, global: Global) -> Option<Key> {
        self.saved.global.key(global)
    }

    /// The active, unique qualified names, in display order. Removing a name leaves its choice on disk.
    pub fn set_extras(&mut self, ids: Vec<Arc<str>>) {
        self.extras = ids;
    }

    pub fn extras(&self) -> &[Arc<str>] {
        &self.extras
    }

    /// The stored shortcut for a runtime name. Only `extras` are armed.
    pub fn extra(&self, id: &str) -> Option<Key> {
        self.saved.global.extra(id)
    }

    /// Each way the app's own hotkeys fire.
    fn globals(&self) -> impl Iterator<Item = (Target, Trigger)> {
        let bound = Global::ALL.into_iter().filter_map(|global| Some((global, self.global(global)?)));
        let native = bound.flat_map(|(global, key)| global.triggers(key).map(move |trigger| (Target::Global(global), trigger)));
        native.chain(self.extras.iter().filter_map(move |id| {
            let trigger = Trigger::of(self.extra(id)?);
            Some((Target::Extra(id.clone()), trigger))
        }))
    }

    /// The cheat's slots: the source's keys with the user's choices over them.
    pub fn slots(&self, trainer: &Ref, cheat: &Cheat) -> Vec<Option<Chord>> {
        let default = |slot: usize| cheat.hotkeys.get(slot).copied().flatten();
        let (slots, floor) = (0..cheat.kind.slots(), self.saved.trainers_since);
        match self.saved.trainers.get(trainer) {
            Some(layer) => slots.map(|slot| layer.chord(&slot_key(&cheat.id, slot), floor, default(slot))).collect(),
            None => slots.map(default).collect(),
        }
    }

    /// The cheat's value keys, oldest first.
    pub fn value_keys(&self, trainer: &Ref, cheat: &str) -> Vec<ValueKey> {
        let Some(layer) = self.saved.trainers.get(trainer) else { return Vec::new() };
        let keys = layer.valued(cheat, self.saved.trainers_since);
        keys.filter_map(|(id, valued)| {
            let chord = valued.keys.as_deref().and_then(Chord::from_vks);
            Some(ValueKey { id, value: valued.value?, alternate: valued.alternate, chord, block: valued.block })
        })
        .collect()
    }

    /// A new value key of the cheat, unbound.
    pub fn add_value(&mut self, trainer: &Ref, cheat: &str, value: f64, alternate: Option<f64>) -> Target {
        let id = self.stamp();
        let valued = Valued { value: Some(value), alternate, keys: None, block: false, at: id };
        self.saved.edit(|saved| {
            let layer = saved.trainers.entry(trainer.clone()).or_default();
            layer.values.entry(cheat.to_owned()).or_default().insert(id, valued);
        });
        Target::Value { trainer: trainer.clone(), cheat: cheat.to_owned(), id }
    }

    pub fn remove_value(&mut self, target: &Target) {
        self.edit_value(target, |valued| valued.value = None);
    }

    /// Changes a value key in force, stamped anew; `false` when it is gone.
    fn edit_value(&mut self, target: &Target, change: impl FnOnce(&mut Valued)) -> bool {
        let Target::Value { trainer, cheat, id } = target else { return false };
        let floor = self.saved.trainers_since;
        let layer = self.saved.trainers.get(trainer);
        let Some(mut valued) = layer.and_then(|layer| layer.valued(cheat, floor).find(|(at, _)| at == id)).map(|(_, kept)| kept.clone())
        else {
            return false;
        };
        change(&mut valued);
        valued.at = self.stamp();
        self.saved.edit(|saved| {
            let layer = saved.trainers.entry(trainer.clone()).or_default();
            layer.values.entry(cheat.clone()).or_default().insert(*id, valued);
        });
        true
    }

    /// Hides a press of `target`, a cheat's key, from the game, or lets it through.
    pub fn set_blocks(&mut self, target: &Target, block: bool) {
        match target {
            Target::Cheat { trainer, cheat, slot } => self.set_flags(trainer, cheat, *slot, |flags| flags.block = block),
            Target::Value { .. } => drop(self.edit_value(target, |valued| valued.block = block)),
            Target::Global(_) | Target::Extra(_) | Target::Collection { .. } => {}
        }
    }

    /// Makes the cheat on only while its `slot`'s key is held, or a toggle again.
    pub fn set_holds(&mut self, trainer: &Ref, cheat: &str, slot: usize, hold: bool) {
        self.set_flags(trainer, cheat, slot, |flags| flags.hold = hold);
    }

    /// How the cheat's `slot` acts: hidden from the game, on only while held.
    pub fn flags(&self, trainer: &Ref, cheat: &str, slot: usize) -> Flags {
        let layer = self.saved.trainers.get(trainer);
        layer.map(|layer| layer.flags(&slot_key(cheat, slot), self.saved.trainers_since)).unwrap_or_default()
    }

    fn set_flags(&mut self, trainer: &Ref, cheat: &str, slot: usize, change: impl FnOnce(&mut Flags)) {
        let mut flags = self.flags(trainer, cheat, slot);
        change(&mut flags);
        flags.at = self.stamp();
        self.saved.edit(|saved| {
            saved.trainers.entry(trainer.clone()).or_default().flags.insert(slot_key(cheat, slot), flags);
        });
    }

    /// Required shortcuts cannot be cleared. A value key has no default: `Default` unbinds it too.
    pub fn choose(&mut self, target: &Target, choice: Choice) -> bool {
        if let Target::Value { .. } = target {
            let keys = match choice {
                Choice::Bound(chord) => Some(chord.vks().map(u16::from).collect()),
                Choice::Unbound | Choice::Default => None,
            };
            return self.edit_value(target, |valued| valued.keys = keys);
        }
        let keys = match (target, choice) {
            (Target::Collection { .. }, _) => return false,
            (Target::Extra(id), _) if !self.extras.contains(id) => return false,
            (_, Choice::Default) => Kept::Base,
            (Target::Global(global), Choice::Unbound) if global.required() => return false,
            (_, Choice::Unbound) => Kept::Unbound,
            (Target::Cheat { .. }, Choice::Bound(chord)) => Kept::bound(chord.vks()),
            (_, Choice::Bound(chord)) => {
                let key = if let Target::Global(global) = target { global.key(chord) } else { global::shortcut(chord) };
                let Some(key) = key else { return false };
                Kept::bound(key.vks())
            }
        };
        let at = self.stamp();
        self.saved.edit(|saved| {
            let (layer, slot) = match target {
                Target::Global(global) => (&mut saved.global, global.name().to_owned()),
                Target::Extra(id) => (&mut saved.global, id.to_string()),
                Target::Cheat { trainer, cheat, slot } => (saved.trainers.entry(trainer.clone()).or_default(), slot_key(cheat, *slot)),
                Target::Value { .. } | Target::Collection { .. } => return,
            };
            layer.slots.insert(slot, Record { keys, at });
        });
        true
    }

    /// Every key of `scope` back to its default, here and, through sync, on the user's other PCs.
    pub fn reset(&mut self, scope: &Scope) {
        self.renew(scope, false);
    }

    /// Every key of `scope` unbound, and its defaults off: a trainer's newer cheats come without keys too. The overlay's
    /// own keeps its key.
    pub fn unset(&mut self, scope: &Scope) {
        self.renew(scope, true);
    }

    fn renew(&mut self, scope: &Scope, blank: bool) {
        let at = self.stamp();
        self.saved.edit(|saved| match scope {
            Scope::Global => saved.global = Layer::fresh(blank, at),
            Scope::Trainer(trainer) => {
                saved.trainers.insert(trainer.clone(), Layer::fresh(blank, at));
            }
        });
    }

    /// Every trainer's keys back to their defaults; the switches and the app's own keys stay.
    pub fn reset_trainers(&mut self) {
        let at = self.stamp();
        self.saved.edit(|saved| {
            saved.trainers.clear();
            saved.trainers_since = at;
        });
    }

    /// Whether a key of `scope` differs from its default.
    pub fn chose(&self, scope: &Scope) -> bool {
        match scope {
            Scope::Global => self.saved.global.chose(0),
            Scope::Trainer(trainer) => self.saved.trainers.get(trainer).is_some_and(|layer| layer.chose(self.saved.trainers_since)),
        }
    }

    /// Whether a key of any trainer differs from its default.
    pub fn customized(&self) -> bool {
        self.saved.trainers.values().any(|layer| layer.chose(self.saved.trainers_since))
    }
}

/// A slot's cap, as the window's row and the panel print it: a pair's arrow (`Kind::slots` order), then `body`.
pub fn cap(kind: Kind, slot: usize, body: &str) -> String {
    let arrow = match (kind, slot) {
        (Kind::Selection, 0) => "← ",
        (Kind::Selection, _) => "→ ",
        (Kind::Number | Kind::Slider, 0) => "↓ ",
        (Kind::Number | Kind::Slider, _) => "↑ ",
        _ => "",
    };
    format!("{arrow}{body}")
}

/// The bound slots' caps; none for a cheat without keys.
pub fn bound_caps(kind: Kind, slots: &[Option<Chord>]) -> Vec<String> {
    slots.iter().enumerate().filter_map(|(slot, chord)| chord.map(|chord| cap(kind, slot, &chord.to_string()))).collect()
}
