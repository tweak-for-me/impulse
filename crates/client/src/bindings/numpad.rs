//! Numpad keys moved to the main block with Alt, for keyboards without a numpad (TKL).

use model::{
    Cheat, Chord, Ref, Trigger,
    keyboard::{
        EQUALS, LEFT_ALT, LEFT_CONTROL, LEFT_SHIFT, MINUS, NUM_0, NUM_9, NUM_ADD, NUM_DECIMAL, NUM_DIVIDE, NUM_MULTIPLY, NUM_SUBTRACT,
        PERIOD, SLASH,
    },
};

use super::{
    Store,
    layer::{Kept, Record, slot_key},
};

const CTRL: u16 = LEFT_CONTROL as u16;
const SHIFT: u16 = LEFT_SHIFT as u16;
const ALT: u16 = LEFT_ALT as u16;
/// Tried in turn: a bare digit row is the game's (weapons, abilities).
const ADDED: [&[u16]; 3] = [&[ALT], &[ALT, SHIFT], &[CTRL, ALT]];

/// The main block's key for a numpad one, and whether it needs Shift there (`*`).
fn main_key(vk: u8) -> Option<(u8, bool)> {
    match vk {
        NUM_0..=NUM_9 => Some((vk - NUM_0 + b'0', false)),
        NUM_MULTIPLY => Some((b'8', true)),
        NUM_ADD => Some((EQUALS, false)),
        NUM_SUBTRACT => Some((MINUS, false)),
        NUM_DECIMAL => Some((PERIOD, false)),
        NUM_DIVIDE => Some((SLASH, false)),
        _ => None,
    }
}

/// `chord` with its numpad keys on the main block, as tried (`ADDED`); none without a numpad key.
fn moves(chord: Chord) -> Vec<Chord> {
    let (mut moved, mut shift) = (false, false);
    let base: Vec<u16> = chord
        .vks()
        .map(|vk| match main_key(vk) {
            Some((key, shifted)) => {
                (moved, shift) = (true, shift || shifted);
                u16::from(key)
            }
            None => u16::from(vk),
        })
        .collect();
    if !moved {
        return Vec::new();
    }
    let shift: &[u16] = if shift { &[SHIFT] } else { &[] };
    ADDED.iter().filter_map(|added| Chord::from_vks(&[added, shift, &base[..]].concat())).collect()
}

/// One `adapt_numpad` that moved keys: how many, and each slot's choice before it, for `undo`.
pub struct Adapted {
    pub moved: usize,
    trainer: Ref,
    before: Vec<(String, Kept)>,
    at: u64,
}

impl Store {
    /// Moves each slot of `trainer` holding a numpad key to its first move no other hotkey fires with, as one edit; one
    /// with none free keeps its key. `slots`: the cheats' slots as they fire.
    pub fn adapt_numpad(&mut self, trainer: &Ref, cheats: &[Cheat], slots: &[Vec<Option<Chord>>]) -> Option<Adapted> {
        let plan = self.plan(cheats, slots);
        if plan.is_empty() {
            return None;
        }
        let (at, floor) = (self.stamp(), self.saved.trainers_since);
        let before = self.saved.edit(|saved| {
            let layer = saved.trainers.entry(trainer.clone()).or_default();
            let before: Vec<_> =
                plan.iter().map(|(slot, _)| (slot.clone(), layer.kept(slot, floor).cloned().unwrap_or(Kept::Base))).collect();
            for (slot, to) in plan {
                layer.slots.insert(slot, Record { keys: Kept::bound(to.vks()), at });
            }
            before
        });
        Some(Adapted { moved: before.len(), trainer: trainer.clone(), before, at })
    }

    /// Puts back each slot `adapted` moved that has not changed since; its trainer when any was.
    pub fn undo(&mut self, adapted: Adapted) -> Option<Ref> {
        let Adapted { trainer, before, at, .. } = adapted;
        let now = self.stamp();
        let undone = self.saved.edit(|saved| {
            let Some(layer) = saved.trainers.get_mut(&trainer) else { return false };
            let mut undone = false;
            for (slot, keys) in before {
                if layer.slots.get(&slot).is_some_and(|record| record.at == at) {
                    // Stamped anew: it must win over the move on every PC.
                    layer.slots.insert(slot, Record { keys, at: now });
                    undone = true;
                }
            }
            undone
        });
        undone.then_some(trainer)
    }

    /// Whether a slot holds a numpad key `adapt_numpad` can move.
    pub fn adaptable(&self, cheats: &[Cheat], slots: &[Vec<Option<Chord>>]) -> bool {
        !self.plan(cheats, slots).is_empty()
    }

