//! A trainer as the app holds it: the cheats, their values, the pins, the folded sections and the hotkeys in
//! effect, and how a hotkey steps a value.

mod shelf;

use std::collections::{HashMap, HashSet};

use model::{Args, Cheat, Chord, Kind, Plan, Ref, Trainer};
pub use shelf::Shelf;

use crate::{
    library::Stamp,
    profile::{TrainerProfile, Values},
};

/// The pinned section's id; the others are their category.
pub const PINNED: &str = "app:pinned";
/// The notes card's fold id.
pub const NOTES: &str = "app:notes";

pub struct Sheet {
    /// Its profile's key.
    pub trainer: Ref,
    /// Fixed from `new`: `parents` is made from it.
    cheats: Vec<Cheat>,
    /// By cheat, then slot: the source's bindings, with the user's choices once their owner lays them over.
    pub hotkeys: Vec<Vec<Option<Chord>>>,
    /// What it was asked for; another stamp on the game means it is stale.
    pub stamp: Stamp,
    /// The disk copy was stale and its refresh failed: the next open asks again.
    pub stale: bool,
    /// One per cheat: 0 or 1 for a toggle, the option index for a selection, else the number.
    pub values: Vec<f64>,
    /// The last value the run's session took, per cheat: where a refused one goes back to, and what a run leaves on.
    taken: Vec<f64>,
    /// Per cheat, the number of its last write: only the answer to it puts a value back.
    writes: Vec<u32>,
    /// Per cheat, its parent's index; `None` too for a parent not listed, which never turns on.
    parents: Vec<Option<usize>>,
    pub pinned: HashSet<usize>,
    /// Section ids.
    pub folded: HashSet<String>,
    /// Whether a run tells where the player is, and can move them.
    pub location: bool,
    pub teleport: bool,
    /// Markdown to read before playing.
    pub notes: Option<String>,
    /// Which release it is (`TrainerVersion::id`), when its source keeps a history.
    pub version: Option<String>,
    pub plan: Plan,
}

/// What a hotkey does to a cheat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Set(f64),
    /// A button's press: sent, kept nowhere.
    Press,
}

impl Sheet {
    pub fn new(trainer: Trainer, id: Ref, stamp: Stamp, profile: &TrainerProfile) -> Self {
        let Trainer { cheats, pinned, location, teleport, notes, version, plan } = trainer;
        let slots = |cheat: &Cheat| (0..cheat.kind.slots()).map(|slot| cheat.hotkeys.get(slot).copied().flatten()).collect();
        let at: HashMap<&str, usize> = cheats.iter().enumerate().map(|(index, cheat)| (cheat.id.as_str(), index)).collect();
        let parents = cheats.iter().map(|cheat| at.get(cheat.parent.as_deref()?).copied()).collect();
        let mut sheet = Self {
            trainer: id,
            values: cheats.iter().map(initial).collect(),
            taken: cheats.iter().map(initial).collect(),
            writes: vec![0; cheats.len()],
            parents,
            pinned: (0..cheats.len()).filter(|&index| pinned.contains(&cheats[index].id)).collect(),
            hotkeys: cheats.iter().map(slots).collect(),
            cheats,
            stamp,
            stale: false,
            folded: HashSet::new(),
            location,
            teleport,
            notes,
            version,
            plan,
        };
        sheet.restore(profile);
        sheet
    }

    /// The user's pins, once there are any, replace the source's; the folds are theirs.
    pub fn restore(&mut self, profile: &TrainerProfile) {
        if let Some(own) = &profile.pinned {
            self.pinned = (0..self.cheats.len()).filter(|&index| own.contains(&self.cheats[index].id)).collect();
        }
        let labels = profile.folded_labels.iter().filter_map(|label| self.section(label));
        let folded = profile.folded.iter().cloned().chain(labels).collect();
        self.folded = folded;
    }

    /// The section v1 printed as `label`.
    fn section(&self, label: &str) -> Option<String> {
        if label == "PINNED" {
            return Some(PINNED.to_owned());
        }
        self.cheats.iter().find(|cheat| cheat.category.to_uppercase() == label).map(|cheat| cheat.category.clone())
    }

    /// The cheats by section id as the list shows them: `PINNED` first, then each category in the trainer's order.
    pub fn sections(&self) -> Vec<(&str, Vec<usize>)> {
        let mut sections = vec![(PINNED, Vec::new())];
        for (index, cheat) in self.cheats.iter().enumerate() {
            let at = match self.pinned.contains(&index) {
                true => 0,
                false => sections.iter().position(|(id, _)| *id == cheat.category).unwrap_or_else(|| {
                    sections.push((&cheat.category, Vec::new()));
                    sections.len() - 1
                }),
            };
            sections[at].1.push(index);
        }
        sections
    }

    /// Pins or unpins a cheat in `profile`, the trainer's pins: other releases keep theirs. `restore` shows them.
    pub fn toggle_pin(&self, index: usize, profile: &mut TrainerProfile) {
        let pinned = profile.pinned.get_or_insert_with(|| self.pinned.iter().map(|&at| self.cheats[at].id.clone()).collect());
        let id = &self.cheats[index].id;
        if !pinned.remove(id) {
            pinned.insert(id.clone());
        }
    }

