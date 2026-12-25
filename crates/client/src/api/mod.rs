//! The remote panel's protocol, as JSON: what the app shows a device (`View`) and what a device asks (`Command`).
//! The panel's TypeScript is generated from these types (`web/panel/src/api.ts`).

mod link;
pub mod map;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use model::{Cheat, Kind};
use serde::{Deserialize, Serialize};

use crate::trainer::Span;

pub use link::{Ask, Feed, MapDemand, Seen, ServerSide, Views, Watch, coalesce, link};

/// Bumped with any change of a view's or a command's shape.
pub(crate) const VERSION: u32 = 15;

/// A face from this app's theme, identified only within the running app.
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FontFace {
    pub id: u32,
    pub family: String,
    /// A CSS weight, or the range of a variable font.
    pub weight: String,
    pub italic: bool,
}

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
        fonts: Vec<FontFace>,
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
    /// The open game's engines as the desktop's tabs, when two or more are on: `chosen` indexes `tabs`. Each tab's
    /// `engine` is a handle for `Command::Engine`.
    Engines {
        game: Option<u32>,
        sheet: u32,
        tabs: Vec<EngineTab>,
        chosen: u32,
    },
    /// A handle for the exact sheet and attempt, renewed even on a restart of identical content. `profile` stays with the
    /// trainer: what a page keeps for it (a filter, folds) goes by that.
    Trainer {
        sheet: u32,
        game: Option<u32>,
        profile: Option<u32>,
        trainer: Sheet,
    },
    /// The collections of the trainer `profile` names. Apart from its sheet: an edit on the desktop renews no sheet.
    Collections {
        sheet: u32,
        profile: Option<u32>,
        collections: Vec<Collection>,
    },
    /// Requested values by row, and the collection that is on. Game reports never make a row active for reset.
    Values {
        sheet: u32,
        values: Vec<f64>,
        reported: Vec<(u32, f64)>,
        can_reset: bool,
        collection: Option<u32>,
        waits: Vec<bool>,
        sent: Vec<(u32, f64)>,
        refused: Vec<(u32, String)>,
    },
    /// `run` addresses the selected attempt. `since` is the game's shared clock in Unix seconds.
    Run {
        state: RunState,
        game: Option<u32>,
        sheet: u32,
        run: Option<u32>,
        since: Option<u64>,
        why: Option<String>,
        conflict: Option<Conflict>,
    },
    /// `maps`: the game's maps by name, as the desktop's tabs; `chosen`: the one every screen shows.
    Maps {
        game: Option<u32>,
        maps: Vec<String>,
        chosen: u32,
    },
    MapState {
        game: u32,
        map: map::MapStatus,
    },
    /// To one socket: its watch's list, after the state that names its scene.
    MapList {
        list: Arc<map::MapList>,
    },
    MapPlayer {
        player: map::MapPlayer,
    },
    MapResult {
        scene: u32,
        request: u32,
        ok: bool,
        /// Earliest progress revision that can include this Found change.
        progress: Option<u32>,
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
    /// Listed only while it plays or a search finds it.
    pub hidden: bool,
    pub open: bool,
    pub live: bool,
    /// Why a run cannot start, worded; none when it can.
    pub blocked: Option<String>,
    /// The game has a cover: `/art/<game>` serves it once the window has shown it, else answers 404.
    pub art: bool,
}

/// An engine of the open game as its desktop tab prints it, worded by the app.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EngineTab {
    pub engine: u32,
    pub name: String,
    /// Its trainer's mods ("12 mods"), or none.
    pub badge: String,
    /// One of its trainers is live, whatever tab is selected.
    pub live: bool,
}

/// The question before a trainer joins a live game, as the window asks it.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Conflict {
    pub title: String,
    pub body: String,
    pub confirm: String,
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
    /// Typed, then sent: at most `size` characters, or bytes when `bytes` (hex, `??` for one kept).
    Text {
        size: Option<u32>,
        bytes: bool,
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
            Kind::Text => Self::Text { size: args.size, bytes: args.bytes },
            Kind::Unknown => Self::None,
        }
    }
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Collection {
    pub id: u32,
    pub name: String,
    pub icon: String,
    /// A place in the theme's hues.
    pub color: u8,
    /// Its members by cheat, with the value turning it on sets; without one it is only shown.
    pub mods: Vec<(u32, Option<f64>)>,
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
    /// Only the current game. `None` releases this socket's watch.
    WatchMap {
        game: Option<u32>,
    },
    /// Switches the map the desktop and every screen show: the tab at `map` in the last `Maps`, still named `name`.
    ChooseMap {
        game: u32,
        map: u32,
        name: String,
    },
    /// A retained map needs no player updates behind the trainer.
    MapActive {
        scene: u32,
        on: bool,
    },
    MapAction {
        scene: u32,
        request: u32,
        pin: u32,
        action: map::MapAction,
    },
    /// For this socket's map screen; another scene than the current ignores it.
    Map {
        scene: u32,
        command: map::MapCommand,
    },
    Open {
        game: u32,
    },
    Favorite {
        game: u32,
    },
    /// Selects a tab from the last engine list, without starting it.
    Engine {
        sheet: u32,
        engine: u32,
    },
    /// `acknowledged` must match the warning for this start.
    Start {
        sheet: u32,
        acknowledged: bool,
    },
    /// Cancels or stops the attempt `run` names, while it is still the selected one.
    Stop {
        run: u32,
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
    /// A `Control::Text` cheat's text.
    Write {
        sheet: u32,
        cheat: u32,
        text: String,
    },
    Pin {
        sheet: u32,
        cheat: u32,
    },
    Reset {
        sheet: u32,
    },
    /// Turns a collection on in place of the one that is on, or off.
    Activate {
        sheet: u32,
        collection: u32,
        on: bool,
    },
}
