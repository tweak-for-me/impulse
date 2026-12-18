//! The map's geometry both renderers share: the camera, the grouping and picking of pins, and a scene a browser
//! drives through the WASM exports. No window, no GPUI, no I/O.
#![deny(unsafe_code)]

pub mod camera;
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code, reason = "the only way to name a WASM export is the `no_mangle` attribute, which Rust 2024 marks unsafe")]
mod exports;
pub mod pins;
mod scene;
#[cfg(test)]
mod tests;

pub use scene::{MARKER_STRIDE, MAX_LEVEL, MAX_PINS, MAX_TILES, Scene, TILE_STRIDE};
