#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashSet};

use model::{Apply, Cheat, Kind};

use super::{Outline, Sheet, Step, Values, in_options, round_to, settle};
use crate::profile::TrainerProfile;

/// Where the control starts. Not necessarily a value that may be written.
pub fn initial(cheat: &Cheat) -> f64 {
    let args = &cheat.args;
    args.initial.unwrap_or_else(|| if args.once { args.clamp(0.) } else { args.min.unwrap_or(0.) })
}

pub(super) fn defaults(cheats: &[Cheat], outline: &Outline) -> Vec<Option<f64>> {
    let mut blocked = HashSet::new();
    let mut defaults: Vec<_> = cheats
        .iter()
        .enumerate()
        .map(|(index, cheat)| {
            let args = &cheat.args;
            let value = initial(cheat);
            let state = match cheat.kind {
                Kind::Toggle | Kind::Slider | Kind::Number => true,
                Kind::Selection => args.option_index(value).is_some() || (args.presets.is_empty() && value == -1. && !args.unkept),
                _ => false,
            };
            if state && !outline.unsupported(index) && !args.once && args.button.is_none() {
                return Some(value);
            }
            if !matches!(cheat.kind, Kind::Readout | Kind::Unknown) {
                blocked.extend(cheat.key.as_deref());
            }
            None
        })
        .collect();
    // Another control on an action's variable can trigger that action too.
    for (cheat, default) in cheats.iter().zip(&mut defaults) {
        if cheat.key.as_deref().is_some_and(|key| blocked.contains(key)) {
            *default = None;
        }
    }
    defaults
}

/// Reject impossible reports rather than inventing a choice or clipping a GAME readout.
fn report(cheat: &Cheat, value: f64) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let args = &cheat.args;
    match cheat.kind {
        Kind::Number | Kind::Readout if args.options.is_empty() => Some(value),
        Kind::Slider => {
            let span = super::Span::of(args);
            Some(value.clamp(span.min, span.max))
        }
        Kind::Selection | Kind::Readout => {
            if args.presets.is_empty() && value == -1. {
                return Some(value);
            }
            args.option_index(value).map(|_| value)
        }
        _ => settle(cheat, value),
    }
}

impl Sheet {
    /// A queued change wins until the writer answers it.
    pub fn reported(&self, index: usize, value: f64) -> Option<f64> {
        if self.pending[index] {
            return None;
        }
        report(&self.cheats[index], value)
    }

    pub fn current(&self, index: usize, reported: Option<f64>) -> f64 {
        reported.and_then(|value| self.reported(index, value)).unwrap_or(self.values[index])
    }

    pub fn is_live(&self, index: usize) -> bool {
        self.held(index, self.values[index])
    }

    pub(super) fn held(&self, index: usize, value: f64) -> bool {
        self.defaults[index].is_some_and(|rest| rest != value)
    }

    pub fn active(&self) -> usize {
        (0..self.cheats.len()).filter(|&index| self.is_live(index)).count()
    }

    pub fn live_values(&self) -> Values {
        self.cheats.iter().enumerate().filter(|&(i, _)| self.is_live(i)).map(|(i, c)| (c.id.clone(), self.values[i])).collect()
    }

    /// Save only what the session actually took.
    pub fn left(&self) -> Values {
        self.cheats
            .iter()
            .enumerate()
            .filter(|&(i, _)| self.restores(i) && (self.held(i, self.taken[i]) || self.resent(i) && self.sent[i]))
            .map(|(i, c)| (c.id.clone(), self.taken[i]))
            .collect()
    }

    pub fn restores(&self, index: usize) -> bool {
        !self.cheats[index].args.unkept && (self.defaults[index].is_some() || self.resent(index))
    }

    /// A value applied by its Set button comes back at the next run, but has no known rest: never reset.
    fn resent(&self, index: usize) -> bool {
        let args = &self.cheats[index].args;
        args.button == Some(Apply::Set) && !args.once && !args.unkept && !self.unsupported(index)
    }

    /// A value of the user's that Save never brings back; an action leaves none.
    pub fn unsaved(&self, index: usize) -> bool {
        let Cheat { kind, args, .. } = &self.cheats[index];
        let valued = matches!(kind, Kind::Toggle | Kind::Slider | Kind::Number | Kind::Selection);
        valued && !args.once && args.button != Some(Apply::Add) && !self.unsupported(index) && !self.restores(index)
    }

    pub fn can_save(&self) -> bool {
        (0..self.cheats.len()).any(|i| self.restores(i))
    }

    /// What a run starts with of the kept `values`, one per variable; none whose parent stays off, as `set` refuses it.
    pub fn restorable(&self, values: &Values) -> Vec<(usize, f64)> {
        let kept = self.valid(values).filter(|&(i, value)| self.restores(i) && (self.resent(i) || self.held(i, value)));
        let mut on = vec![false; self.cheats.len()];
        let comes = |&(i, value): &(usize, f64)| {
            let ready = self.cheats[i].parent.is_none() || self.parent(i).is_some_and(|at| on[at]);
            on[i] = ready && self.held(i, value);
            ready || self.defaults[i] == Some(value)
        };
        self.one_per_variable(kept).filter(comes).collect()
    }