    /// Folds or unfolds a section in `profile`; the labels this sheet has become ids. `restore` shows it.
    pub fn toggle_fold(&self, section: &str, profile: &mut TrainerProfile) {
        for label in std::mem::take(&mut profile.folded_labels) {
            match self.section(&label) {
                Some(id) => drop(profile.folded.insert(id)),
                None => drop(profile.folded_labels.insert(label)),
            }
        }
        if !profile.folded.remove(section) {
            profile.folded.insert(section.to_owned());
        }
    }

    pub fn reset(&mut self) {
        self.values = self.cheats.iter().map(initial).collect();
        self.taken.clone_from(&self.values);
    }

    /// Whether `index` can be set on: it has no parent, or its parent is on. Sent in order, a child's value reaches the
    /// session after its parent's activation.
    pub fn ready(&self, index: usize) -> bool {
        self.parent_on(index, &self.values)
    }

    /// Off and not settable until its parent is on; one still on can always go to rest.
    pub fn waits(&self, index: usize) -> bool {
        !self.ready(index) && !self.is_live(index)
    }

    pub fn cheats(&self) -> &[Cheat] {
        &self.cheats
    }

    pub fn parent(&self, index: usize) -> Option<usize> {
        self.parents[index]
    }

    /// Whether `value` may reach the session now: to rest, or with its parent's activation taken.
    pub fn sendable(&self, index: usize, value: f64) -> bool {
        resting(&self.cheats[index], value) || self.parent_on(index, &self.taken)
    }

    fn parent_on(&self, index: usize, values: &[f64]) -> bool {
        self.cheats[index].parent.is_none() || self.parent(index).is_some_and(|at| held(&self.cheats[at], values[at]))
    }

    /// Sets `index`, unless it waits for its parent (`ready`): to rest it never does. The write's number, for `answered`.
    pub fn set(&mut self, index: usize, value: f64) -> Option<u32> {
        if !resting(&self.cheats[index], value) && !self.ready(index) {
            return None;
        }
        self.values[index] = value;
        self.writes[index] = self.writes[index].wrapping_add(1);
        Some(self.writes[index])
    }

    /// The session's answer to `index`'s write `write` of `sent`, in the order sent: taken, or refused and back to the
    /// last taken unless written since.
    pub fn answered(&mut self, index: usize, write: u32, sent: f64, taken: bool) {
        if taken {
            self.taken[index] = sent;
        } else if self.writes[index] == write {
            self.values[index] = self.taken[index];
        }
    }

    /// Whether the cheat was moved away from its resting value.
    pub fn is_live(&self, index: usize) -> bool {
        held(&self.cheats[index], self.values[index])
    }

    pub fn active(&self) -> usize {
        (0..self.cheats.len()).filter(|&index| self.is_live(index)).count()
    }

    pub fn live_values(&self) -> Values {
        live(&self.cheats, &self.values)
    }

    /// What the session took and keeps on: what a run leaves.
    pub fn left(&self) -> Values {
        live(&self.cheats, &self.taken)
    }

    /// The rest values of the cheats in `values` that have one.
    pub fn rest(&self, values: &Values) -> Values {
        let named = self.cheats.iter().filter(|cheat| values.contains_key(&cheat.id));
        named.filter_map(|cheat| Some((cheat.id.clone(), rest(cheat)?))).collect()
    }

    /// What setting `values` changes, by cheat index, in an order each is `ready` in: what goes to rest children first,
    /// the others parents first (a parent comes before its children).
    pub fn changes(&self, values: &Values) -> Vec<(usize, f64)> {
        let (resting, on): (Vec<_>, Vec<_>) =
            changes(&self.cheats, &self.values, values).into_iter().partition(|&(index, value)| resting(&self.cheats[index], value));
        resting.into_iter().rev().chain(on).collect()
    }

    /// Every cheat of `values` present on this sheet is at its value.
    pub fn holds(&self, values: &Values) -> bool {
        self.cheats.iter().any(|cheat| wanted_value(cheat, values).is_some()) && self.changes(values).is_empty()
    }

    pub fn step(&self, index: usize, slot: usize) -> Option<Step> {
        step(&self.cheats[index], self.values[index], slot)
    }
}

/// Numbers stop at their bounds; selections wrap. Returns `None` when nothing changes.
fn step(cheat: &Cheat, value: f64, slot: usize) -> Option<Step> {
    let up = slot == 1;
    let next = match cheat.kind {
        Kind::Toggle => 1. - value.min(1.),
        Kind::Button => return Some(Step::Press),
        Kind::Number | Kind::Slider => {
            let step = cheat.args.stride();
            cheat.args.clamp(round_to(if up { value + step } else { value - step }, &cheat.args, step))
        }
        Kind::Selection => {
            let count = cheat.args.options.len() as f64;
            if count == 0. {
                return None;
            }
            (value + if up { 1. } else { -1. }).rem_euclid(count)
        }
        Kind::Unknown => return None,
    };
    (next != value).then_some(Step::Set(next))
}

