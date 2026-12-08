use std::{sync::Arc, time::Duration};

use crate::{Chord, Rival, Runner, Target, Text};

/// A trainer's cheat list, as the user sees it, and what running exactly this list takes.
pub struct Trainer {
    pub cheats: Vec<Cheat>,
    /// Ids of the cheats the user pinned.
    pub pinned: Vec<String>,
    /// Whether a run of it tells where the player is, and can move the player.
    pub location: bool,
    pub teleport: bool,
    /// What to read before playing, markdown.
    pub notes: Option<String>,
    /// Which release of its trainer this is, when the source keeps a history (`TrainerVersion::id`).
    pub version: Option<String>,
    pub plan: Plan,
}

/// One release of a game's trainer, as the source's history lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainerVersion {
    /// What `Trainers::trainer` is asked for; the source's own, never shown.
    pub id: String,
    /// The release's date, as the source gives it (ISO 8601); `None` for one not released.
    pub released: Option<String>,
    pub cheats: u32,
    /// The game builds it supports.
    pub builds: Vec<u32>,
}

#[derive(Clone)]
pub struct Plan {
    pub target: Target,
    pub launch: Launch,
    /// What a start of ours passes the game, remote text; a launcher that takes none ignores it.
    pub launch_arguments: Option<String>,
    /// How long a start of ours waits for the game, when the trainer says.
    pub launch_within: Option<Duration>,
    /// Closed before the game is looked for.
    pub rival: Option<Rival>,
    pub runner: Arc<dyn Runner>,
}

/// Who starts the game when it is not running.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Launch {
    /// The user; the run waits.
    User,
    /// The run.
    Start,
    /// The run only: a game started otherwise runs what this start avoids (an anti-cheat), so it is refused.
    Required,
}

pub struct Cheat {
    /// Unique within the trainer; pins refer to it.
    pub id: String,
    /// The variable the trainer sets; cheats may share one, and `None` sets nothing.
    pub key: Option<String>,
    pub name: String,
    /// Its section's id.
    pub category: String,
    /// The category in words; without them the category itself shows.
    pub category_name: Option<Text>,
    pub kind: Kind,
    pub args: Args,
    /// By slot (see `Kind::slots`), so a pair stays "decrease, increase" when one side is unset or unusable (`None`).
    pub hotkeys: Vec<Option<Chord>>,
    pub instructions: Option<String>,
    pub description: Option<String>,
    /// The cheat whose activation this one needs, as a hook before the value it reaches.
    pub parent: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Toggle,
    Number,
    Slider,
    Button,
    Selection,
    Unknown,
}

impl Kind {
    /// Hotkey slots: a toggle flips, a button applies, a pair steps down and up (a selection wraps).
    pub fn slots(self) -> usize {
        match self {
            Self::Toggle | Self::Button => 1,
            Self::Number | Self::Slider | Self::Selection => 2,
            Self::Unknown => 0,
        }
    }
}

#[derive(Default, Debug, PartialEq)]
pub struct Args {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    /// A selection's labels; the value sent is the index.
    pub options: Vec<String>,
    /// A number typed, then applied with a button.
    pub button: bool,
    /// What a button cheat sends when pressed.
    pub pressed: f64,
    /// Each value is a write the game then owns, not a state: no rest to go back to, never kept or reset.
    pub once: bool,
}

impl Args {
    /// Never panics: trainers may send `min > max`.
    pub fn clamp(&self, value: f64) -> f64 {
        value.max(self.min.unwrap_or(f64::MIN)).min(self.max.unwrap_or(f64::MAX))
    }

    /// What a number or a slider moves by: trainers may send none, zero or less.
    pub fn stride(&self) -> f64 {
        self.step.filter(|step| *step > 0.).unwrap_or(1.)
    }
}
