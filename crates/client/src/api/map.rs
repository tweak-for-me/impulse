//! The panel sees only the effective layer and handles valid for that copy of the map.

use serde::{Deserialize, Serialize};

/// Maximum bytes in one HTTP map response.
pub const MAP_BODY: usize = 16 << 20;
/// Maximum cached JSON snapshot, served in pages of `MAP_BODY` bytes.
pub const MAP_SCENE: usize = 4 * MAP_BODY;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MapResource {
    Scene,
    Progress(u32),
    Pin(u32),
    Tile { set: u32, z: u8, x: u32, y: u32 },
    Icon(u32),
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum MapAction {
    Found { pin: u32, on: bool },
    Track { run: u32, pin: u32 },
    Stop { run: u32, pin: u32 },
    Teleport { run: u32, pin: u32 },
    PinHere { run: u32, shot: bool },
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapScene {
    pub name: String,
    pub background: u32,
    pub sets: Vec<MapSet>,
    pub groups: Vec<MapGroup>,
    pub pins: Vec<MapPin>,
    pub labels: Vec<MapLabel>,
    pub regions: Vec<MapRegion>,
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapSet {
    pub name: String,
    pub size: u32,
    pub min: u8,
    pub max: u8,
    pub bounds: Option<[(f64, f64); 2]>,
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapGroup {
    pub category: String,
    pub name: String,
    pub color: u32,
    pub shown: bool,
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapPin {
    pub id: u32,
    pub at: (f64, f64),
    pub name: String,
    pub group: Option<u32>,
    pub color: u32,
    pub icon: Option<u32>,
    pub teleport: bool,
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapLabel {
    pub text: String,
    pub at: (f64, f64),
    pub color: u32,
    pub size: f32,
    pub zoom: (f32, f32),
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapRegion {
    pub name: String,
    pub color: u32,
    pub thickness: f32,
    pub zoom: (f32, f32),
    pub outlines: Vec<Vec<(f64, f64)>>,
}

#[derive(Serialize, PartialEq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapProgress {
    pub found: Vec<u32>,
    pub done: u32,
    pub total: u32,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapCard {
    pub description: String,
    pub position: Option<[f64; 3]>,
}
