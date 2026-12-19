#[cfg(target_arch = "wasm32")]
extern crate gpui_kit as gpui;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod drawer;
#[cfg(target_arch = "wasm32")]
#[path = "../../../crates/shell/src/map/card/parts/header.rs"]
mod header;
