//! What a collection does to a sheet, and what a row does to a collection.

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap};

use model::{Cheat, Kind};

use super::Sheet;
use crate::profile::{Active, Collection, Values};

impl Sheet {
    /// The collection that is on in the run.
    pub fn activated(&self) -> Option<&Active> {
        self.active.as_ref()
    }

    /// The writes that turn `to` on in place of the one that is on, or that one off: what it turned on goes to rest, what
    /// is on by hand stays. `own` takes the first part once they are written.
    pub fn switched(&self, to: Option<&Collection>) -> (Option<Active>, Vec<(usize, f64)>) {
        let was = self.turned_on();
        let mut values = self.rest(&was);
        let active = to.map(|to| {
            let own = |&(i, _): &(usize, f64)| !self.is_live(i) || was.contains_key(&self.cheats[i].id);
            values.extend(to.mods.clone());
            Active { collection: to.id, mods: self.wanted(&to.mods).filter(own).map(|(i, _)| self.cheats[i].id.clone()).collect() }
        });
        (active, self.changes(&values))
    }

    /// An active collection can still be turned off after its last applicable mod is removed.
    pub fn can_toggle(&self, collection: &Collection) -> bool {
        self.collection_on(collection.id) || self.wanted(&collection.mods).next().is_some()
    }

    pub fn collection_on(&self, id: u32) -> bool {
        self.active.as_ref().is_some_and(|active| active.collection == id)
    }

    /// The mods still on because the active collection turned them on.
    fn turned_on(&self) -> Values {
        let Some(active) = &self.active else { return Values::new() };
        let mut on = self.live_values();
        on.retain(|id, _| active.mods.contains(id));
        on
    }

    /// `active` is on in the run; a mod of its that did not come on is not its, and it is off once none of them is on.
    pub fn own(&mut self, active: Option<Active>) {
        self.active = active;
        let on = self.turned_on();
        self.active.take_if(|active| {
            let turned = !active.mods.is_empty();
            active.mods.retain(|id| on.contains_key(id));
            turned && active.mods.is_empty()
        });
    }

    pub(super) fn drop_active(&mut self, index: usize) {
        let (off, id) = (!self.is_live(index), &self.cheats[index].id);
        self.active.take_if(|active| off && active.mods.remove(id) && active.mods.is_empty());
    }

    /// The cheats by id.
    pub fn places(&self) -> HashMap<&str, usize> {
        self.cheats.iter().enumerate().map(|(i, cheat)| (cheat.id.as_str(), i)).collect()
    }

    /// The collections each row is in, itself or by an action on it, in their order; a row in none is left out.
    pub fn memberships(&self, collections: &[Collection]) -> HashMap<usize, Vec<u32>> {
        let mut rows: HashMap<usize, Vec<u32>> = HashMap::new();
        if collections.is_empty() {
            return rows;
        }
        let at = self.places();
        for collection in collections {
            for &index in collection.members().filter_map(|id| at.get(id)) {
                let of = rows.entry(self.outline.host(index)).or_default();
                if of.last() != Some(&collection.id) {
                    of.push(collection.id);
                }
            }
        }
        rows
    }

    /// Whether a collection keeps a value of `index`: of an action or a one-time write it only names it.
    pub fn collects(&self, index: usize) -> bool {
        self.defaults[index].is_some()
    }

    /// Whether a mod that has a rest is away from it.
    pub fn is_on(&self, index: usize) -> bool {
        self.defaults[index].is_some_and(|rest| self.values[index] != rest)
    }

    /// The `rows` still missing join, each with what it needs on; once all are in, all leave, with what needs them.
    pub fn toggle_members(&self, rows: &[usize], collection: &mut Collection) {
        let missing: Vec<usize> = rows.iter().copied().filter(|&row| self.pinnable(row) && !self.has_row(row, collection)).collect();
        if missing.is_empty() {
            return self.drop_members(rows, collection);
        }
        for row in missing {
            let on = self.actions(row).filter(|&action| self.is_live(action));
            for index in on.chain(self.with_parents(row)) {
                self.join(index, collection);
            }
        }
    }

    /// Takes the `rows` out, with their actions and what waits for them.
    pub fn drop_members(&self, rows: &[usize], collection: &mut Collection) {
        for at in self.with_dependents(rows) {
            collection.drop_mod(&self.cheats[at].id);
        }
    }

    /// Whether the row, or an action on it, is in `collection`.
    pub fn has_row(&self, row: usize, collection: &Collection) -> bool {
        self.on_row(row).any(|at| collection.has(&self.cheats[at].id))
    }

    /// With its value in the run; at rest a switch joins as on, and a number with none.
    fn join(&self, index: usize, collection: &mut Collection) {
        let Cheat { id, kind, .. } = &self.cheats[index];
        if collection.has(id) {
            return;
        }
        let value = match self.is_live(index) {
            true => Some(self.values[index]),
            false => (*kind == Kind::Toggle && self.collects(index)).then_some(1.),
        };
        collection.keep_mod(id, value);
    }

    /// `index` with `value` in `collection`. At rest it would turn nothing on: a switch leaves, another has no value.
    pub fn keep_member(&self, index: usize, value: f64, collection: &mut Collection) {
        let (Cheat { id, kind, .. }, held) = (&self.cheats[index], self.held(index, value));
        if held || *kind != Kind::Toggle {
            collection.keep_mod(id, held.then_some(value));
        } else {
            collection.drop_mod(id);
        }
    }

    /// The value of `index` in `collection`, at rest without one.
    pub fn member_value(&self, index: usize, collection: &Collection) -> f64 {
        collection.mods.get(&self.cheats[index].id).copied().unwrap_or_else(|| super::initial(&self.cheats[index]))
    }

    /// Every member with its value there (`member_value`).
    pub fn member_values(&self, collection: &Collection) -> impl Iterator<Item = (usize, f64)> {
        let members = self.cheats.iter().enumerate().filter(|(_, cheat)| collection.has(&cheat.id));
        members.map(|(index, _)| (index, self.member_value(index, collection)))
    }

    /// Replaces the members with what is on in the run.
    pub fn take_live(&self, collection: &mut Collection) {
        (collection.mods, collection.bare) = (self.live_values(), BTreeSet::new());
    }
}
