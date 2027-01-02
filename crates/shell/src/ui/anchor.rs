//! What a tour points at, a const per target: a view wraps its element in `tweak_ui::widgets::anchor` and knows no tour.

use tweak_ui::widgets::Anchor;

pub const SEARCH: Anchor = Anchor::new("search");
/// The sidebar's ADD GAME.
pub const ADD: Anchor = Anchor::new("add");
pub const LOG: Anchor = Anchor::new("log");
/// The first cheat's hotkey caps.
pub const CAP: Anchor = Anchor::new("cap");
/// The hotkeys' state in the status bar.
pub const HOTKEYS: Anchor = Anchor::new("hotkeys");
pub const SETTINGS: Anchor = Anchor::new("settings");
pub const REMOTE: Anchor = Anchor::new("remote");
/// The status bar's links: GitHub, Discord, a bug report, support.
pub const LINKS: Anchor = Anchor::new("links");
pub const HELP: Anchor = Anchor::new("help");
/// A plugin's line in the status bar and its panel on the game's page, by where they stand.
pub const PLUGIN_LINE: Anchor = Anchor::new("plugin-line");
pub const PLUGIN_PANEL: Anchor = Anchor::new("plugin-panel");
/// The map's VIEW row.
pub const MAP_VIEW: Anchor = Anchor::new("map-view");
/// The map sidebar's tree or list.
pub const MAP_TREE: Anchor = Anchor::new("map-tree");
/// Opens the panel of the pins in the game.
pub const MAP_PINS: Anchor = Anchor::new("map-pins");
/// In that panel, their switch.
pub const MAP_PINS_ON: Anchor = Anchor::new("map-pins-on");
pub const MAP_LAYERS: Anchor = Anchor::new("map-layers");
pub const MAP_MORE: Anchor = Anchor::new("map-more");
// In `⋯`.
pub const MAP_PIN_HERE: Anchor = Anchor::new("map-pin-here");
pub const MAP_DATA: Anchor = Anchor::new("map-data");
pub const MAP_TOUR: Anchor = Anchor::new("map-tour");
