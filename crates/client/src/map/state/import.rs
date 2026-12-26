//! What the user's account at the map's source keeps of it, taken into the map's state: found is only ever added,
//! the account's pins join the user's, known by their account id.

use model::{AccountMap, AccountPin, Map, Point};
use rustc_hash::{FxHashMap, FxHashSet};

use super::{Saved, UserPin, palette};

/// What an import changed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Imported {
    /// Pins newly marked found, the map's and the user's.
    pub found: usize,
    pub added: usize,
    pub updated: usize,
}

impl Saved {
    /// An account pin taken before is updated from it, unless the user deleted it here.
    pub fn import(&mut self, map: &Map, account: &AccountMap) -> Imported {
        let mut imported = Imported::default();
        // A remote id that is no pin of the map would only bloat the file.
        let pins: FxHashSet<&str> = map.pins.iter().map(|pin| pin.id.as_str()).collect();
        for id in account.found.iter().filter(|id| pins.contains(id.as_str())) {
            imported.found += usize::from(self.set_found(id, true));
        }
        if account.pins.is_empty() {
            return imported;
        }
        let mut taken = FxHashMap::default();
        for (index, pin) in self.mine.pins.iter().enumerate() {
            if let Some(id) = &pin.account {
                taken.entry(id.clone()).or_insert(index);
            }
        }
        let mut live = self.my_pins().count();
        for pin in &account.pins {
            let at = pin.at.or_else(|| pin.position.zip(map.frame.as_ref()).map(|(position, frame)| frame.to_map(position)));
            // A plane point out of range would be written as null, and the file not read again.
            let Some(at) = at.filter(|at| at.x.is_finite() && at.y.is_finite()) else { continue };
            let id = match taken.get(&pin.id) {
                Some(&index) if self.mine.pins[index].deleted => continue,
                Some(&index) => {
                    imported.updated += usize::from(self.refresh(index, pin, at));
                    self.mine.pins[index].id.clone()
                }
                None => {
                    taken.insert(pin.id.clone(), self.mine.pins.len());
                    let color = pin.color.unwrap_or_else(|| palette(live));
                    live += 1;
                    imported.added += 1;
                    let (name, description, account) = (pin.name.clone(), pin.description.clone(), Some(pin.id.clone()));
                    self.push(UserPin { name, description, account, ..UserPin::new(at, pin.position, color) })
                }
            };
            if pin.found {
                imported.found += usize::from(self.set_found_mine(&id, true));
            }
        }
        imported
    }

    /// Brings the user's pin at `index` up to the account's `pin`, now at `at`; whether it changed.
    fn refresh(&mut self, index: usize, pin: &AccountPin, at: Point) -> bool {
        let kept = &self.mine.pins[index];
        let color = pin.color.unwrap_or(kept.color);
        let fresh = (&pin.name, &pin.description, color, (at.x, at.y), pin.position);
        if fresh == (&kept.name, &kept.description, kept.color, kept.at, kept.position) {
            return false;
        }
        let id = kept.id.clone();
        self.touch_pin(&id, |kept| {
            (kept.name, kept.description) = (pin.name.clone(), pin.description.clone());
            (kept.color, kept.at, kept.position) = (color, (at.x, at.y), pin.position);
        });
        true
    }
}
