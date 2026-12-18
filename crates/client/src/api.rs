//! The remote panel's protocol, as JSON: what the app shows a device (`View`) and what a device asks (`Command`).
//! The panel's TypeScript is generated from these types (`web/panel/src/api.ts`).

use model::{Cheat, Kind};
use serde::{Deserialize, Serialize};

use crate::trainer::Span;

mod link;
mod map;

pub use link::{Ask, Feed, Seen, ServerSide, Views, coalesce, link};
pub use map::{MAP_BODY, MAP_SCENE, MapAction, MapCard, MapGroup, MapLabel, MapPin, MapProgress, MapRegion, MapResource, MapScene, MapSet};

/// Bumped with any change of a view's or a command's shape.
pub const VERSION: u32 = 7;

/// Closed script hint for the panel's CSS font stack (only scripts for languages Impulse ships).
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum PanelScript {
    #[default]
    Default,
    CjkSc,
    CjkTc,
    Ja,
}

/// What the app shows; each replaces the last of its type.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum View {
    /// First on each connection.
    Hello {
        version: u32,
    },
    /// The desktop's theme as the web kit's CSS custom properties (`tweak_theme::css`), with no backdrop.
    Theme {
        vars: Vec<(String, String)>,
    },
    /// Active UI language, projected override layers (`panel-*` only), and script for fonts.
    Locale {
        tag: String,
        layers: Vec<String>,
        script: PanelScript,
    },
    Library {
        games: Vec<Game>,
    },
    /// The open game's trainer. `sheet` changes with every other list; cheat commands name it.
    Trainer {
        sheet: u32,
        game: Option<u32>,
        trainer: Sheet,
    },
    /// Requested values by row. Game reports never make a row active for reset or collections.
    Values {
        sheet: u32,
        values: Vec<f64>,
        reported: Vec<(u32, f64)>,
        can_reset: bool,
        can_collect: bool,
        waits: Vec<bool>,
        sent: Vec<(u32, f64)>,
        refused: Vec<(u32, String)>,
    },
    /// `since`: when the run went live, in Unix seconds; `why`: why the last run failed, worded.
    Run {
        state: RunState,
        game: Option<u32>,
        since: Option<u64>,
        why: Option<String>,
    },
    /// The open game when it offers a map, without loading it.
    Maps {
        game: Option<u32>,
    },
    /// A zero scene is pending or failed. Only an unchanged base can reuse a camera and filters.
    Map {
        game: u32,
        base: u32,
        scene: u32,
        progress: u32,
        error: Option<String>,
    },
    Player {
        game: u32,
        scene: u32,
        run: Option<u32>,
        at: Option<(f64, f64)>,
        heading: Option<f64>,
        fresh: bool,
        target: Option<u32>,
        distance: Option<f64>,
        teleport: bool,
        tracking: bool,
        height: bool,
        shot: bool,
        busy: bool,
    },
    /// A failure or a refusal, worded; to the device that asked.
    Note {
        text: String,
    },
}

/// A game as the library lists it; `game` is a handle that stays while the app runs.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Game {
    pub game: u32,
    pub name: String,
    pub favorite: bool,
    pub open: bool,
    pub live: bool,
    /// Why a run cannot start, worded; none when it can.
    pub blocked: Option<String>,
    /// The game has a cover: `/art/<game>` serves it once the window has shown it, else answers 404.
    pub art: bool,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Sheet {
    /// No game open, or one without a trainer.
    None,
    Pending,
    Failed {
        why: String,
    },
    Ready {
        sections: Vec<Section>,
        cheats: Vec<CheatRow>,
        collections: Vec<Collection>,
    },
}

/// A section as the window prints it, pinned first, with every row shown: the panel folds its own. A `key` names a
/// fold, the same across the trainer's revisions.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Section {
    pub key: String,
    pub name: String,
    pub pinned: bool,
    pub lines: Vec<Line>,
}

/// A line of a section, in order; `level`: how many groups in, under the section. Cheats are indexes.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "line", rename_all = "snake_case")]
pub enum Line {
    /// A deeper group's header, at `level` 1 and down; the lines after it are its own until one of its level or less.
    Group {
        key: String,
        name: String,
        level: u32,
    },
    Row {
        cheat: u32,
        level: u32,
    },
    /// What cannot be set in the group above, on one line that opens: `kinds` worded ("Lua, text").
    Unsupported {
        key: String,
        level: u32,
        kinds: String,
        cheats: Vec<u32>,
    },
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CheatRow {
    pub name: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub pinned: bool,
    /// Only a top row that can be set takes a pin.
    pub pinnable: bool,
    /// The bound hotkeys as the desktop's caps print them (`↓ F4`); none for a mod without keys.
    pub keys: Vec<String>,
    pub control: Control,
    /// The cheat it waits on, by index.
    pub parent: Option<u32>,
    /// How many parents up it nests.
    pub depth: u32,
    /// A value's actions (its freeze, a set, a step), drawn on its row, by index.
    pub actions: Vec<u32>,
    /// An action's label on its value's row ("Freeze", "= 100000").
    pub label: Option<String>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Control {
    Toggle,
    Button,
    /// `apply`: typed, then sent with a button; `once`: a one-time write, sent and then the game's (Send).
    Number {
        min: Option<f64>,
        max: Option<f64>,
        step: f64,
        apply: bool,
        add: bool,
        once: bool,
    },
    Slider {
        min: f64,
        max: f64,
        step: f64,
    },
    Selection {
        options: Vec<String>,
        presets: Vec<f64>,
        apply: bool,
        add: bool,
    },
    Readout {
        options: Vec<String>,
    },
    None,
}

impl Control {
    pub fn of(cheat: &Cheat) -> Self {
        let args = &cheat.args;
        let apply = args.button.is_some();
        let add = args.button == Some(model::Apply::Add);
        match cheat.kind {
            Kind::Toggle => Self::Toggle,
            Kind::Button => Self::Button,
            Kind::Number => Self::Number { min: args.min, max: args.max, step: args.stride(), apply, add, once: args.once },
            Kind::Slider => {
                let Span { min, max, step } = Span::of(args);
                Self::Slider { min, max, step }
            }
            Kind::Selection => Self::Selection { options: args.options.clone(), presets: args.presets.clone(), apply, add },
            Kind::Readout => Self::Readout { options: args.options.clone() },
            Kind::Unknown => Self::None,
        }
    }
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Collection {
    pub name: String,
    pub icon: String,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Idle,
    Starting,
    Live,
    Stopping,
    /// The last run failed to start or ended failing; `Run::why` says why, until the next.
    Failed,
}

/// What a device asks. Cheat commands name the `sheet` they were made on; another sheet refuses them.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    WatchMap {
        game: Option<u32>,
    },
    Map {
        scene: u32,
        action: MapAction,
    },
    Open {
        game: u32,
    },
    Favorite {
        game: u32,
    },
    Start {
        game: u32,
    },
    /// Stops the run of `game` only.
    Stop {
        game: u32,
    },
    Set {
        sheet: u32,
        cheat: u32,
        value: f64,
    },
    Press {
        sheet: u32,
        cheat: u32,
    },
    Pin {
        sheet: u32,
        cheat: u32,
    },
    /// Every mod back at rest, as the window's RESET.
    Reset {
        sheet: u32,
    },
    /// Keeps the live values as a collection.
    Collect {
        sheet: u32,
        name: String,
    },
    Apply {
        sheet: u32,
        collection: u32,
    },
    Forget {
        sheet: u32,
        collection: u32,
    },
}

#[cfg(test)]
mod tests;
