//! A trainer as the app holds it: the cheats, their values, the pins, the folded sections and the hotkeys in
//! effect, and how a hotkey steps a value.

mod collections;
mod outline;
mod shelf;
mod value_keys;
mod values;

pub use values::initial;
use values::{defaults, step};

use std::{
    collections::{HashMap, HashSet},
    sync::atomic::{AtomicU64, Ordering},
};

use model::{Args, Cheat, Chord, Kind, Plan, Ref, Trainer};
use outline::Outline;
pub use outline::{Line, Listing, PanelLine};
pub use shelf::{Shelf, Slot};
pub use value_keys::settle_key;

use crate::{
    bindings::ValueKey,
    library::Stamp,
    profile::{Active, TrainerProfile, Values},
};

/// The pinned section's id; the others are their category.
pub const PINNED: &str = "app:pinned";
/// The notes card's fold id.
pub const NOTES: &str = "app:notes";

/// A sheet's cheats by what they do (`Sheet::counts`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counts {
    pub work: usize,
    pub wait: usize,
    pub unsupported: usize,
}

/// One sheet's identity: made with it, never reused, so another copy of the same trainer is never taken for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SheetId(u64);

impl SheetId {
    fn fresh() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

pub struct Sheet {
    /// Fresh for each `new`, even for the same trainer, stamp and cheats: what a run holds and writes to.
    pub id: SheetId,
    /// Its profile's key.
    pub trainer: Ref,
    /// Fixed from `new`: `parents` is made from it.
    cheats: Vec<Cheat>,
    /// By cheat, then slot: the source's bindings, with the user's choices once their owner lays them over (`lay`).
    pub hotkeys: Vec<Vec<Option<Chord>>>,
    /// By cheat, in ascending creation stamp order for lookup by id.
    pub value_keys: Vec<Vec<ValueKey>>,
    /// What it was asked for; another stamp on the game means it is stale.
    pub stamp: Stamp,
    /// The disk copy was stale and its refresh failed: the next open asks again.
    pub stale: bool,
    /// Requested values, not game reports. Numeric presets keep the value, not its index.
    pub values: Vec<f64>,
    /// Only maintained state may be changed by bulk operations.
    defaults: Vec<Option<f64>>,
    pending: Vec<bool>,
    /// The last value the run's session took, per cheat: where a refused one goes back to, and what a run leaves on.
    taken: Vec<f64>,
    /// Per cheat, the number of its last write: only the answer to it puts a value back.
    writes: Vec<u32>,
    /// Per cheat, whether the run's session took a write of it.
    sent: Vec<bool>,
    /// The run's.
    active: Option<Active>,
    /// Per cheat, its parent's index; `None` too for a parent not listed, which never turns on.
    parents: Vec<Option<usize>>,
    outline: Outline,
    /// Fixed from `new`, as the cheats and the outline.
    counts: Counts,
    pub pinned: HashSet<usize>,
    /// Section and group ids.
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

/// The keys in effect, by cheat: the slots, then the value keys.
pub type Keys = (Vec<Vec<Option<Chord>>>, Vec<Vec<ValueKey>>);

/// What a hotkey does to a cheat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Set(f64),
    /// At this value already, the last that way: nothing to send.
    Stay(f64),
    /// A button's press: sent, kept nowhere.
    Press,
}

impl Sheet {
    pub fn new(trainer: Trainer, id: Ref, stamp: Stamp, profile: &TrainerProfile) -> Self {
        let Trainer { cheats, pinned, location, teleport, notes, version, plan } = trainer;
        let slots = |cheat: &Cheat| (0..cheat.kind.slots()).map(|slot| cheat.hotkeys.get(slot).copied().flatten()).collect();
        let at: HashMap<&str, usize> = cheats.iter().enumerate().map(|(index, cheat)| (cheat.id.as_str(), index)).collect();
        let parents: Vec<Option<usize>> = cheats.iter().map(|cheat| at.get(cheat.parent.as_deref()?).copied()).collect();
        let outline = Outline::new(&cheats, &at, &parents);
        let counts = tally(&cheats, &outline);
        let mut sheet = Self {
            id: SheetId::fresh(),
            trainer: id,
            values: cheats.iter().map(initial).collect(),
            taken: cheats.iter().map(initial).collect(),
            defaults: defaults(&cheats, &outline),
            pending: vec![false; cheats.len()],
            writes: vec![0; cheats.len()],
            sent: vec![false; cheats.len()],
            active: None,
            parents,
            outline,
            counts,
            pinned: HashSet::new(),
            hotkeys: cheats.iter().map(slots).collect(),
            value_keys: vec![Vec::new(); cheats.len()],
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
        sheet.pinned = sheet.pins(|id| pinned.iter().any(|pin| pin == id));
        sheet.restore(profile);
        sheet
    }

    /// The user's pins replace the source's, and a deleted collection is no longer on. Default folds apply until the
    /// first explicit fold choice.
    pub fn restore(&mut self, profile: &TrainerProfile) {
        if let Some(own) = &profile.pinned {
            self.pinned = self.pins(|id| own.contains(id));
        }
        self.active.take_if(|active| profile.collection(active.collection).is_none());
        // The notes' fold is no choice about the list.
        let chosen = profile.folds_chosen || !profile.folded_labels.is_empty() || profile.folded.iter().any(|id| id != NOTES);
        let labels = profile.folded_labels.iter().filter_map(|label| self.section(label));
        let mut folded: HashSet<String> = profile.folded.iter().cloned().chain(labels).collect();
        if !chosen {
            folded.extend(self.default_folds());
        }
        self.folded = folded;
    }

    /// Hosted actions share the value's pin.
    fn pins(&self, pinned: impl Fn(&str) -> bool) -> HashSet<usize> {
        (0..self.cheats.len()).filter(|&index| self.pinnable(index) && pinned(&self.cheats[index].id)).collect()
    }

    /// The section v1 printed as `label`.
    fn section(&self, label: &str) -> Option<String> {
        if label == "PINNED" {
            return Some(PINNED.to_owned());
        }
        self.cheats.iter().find(|cheat| cheat.category.to_uppercase() == label).map(|cheat| cheat.category.clone())
    }

    /// Pins those of `rows` not pinned yet in `profile`, or unpins all once they are: other releases keep theirs.
    /// `restore` shows them.
    pub fn toggle_pins(&self, rows: &[usize], profile: &mut TrainerProfile) {
        let ids = || rows.iter().filter(|&&index| self.pinnable(index)).map(|&index| &self.cheats[index].id);
        let pinned = profile.pinned.get_or_insert_with(|| self.pinned.iter().map(|&at| self.cheats[at].id.clone()).collect());
        if ids().all(|id| pinned.contains(id)) {
            ids().for_each(|id| _ = pinned.remove(id));
        } else {
            pinned.extend(ids().cloned());
        }
    }

    /// Folds or unfolds a section or group in `profile`; the labels this sheet has become ids, and the first choice
    /// keeps the folds in effect. `restore` shows it.
    pub fn toggle_fold(&self, section: &str, profile: &mut TrainerProfile) {
        if section != NOTES {
            self.keep_folds(profile);
        }
        if !profile.folded.remove(section) {
            profile.folded.insert(section.to_owned());
        }
    }

    fn keep_folds(&self, profile: &mut TrainerProfile) {
        for label in std::mem::take(&mut profile.folded_labels) {
            match self.section(&label) {
                Some(id) => drop(profile.folded.insert(id)),
                None => drop(profile.folded_labels.insert(label)),
            }
        }
        if !std::mem::replace(&mut profile.folds_chosen, true) {
            profile.folded.extend(self.folded.iter().cloned());
        }
    }

    pub fn reset(&mut self) {
        self.values = self.cheats.iter().map(initial).collect();
        self.taken.clone_from(&self.values);
        self.sent.fill(false);
        self.pending.fill(false);
        self.active = None;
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

    /// Its cheats by what they do: set at once, set once their parent is on, cannot be set (nested under one that
    /// cannot too, as the list folds them).
    pub fn counts(&self) -> Counts {
        self.counts
    }

    pub fn parent(&self, index: usize) -> Option<usize> {
        self.parents[index]
    }

    /// Whether `value` may reach the session now: to rest, or with its parent's activation taken.
    pub fn sendable(&self, index: usize, value: f64) -> bool {
        !self.unsupported(index)
            && self.cheats[index].kind != Kind::Readout
            && (self.defaults[index] == Some(value) || self.parent_on(index, &self.taken))
    }

    /// Whether a text may reach the session now: its parent's activation taken.
    pub fn takes_text(&self, index: usize) -> bool {
        !self.unsupported(index) && self.cheats[index].kind == Kind::Text && self.parent_on(index, &self.taken)
    }

    fn parent_on(&self, index: usize, values: &[f64]) -> bool {
        self.cheats[index].parent.is_none() || self.parent(index).is_some_and(|at| self.held(at, values[at]))
    }

    /// Sets `index`, unless it waits for its parent (`ready`): to rest it never does. The write's number, for `answered`.
    pub fn set(&mut self, index: usize, value: f64) -> Option<u32> {
        let cheat = self.cheats.get(index)?;
        if self.unsupported(index)
            || !value.is_finite()
            || matches!(cheat.kind, Kind::Button | Kind::Readout | Kind::Text)
            || !in_options(cheat, value)
            || self.defaults[index] != Some(value) && !self.ready(index)
        {
            return None;
        }
        self.pending[index] = true;
        self.values[index] = value;
        self.writes[index] = self.writes[index].wrapping_add(1);
        self.drop_active(index);
        Some(self.writes[index])
    }

    /// The session's answer to `index`'s write `write` of `sent`, in the order sent: taken, or refused and back to the
    /// last taken unless written since.
    /// Whether it was a one-time write taken (`sent`).
    pub fn answered(&mut self, index: usize, write: u32, sent: f64, taken: bool) -> bool {
        if self.writes[index] == write {
            self.pending[index] = false;
        }
        if taken {
            self.taken[index] = sent;
            self.sent[index] = true;
            return self.cheats[index].args.once;
        }
        if self.writes[index] == write {
            self.values[index] = self.taken[index];
            self.drop_active(index);
        }
        false
    }

    /// Whether a write of it still waits for its answer.
    pub fn answering(&self, index: usize) -> bool {
        self.pending[index]
    }

    /// The last value of a one-time cheat the run's session took: the game owns it from then on.
    pub fn sent(&self, index: usize) -> Option<f64> {
        (self.cheats[index].args.once && self.sent[index]).then_some(self.taken[index])
    }

    pub fn step(&self, index: usize, slot: usize, reported: Option<f64>) -> Option<Step> {
        self.step_from(index, slot, self.current(index, reported))
    }

    /// `step` from `value`, one the run does not have.
    pub fn step_from(&self, index: usize, slot: usize, value: f64) -> Option<Step> {
        step(self.cheats.get(index)?, value, slot)
    }
}

/// `cheats` by what they do, as `outline` folds them.
fn tally(cheats: &[Cheat], outline: &Outline) -> Counts {
    let unsupported = (0..cheats.len()).filter(|&at| outline.unsupported(at)).count();
    let wait = cheats.iter().enumerate().filter(|(at, cheat)| !outline.unsupported(*at) && cheat.parent.is_some()).count();
    Counts { work: cheats.len() - unsupported - wait, wait, unsupported }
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

    /// Where `value` sits, 0 at the start to 1 at the end.
    pub fn share(self, value: f64) -> f64 {
        (value - self.min) / (self.max - self.min)
    }

    /// Where `value` sits among the `stops`, 0 to the last: a slider's own f32 would round a large value.
    pub fn position(self, value: f64) -> f32 {
        (self.share(value) * f64::from(self.stops() - 1)) as f32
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

/// Whether a cheat of `kind` takes value keys: a toggle already flips, a button already applies.
pub fn takes_value_keys(kind: Kind) -> bool {
    matches!(kind, Kind::Number | Kind::Slider | Kind::Selection)
}

/// A selection takes only its options' exact values; any other kind takes any value here.
fn in_options(cheat: &Cheat, value: f64) -> bool {
    cheat.kind != Kind::Selection || cheat.args.option_index(value).is_some()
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
        Kind::Selection => {
            let choice = if args.presets.is_empty() { value.round() } else { value };
            args.option_index(choice).map(|_| choice)
        }
        Kind::Readout | Kind::Button | Kind::Text | Kind::Unknown => None,
    }
}

/// A whole step from a fractional start must keep the fraction.
fn round_to(value: f64, args: &Args, step: f64) -> f64 {
    let decimals = |x: f64| x.to_string().split_once('.').map_or(0, |(_, fraction)| fraction.len());
    let precision = decimals(step).max(args.min.map_or(0, decimals)).max(args.initial.map_or(0, decimals));
    let scale = 10_f64.powi(precision as i32);
    let rounded = (value * scale).round() / scale;
    // Far past f64's range the scale overflows: the step is then too coarse to drift.
    if rounded.is_finite() { rounded } else { value }
}

#[cfg(test)]
pub(crate) mod tests;
