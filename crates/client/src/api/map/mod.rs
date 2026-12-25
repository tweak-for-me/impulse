//! Read-only JSON resources, and a watch's own list over them. Array positions are handles within one scene, never
//! source ids.

mod card;
mod gallery;
mod list;
mod project;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use serde::{Deserialize, Serialize};

pub use card::MapCard;
pub use project::MapIndex;
pub(super) use project::encode;

pub const PAGE_BYTES: usize = 1 << 20;
pub const SCENE_BYTES: usize = 16 * PAGE_BYTES;
pub const CARD_BYTES: usize = 256 << 10;
pub const TILE_BYTES: usize = 16 << 20;
/// A list goes over the socket: well under its write buffer.
pub(crate) const LIST_BYTES: usize = 256 << 10;
/// The most reads in flight, and of them bulk ones: the server's grants and the app's cold reads alike.
pub const READS: usize = 8;
pub const BULK_READS: usize = 6;
pub(super) const PER_DEVICE: usize = 4;
pub(super) const BULK_PER_DEVICE: usize = 3;

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum MapStatus {
    Loading,
    Failed {
        why: String,
    },
    Ready {
        base: u32,
        scene: u32,
        progress: u32,
        /// One bit per occurrence, in the same order as `MapList::places`.
        found: String,
        notes: u32,
        files: u32,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MapResource {
    Scene(u32),
    Pin(u32),
    Tile { set: u32, z: u8, x: u32, y: u32 },
    Symbol(u32),
    Picture { pin: u32, item: u32 },
}

impl MapResource {
    pub fn bulk(self) -> bool {
        matches!(self, Self::Tile { .. } | Self::Symbol(_) | Self::Picture { .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapError {
    Retired,
    Missing,
    Busy,
}

/// All pages share one encoded scene; the server sends only the requested slice.
pub type MapReply = Result<Arc<Vec<u8>>, MapError>;

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapScene {
    pub name: String,
    pub background: u32,
    pub sets: Vec<MapSet>,
    pub categories: Vec<MapCategory>,
    pub icons: Vec<MapIcon>,
    pub pins: Vec<MapPin>,
    pub labels: Vec<MapLabel>,
    pub regions: Vec<MapRegion>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapSet {
    pub name: String,
    pub size: u32,
    pub min: u8,
    pub max: u8,
    pub bounds: Option<[(f64, f64); 2]>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapCategory {
    pub name: String,
    pub groups: Vec<MapGroup>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapGroup {
    pub name: String,
    pub color: u32,
    pub icon: Option<u32>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapPin {
    pub at: (f64, f64),
    pub name: String,
    pub group: Option<(usize, usize)>,
    pub color: u32,
    pub icon: Option<u32>,
    pub above: Option<bool>,
    pub mine: bool,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapLabel {
    pub text: String,
    pub at: (f64, f64),
    pub color: u32,
    pub size: f32,
    pub zoom: (f32, f32),
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapRegion {
    pub color: u32,
    pub thickness: f32,
    pub zoom: (f32, f32),
    pub outlines: Vec<Vec<(f64, f64)>>,
}

#[derive(Serialize, Clone, PartialEq, Debug, Default)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapPlayer {
    pub scene: u32,
    pub run: Option<u32>,
    pub tracks: bool,
    pub teleports: bool,
    pub at: Option<(f64, f64)>,
    /// Radians clockwise from map up.
    pub bearing: Option<f64>,
    pub height: bool,
    pub route: u32,
    pub target: Option<u32>,
    pub distance: Option<f64>,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MapAction {
    Found { on: bool },
    Track { run: u32 },
    Stop { run: u32, route: u32 },
    Teleport { run: u32 },
}

#[derive(Serialize, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MapTeleport {
    Position,
    NeedsHeight,
}

#[derive(Serialize, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MapIcon {
    Glyph,
    Picture,
    Local,
}

/// One watch's list of its scene by the screen's own filters and search, as the desktop's sidebar counts. Bits are
/// base64, lowest first.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS, Default))]
pub struct MapList {
    pub scene: u32,
    /// The Found it counted, as `MapStatus::Ready` names it: shown only with that progress.
    pub progress: u32,
    /// The listed pins, by handle.
    pub places: String,
    /// Those the stage draws, when not all: a scoped list inspects a group that is off.
    pub stage: Option<String>,
    /// Found and total of the listed.
    pub tally: (usize, usize),
    /// Found and total listed per group, the scene's categories in order.
    pub groups: Vec<(usize, usize)>,
    /// The groups the filters hide, in the same order.
    pub hidden: String,
    /// The scene's regions the filters hide.
    pub regions: String,
    pub teleport_only: bool,
    /// TELEPORTABLE ONLY applies: the trainer teleports on this map.
    pub teleports: bool,
    /// The user's own pins show.
    pub pins: bool,
    pub query: String,
    pub scope: Option<(usize, usize)>,
    pub look: MapLook,
    /// Index in this scene's tile sets.
    pub set: usize,
    /// Found and total of what the built-in views choose from.
    pub available: (usize, usize),
    /// The user's views.
    pub views: Vec<MapViewName>,
    /// The views of the packs that are on, under each pack's name.
    pub packs: Vec<(String, Vec<MapViewName>)>,
    /// What the filters are; `None`: none of the views.
    pub view: Option<MapPick>,
    /// The saved view on differs from what it keeps.
    pub changed: bool,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapViewName {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MapPick {
    Builtin {
        view: MapBuiltin,
    },
    /// The user's or a pack's.
    Saved {
        id: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MapBuiltin {
    Everything,
    Unfound,
    Found,
    Nothing,
}

/// SHOW ON MAP's layers a phone draws.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS, Default))]
pub struct MapLook {
    pub labels: bool,
    pub regions: bool,
    pub clusters: bool,
}

/// A change to one watch's screen; groups are positions in the scene it names.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MapCommand {
    View {
        view: MapPick,
    },
    Group {
        category: usize,
        group: usize,
        shown: bool,
    },
    /// Every group of the category.
    Category {
        category: usize,
        shown: bool,
    },
    /// Hides every group but this one.
    ShowOnly {
        category: usize,
        group: usize,
    },
    TeleportOnly {
        on: bool,
    },
    Pins {
        shown: bool,
    },
    Query {
        query: String,
    },
    Scope {
        group: Option<(usize, usize)>,
    },
    Labels {
        on: bool,
    },
    Regions {
        on: bool,
    },
    Clusters {
        on: bool,
    },
    Style {
        set: usize,
    },
}
