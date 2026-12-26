//! The cards in a window over the game, copied by GPUI's own device as it draws them.

#[cfg(test)]
mod tests;

use std::time::Duration;

use anyhow::{Result, anyhow};
use gpui_kit::MirrorFrame;
use overlay_window::{Game, HWND, ID3D11Device, Layer, Shared, Window, place};

pub(super) struct Over {
    pub game: HWND,
    window: Window,
    /// In the game's frame, in the atlas's order.
    places: Vec<[i32; 2]>,
    shown: Vec<Shared>,
}

impl Over {
    /// `device`: the atlas's.
    pub fn open(game: HWND, device: &ID3D11Device, hidden: bool) -> Result<Self> {
        let window = Game::at(game).and_then(|game| Window::on(game, device)).map_err(|error| anyhow!("{error}"))?;
        let over = Self { game, window, places: Vec::new(), shown: Vec::new() };
        over.hide_from_capture(hidden);
        Ok(over)
    }

    #[cfg(test)]
    pub fn handle(&self) -> HWND {
        self.window.handle()
    }

    pub fn hide_from_capture(&self, on: bool) {
        place::hide_from_capture(self.window.handle(), on);
    }

    /// Where the cards of the next frame lie.
    pub fn aim(&mut self, places: Vec<[i32; 2]>) {
        self.places = places;
    }

    /// The same cards elsewhere.
    pub fn place(&mut self, places: Vec<[i32; 2]>) -> Result<()> {
        self.aim(places);
        self.put(false)
    }

    pub fn show(&mut self, frames: &[MirrorFrame]) -> Result<()> {
        self.shown = frames.iter().map(|&MirrorFrame { handle, width, height, .. }| Shared { handle, width, height }).collect();
        self.put(true)
    }

    pub fn hide(&mut self) {
        self.shown.clear();
        if let Err(error) = self.put(false) {
            log::warn!("the panes over the game stay: {error}");
        }
    }

    /// `fresh`: with new pixels. Without a fence: they were drawn by the same device before.
    fn put(&mut self, fresh: bool) -> Result<()> {
        let layers = self.shown.iter().zip(&self.places).map(|(&texture, &at)| Layer { texture, at, ready: None });
        self.window.show_layers(&layers.collect::<Vec<_>>(), fresh).map_err(|error| anyhow!("{error}"))
    }

    /// Goes where the game's window went, and says when to look again.
    pub fn follow(&mut self) -> Option<Duration> {
        self.window.follow()
    }
}