fn wanted_value(cheat: &Cheat, wanted: &Values) -> Option<f64> {
    let value = cheat.args.clamp(*wanted.get(&cheat.id)?);
    let fits = value.is_finite()
        && match cheat.kind {
            Kind::Button | Kind::Unknown => false,
            Kind::Selection => value.fract() == 0. && (0. ..cheat.args.options.len() as f64).contains(&value),
            Kind::Toggle | Kind::Number | Kind::Slider => true,
        };
    fits.then_some(value)
}

/// `wanted` against `current`: each within its cheat's bounds. A button keeps no value.
fn changes(cheats: &[Cheat], current: &[f64], wanted: &Values) -> Vec<(usize, f64)> {
    cheats
        .iter()
        .enumerate()
        .filter_map(|(index, cheat)| wanted_value(cheat, wanted).filter(|&value| value != current[index]).map(|value| (index, value)))
        .collect()
}

/// The `values` held on, by cheat id.
fn live(cheats: &[Cheat], values: &[f64]) -> Values {
    let live = cheats.iter().zip(values).filter(|&(cheat, &value)| held(cheat, value) && value.is_finite());
    live.map(|(cheat, &value)| (cheat.id.clone(), value)).collect()
}

/// The value a cheat is off at; a write (`Args::once`) has none.
fn rest(cheat: &Cheat) -> Option<f64> {
    (!cheat.args.once).then(|| cheat.args.min.unwrap_or(0.))
}

/// Its rest, or where a write's control starts.
pub fn initial(cheat: &Cheat) -> f64 {
    rest(cheat).unwrap_or_else(|| cheat.args.clamp(0.))
}

fn resting(cheat: &Cheat, value: f64) -> bool {
    rest(cheat) == Some(value)
}

/// `value` is a state away from rest: one a run leaves, RESET undoes and a profile keeps.
fn held(cheat: &Cheat, value: f64) -> bool {
    rest(cheat).is_some_and(|rest| rest != value)
}

/// A slider's bounds; trainers may leave any of them out.
#[derive(Clone, Copy)]
pub struct Span {
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) step: f64,
}

impl Span {
    pub fn of(args: &Args) -> Self {
        let min = args.min.unwrap_or(0.);
        Self { min, max: args.max.filter(|max| *max > min).unwrap_or(min + 100.), step: args.stride() }
    }

    /// Where `value` sits among the `stops`, 0 to the last: a slider's own f32 would round a large value.
    pub fn position(self, value: f64) -> f32 {
        ((value - self.min) / (self.max - self.min) * f64::from(self.stops() - 1)) as f32
    }

    /// The value at a position among the `stops`, snapped; endpoints stay exact even when `max - min` is not a multiple of `step`.
    pub fn value(self, position: f32) -> f64 {
        if position <= 0. {
            return self.min;
        }
        if position >= f32::from(self.stops() - 1) {
            return self.max;
        }
        self.snap(self.min + (self.max - self.min) * f64::from(position) / f64::from(self.stops() - 1))
    }

    /// A slider's stops, ends included: each step, at most ten, so a coarse step never rounds back to where it was.
    pub fn stops(self) -> u8 {
        ((self.max - self.min) / self.step).round().clamp(1., 9.) as u8 + 1
    }

    /// Steps count from `min`, not from zero; values at or past the bounds keep the exact bound.
    fn snap(self, value: f64) -> f64 {
        if value >= self.max {
            return self.max;
        }
        if value <= self.min {
            return self.min;
        }
        (self.min + ((value - self.min) / self.step).round() * self.step).clamp(self.min, self.max)
    }
}

/// A typed or a device's `value` for `cheat`, as its control could set it; `None` when it cannot be one.
pub fn settle(cheat: &Cheat, value: f64) -> Option<f64> {
    let args = &cheat.args;
    match cheat.kind {
        _ if !value.is_finite() => None,
        Kind::Toggle => Some(if value == 0. { 0. } else { 1. }),
        Kind::Number => Some(args.clamp(value)),
        // Any value as precise as the step, not only its multiples: an integer step takes any integer. A bound off the
        // step's grid stays exact, as the window's track reaches it.
        Kind::Slider => {
            let span = Span::of(args);
            let inside = value > span.min && value < span.max;
            Some(if inside { round_to(value, args, span.step).clamp(span.min, span.max) } else { value.clamp(span.min, span.max) })
        }
        Kind::Selection => Some(value.round()).filter(|at| (0. ..args.options.len() as f64).contains(at)),
        Kind::Button | Kind::Unknown => None,
    }
}

/// Keeps the precision of both the step and `min`: adding 1 to 0.5 should give 1.5, not 2.
fn round_to(value: f64, args: &Args, step: f64) -> f64 {
    let decimals = |x: f64| x.to_string().split_once('.').map_or(0, |(_, fraction)| fraction.len());
    let scale = 10_f64.powi(decimals(step).max(args.min.map_or(0, decimals)) as i32);
    let rounded = (value * scale).round() / scale;
    // Far past f64's range the scale overflows: the step is then too coarse to drift.
    if rounded.is_finite() { rounded } else { value }
}

#[cfg(test)]
pub(crate) mod tests;
