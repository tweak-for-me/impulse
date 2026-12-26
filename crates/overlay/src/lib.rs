//! The overlay inside a game: the DLL of `../impulse-overlay` goes into the game, and its SDK shows the app's layers
//! there and hands back the game's input. The DLL comes from that repository's own releases (`files`).

mod canvas;
mod files;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use model::{Canvas, Failure, OverlayDll, Process};

use self::files::{Files, PREFIX};

const FEED: &str = "https://api.github.com/repos/tweak-for-me/impulse-overlay/releases?per_page=100";

pub struct Overlay {
    files: Files,
}

impl Overlay {
    /// A DLL in `beside`, the executable's folder, wins over the releases, which go to `dir`.
    pub fn new(beside: &Path, dir: PathBuf) -> Self {
        Self { files: Files::new(beside, dir) }
    }

    fn try_enter(&self, process: &Process) -> Result<Canvas> {
        // One that is there already is used, whatever its release: a second would hook the game twice.
        if let Some(name) = agent::module(process, |name| name.starts_with(PREFIX))? {
            log::debug!("overlay: process {} has {name}", process.pid);
            return canvas::inside(process.pid, &name, || Ok(()));
        }
        let image = self.files.image(agent::x64(process)?)?;
        let name = image.path().file_name().and_then(|name| name.to_str()).context("the DLL has no name")?.to_owned();
        let game = process.clone();
        let canvas = canvas::inside(process.pid, &name, move || agent::map(&game, &image))?;
        log::info!("overlay: {name} of release {} is in process {}", self.files.release().unwrap_or_default(), process.pid);
        Ok(canvas)
    }
}

impl OverlayDll for Overlay {
    fn enter(&self, game: &Process) -> Result<Canvas, Failure> {
        self.try_enter(game).map_err(Failure::from)
    }

    fn release(&self) -> Option<String> {
        self.files.release()
    }

    fn renew(&self) -> Result<bool, Failure> {
        self.files.renew(FEED).map_err(Failure::from)
    }
}
