//! The overlay inside a game: the DLL of `../impulse-overlay` goes into the game, and its SDK shows the app's layers
//! there and hands back the game's input. The DLL comes from that repository's own releases (`files`).

mod canvas;
mod files;
mod models;
mod preview;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use model::{Canvas, Failure, OverlayDll, Process, World, looks::BodyCode};

use self::files::{Files, PREFIX};

/// Trusted inputs to the isolated mark compiler and its cache key.
pub const BODY_HOST: &str =
    concat!(include_str!("models/body.wgsl"), "\n", include_str!("models/solid.wgsl"), "\n", include_str!("models/custom.wgsl"));

const FEED: &str = "https://api.github.com/repos/tweak-for-me/impulse-overlay/releases?per_page=100";

pub struct Overlay {
    files: Files,
}

impl Overlay {
    /// A DLL in `beside`, the executable's folder, wins over the releases, which go to `dir`.
    pub fn new(beside: &Path, dir: PathBuf) -> Self {
        Self { files: Files::new(beside, dir) }
    }

    fn try_enter(&self, process: &Process, shader: Option<BodyCode>) -> Result<Canvas> {
        let shader = shader.map_or(models::SHADER, |s| s.bytes.to_vec().into());
        // One that is there already is used, whatever its release: a second would hook the game twice.
        if let Some(name) = agent::module(process, |name| name.starts_with(PREFIX))? {
            log::debug!("overlay: process {} has {name}", process.pid);
            return canvas::inside(process.pid, &name, shader, || Ok(()));
        }
        let image = self.files.image(agent::x64(process)?)?;
        let name = image.path().file_name().and_then(|name| name.to_str()).context("the DLL has no name")?.to_owned();
        let game = process.clone();
        let canvas = canvas::inside(process.pid, &name, shader, move || agent::map(&game, &image))?;
        log::info!("overlay: {name} of release {} is in process {}", self.files.release().unwrap_or_default(), process.pid);
        Ok(canvas)
    }
}

impl OverlayDll for Overlay {
    fn enter(&self, game: &Process, shader: Option<BodyCode>) -> Result<Canvas, Failure> {
        self.try_enter(game, shader).map_err(Failure::from)
    }

    fn samples(&self, shader: &BodyCode, values: model::styles::Uniforms, poses: &[model::Stand]) -> Option<model::styles::Samples> {
        preview::draw(&shader.bytes.to_vec().into(), Some(values), poses).inspect_err(|e| log::warn!("pin preview: {e}")).ok()
    }

    fn over(&self, game: &Process, known: &[String], now: bool) -> Result<World, Failure> {
        canvas::over(game.pid, known, now).map_err(Failure::from)
    }

    fn release(&self) -> Option<String> {
        self.files.release()
    }

    fn renew(&self) -> Result<bool, Failure> {
        self.files.renew(FEED).map_err(Failure::from)
    }
}