    /// Takes the `rows` out of the kept `values`, with their actions and what waits for them.
    pub fn unsave(&self, rows: &[usize], values: &mut Values) {
        for at in self.with_dependents(rows) {
            values.remove(&self.cheats[at].id);
        }
    }

    /// Whether Save can keep the row: its value or an action on it.
    pub fn savable(&self, row: usize) -> bool {
        self.on_row(row).any(|at| self.restores(at))
    }

    /// Whether the user told Save to pass over the row.
    pub fn never_saved(&self, row: usize, profile: &TrainerProfile) -> bool {
        profile.never_saved.contains(&self.cheats[row].id)
    }

    /// `left`, less the rows Save passes over (`never`), with the actions on them.
    pub fn kept(&self, never: &BTreeSet<String>) -> Values {
        let mut left = self.left();
        for (index, cheat) in self.cheats.iter().enumerate() {
            if never.contains(&self.cheats[self.outline.host(index)].id) {
                left.remove(&cheat.id);
            }
        }
        left
    }

    /// Save passes over the `rows`, and forgets what it kept of them; once it does over all, it keeps them again.
    pub fn toggle_never_saved(&self, rows: &[usize], profile: &mut TrainerProfile) {
        let ids = || rows.iter().map(|&row| &self.cheats[row].id);
        if rows.iter().all(|&row| self.never_saved(row, profile)) {
            ids().for_each(|id| _ = profile.never_saved.remove(id));
        } else {
            profile.never_saved.extend(ids().cloned());
            self.unsave(rows, &mut profile.values);
        }
    }

    fn one_per_variable(&self, values: impl Iterator<Item = (usize, f64)>) -> impl Iterator<Item = (usize, f64)> {
        let mut taken = HashSet::new();
        values.filter(move |&(i, _)| self.cheats[i].key.as_deref().is_none_or(|key| taken.insert(key)))
    }

    fn valid<'a>(&'a self, values: &'a Values) -> impl Iterator<Item = (usize, f64)> + 'a {
        self.cheats.iter().enumerate().filter_map(|(i, cheat)| {
            let value = *values.get(&cheat.id)?;
            if !in_options(cheat, value) {
                return None;
            }
            Some((i, settle(cheat, value)?))
        })
    }

    pub(super) fn wanted<'a>(&'a self, values: &'a Values) -> impl Iterator<Item = (usize, f64)> + 'a {
        self.valid(values).filter(|&(i, _)| self.defaults[i].is_some())
    }

    fn reset_value(&self, index: usize) -> Option<f64> {
        self.defaults[index].filter(|&value| in_options(&self.cheats[index], value))
    }

    pub fn can_reset(&self) -> bool {
        (0..self.cheats.len()).any(|i| self.is_live(i) && self.reset_value(i).is_some())
    }

    pub fn rest(&self, values: &Values) -> Values {
        self.wanted(values).filter_map(|(i, _)| Some((self.cheats[i].id.clone(), self.reset_value(i)?))).collect()
    }

    /// Go to rest children first, turn on parents first.
    pub fn changes(&self, values: &Values) -> Vec<(usize, f64)> {
        let rests = |&(i, value): &(usize, f64)| self.defaults[i] == Some(value);
        let changed = self.wanted(values).filter(|&(i, value)| self.values[i] != value);
        let (off, on): (Vec<_>, Vec<_>) = changed.partition(rests);
        // Of two on one variable, the one that turns on.
        let (off, on): (Vec<_>, Vec<_>) = self.one_per_variable(on.into_iter().chain(off)).partition(rests);
        off.into_iter().rev().chain(on).collect()
    }
}

/// Positional choices wrap. Numeric presets follow the declared order and stop at either end.
pub(super) fn step(cheat: &Cheat, value: f64, slot: usize) -> Option<Step> {
    if slot >= cheat.kind.slots() {
        return None;
    }
    let args = &cheat.args;
    let up = slot == 1;
    let next = match cheat.kind {
        Kind::Toggle => {
            if value == 0. {
                1.
            } else {
                0.
            }
        }
        Kind::Button => return Some(Step::Press),
        Kind::Number | Kind::Slider => {
            let step = args.stride();
            settle(cheat, round_to(if up { value + step } else { value - step }, args, step))?
        }
        Kind::Selection => {
            let last = args.options.len().checked_sub(1)?;
            let at = match (args.option_index(value), up) {
                (Some(i), true) if i < last => i + 1,
                (Some(i), false) if i > 0 => i - 1,
                (Some(_), _) if !args.presets.is_empty() => return Some(Step::Stay(value)),
                (_, true) => 0,
                (_, false) => last,
            };
            args.option_value(at)?
        }
        Kind::Readout | Kind::Text | Kind::Unknown => return None,
    };
    Some(if next != value || args.once { Step::Set(next) } else { Step::Stay(value) })
}