    /// Each numpad slot and its first move no other hotkey fires with, the moves before it counted.
    fn plan(&self, cheats: &[Cheat], slots: &[Vec<Option<Chord>>]) -> Vec<(String, Chord)> {
        let globals: Vec<_> = self.globals().map(|(_, trigger)| trigger).collect();
        let mut held: Vec<Option<Chord>> = slots.iter().flatten().copied().collect();
        let mut plan = Vec::new();
        let at = cheats.iter().zip(slots).flat_map(|(cheat, row)| (0..row.len()).map(move |slot| (cheat, slot)));
        for (here, (cheat, slot)) in at.enumerate() {
            let Some(chord) = held[here] else { continue };
            let taken = |to: Chord| {
                globals.iter().any(|global| global.co_fires(Trigger::Chord(to)))
                    || held.iter().enumerate().any(|(other, bound)| other != here && bound.is_some_and(|bound| bound.same_keys(to)))
            };
            if let Some(to) = moves(chord).into_iter().find(|&to| !taken(to)) {
                held[here] = Some(to);
                plan.push((slot_key(&cheat.id, slot), to));
            }
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use model::{Args, Kind, Shown};

    use super::*;
    use crate::{
        bindings::{Choice, Global, Target},
        storage::temp_paths,
    };

    fn chord(vks: &[u16]) -> Chord {
        Chord::from_vks(vks).unwrap()
    }

    fn cheat(id: &str, kind: Kind, hotkeys: Vec<Option<Chord>>) -> Cheat {
        Cheat {
            id: id.into(),
            key: None,
            name: String::new(),
            category: String::new(),
            category_name: None,
            kind,
            args: Args::default(),
            hotkeys,
            instructions: None,
            description: None,
            parent: None,
            shown: Shown::default(),
        }
    }

    #[test]
    fn numpad_keys_move_to_alt_digits_and_the_next_modifiers_where_taken() {
        let alt = |vks: &[u16]| chord(&[&[ALT], vks].concat());
        assert_eq!(moves(chord(&[0x61])), [alt(&[0x31]), chord(&[ALT, SHIFT, 0x31]), chord(&[CTRL, ALT, 0x31])]);
        assert_eq!(moves(chord(&[CTRL, 0x6B]))[0], chord(&[CTRL, ALT, 0xBB]));
        assert_eq!(moves(chord(&[0x6A]))[0], chord(&[ALT, SHIFT, 0x38]), "* is Shift+8");
        assert!(moves(chord(&[0x70])).is_empty());

        let paths = temp_paths();
        let mut store = Store::load(&paths);
        let g = Ref::parse("s:g").unwrap();
        let toggle = |id, key| cheat(id, Kind::Toggle, vec![Some(key)]);
        let cheats = [
            toggle("a", chord(&[0x61])),
            toggle("b", chord(&[CTRL, 0x61])),
            toggle("c", alt(&[0x31])),
            toggle("d", chord(&[0x70])),
            toggle("e", chord(&[0x62])),
        ];
        assert!(store.choose(&Target::Global(Global::Minimap), Choice::Bound(alt(&[0x32]))));
        let slots = |store: &Store| cheats.iter().map(|cheat| store.slots(&g, cheat)).collect::<Vec<_>>();
        assert!(store.adaptable(&cheats, &slots(&store)));
        assert_eq!(store.adapt_numpad(&g, &cheats, &slots(&store)).map(|adapted| adapted.moved), Some(3));
        let moved = [chord(&[ALT, SHIFT, 0x31]), chord(&[CTRL, ALT, 0x31]), alt(&[0x31]), chord(&[0x70]), chord(&[ALT, SHIFT, 0x32])];
        assert_eq!(slots(&store), moved.map(|chord| vec![Some(chord)]), "Alt+1 is c's, Alt+2 the minimap's: the next free");
        assert!(!store.adaptable(&cheats, &slots(&store)));

        // Both of a pair on one numpad key: the second takes the next move.
        let pair = [cheat("n", Kind::Number, vec![Some(chord(&[0x61])), Some(chord(&[0x61]))])];
        let adapted = store.adapt_numpad(&g, &pair, &[store.slots(&g, &pair[0])]).unwrap();
        assert_eq!(adapted.moved, 2);
        assert_eq!(store.slots(&g, &pair[0]), [Some(alt(&[0x31])), Some(chord(&[ALT, SHIFT, 0x31]))]);
    }

    #[test]
    fn undo_puts_back_the_slots_not_changed_since() {
        let paths = temp_paths();
        let mut store = Store::load(&paths);
        let g = Ref::parse("s:g").unwrap();
        let cheats = [cheat("a", Kind::Toggle, vec![Some(chord(&[0x61]))]), cheat("b", Kind::Toggle, vec![Some(chord(&[0x62]))])];
        let slots = |store: &Store| cheats.iter().map(|cheat| store.slots(&g, cheat)).collect::<Vec<_>>();
        let before = slots(&store);

        let adapted = store.adapt_numpad(&g, &cheats, &before).unwrap();
        let f2 = Target::Cheat { trainer: g.clone(), cheat: "b".into(), slot: 0 };
        store.choose(&f2, Choice::Bound(chord(&[0x71])));
        assert_eq!(store.undo(adapted), Some(g.clone()));
        assert_eq!(slots(&store), [before[0].clone(), vec![Some(chord(&[0x71]))]], "a's move undone, b's later choice kept");

        let adapted = store.adapt_numpad(&g, &cheats, &slots(&store)).unwrap();
        store.reset(&crate::bindings::Scope::Trainer(g.clone()));
        assert_eq!(store.undo(adapted), None, "a reset since leaves nothing to undo");
    }
}
