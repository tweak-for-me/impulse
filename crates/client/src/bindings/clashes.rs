//! The hotkeys that fire on the same press as another (`Trigger::co_fires`), as they fire now.

use std::collections::HashMap;

use model::{Cheat, Chord, Ref, Trigger};

use super::{Store, Target, ValueKey};

type Clashes = HashMap<Target, Vec<Target>>;

/// A sheet's keys, as laid on it.
pub struct Bound<'a> {
    pub trainer: &'a Ref,
    pub cheats: &'a [Cheat],
    pub slots: &'a [Vec<Option<Chord>>],
    pub values: &'a [Vec<ValueKey>],
    /// Its collections' keys, by their ids.
    pub collections: Vec<(u32, Chord)>,
    pub live: bool,
}

impl Store {
    /// For each hotkey another fires with, those others. A sheet clashes with itself and the app; only live sheets
    /// also clash with one another.
    pub fn clashes<'a>(&self, sheets: impl IntoIterator<Item = Bound<'a>>) -> Clashes {
        let globals: Vec<_> = self.globals().map(|(global, trigger)| (Target::Global(global), trigger)).collect();
        let mut clashes = Clashes::default();
        relate(&mut clashes, &globals, &globals, true);
        let mut armed = Vec::new();
        for Bound { trainer, cheats, slots, values, collections, live } in sheets {
            let collections =
                collections.into_iter().map(|(id, chord)| (Target::Collection { trainer: trainer.clone(), id }, Trigger::Chord(chord)));
            let bound: Vec<_> = cheats
                .iter()
                .zip(slots.iter().zip(values))
                .flat_map(|(cheat, (row, values))| {
                    let slots = row.iter().enumerate().filter_map(move |(slot, chord)| {
                        let target = Target::Cheat { trainer: trainer.clone(), cheat: cheat.id.clone(), slot };
                        Some((target, Trigger::Chord((*chord)?)))
                    });
                    let values = values.iter().filter_map(move |key| {
                        let target = Target::Value { trainer: trainer.clone(), cheat: cheat.id.clone(), id: key.id };
                        Some((target, Trigger::Chord(key.chord?)))
                    });
                    slots.chain(values)
                })
                .chain(collections)
                .collect();
            relate(&mut clashes, &bound, &bound, true);
            relate(&mut clashes, &bound, &globals, false);
            if live {
                relate(&mut clashes, &bound, &armed, false);
                armed.extend(bound);
            }
        }
        clashes
    }
}

/// Each pair of `a` and `b` that fires together, both ways; `same`: they are one list, a hotkey is not its own.
fn relate(clashes: &mut Clashes, a: &[(Target, Trigger)], b: &[(Target, Trigger)], same: bool) {
    for (at, (one, fires)) in a.iter().enumerate() {
        let others = if same { &b[at + 1..] } else { b };
        for (other, _) in others.iter().filter(|(_, with)| fires.co_fires(*with)) {
            if let (Target::Global(a), Target::Global(b)) = (one, other)
                && !a.overlaps(*b)
            {
                continue;
            }
            clashes.entry(one.clone()).or_default().push(other.clone());
            clashes.entry(other.clone()).or_default().push(one.clone());
        }
    }
}
