//! Our own overlay inside a game, an experiment beside a source's: the DLL of `../impulse-overlay` goes into the game,
//! and its SDK shows the app's layers there and hands back the game's input.

mod canvas;
#[cfg(test)]
mod tests;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use agent::Image;
use anyhow::{Context, Result, anyhow, ensure};
use model::{Canvas, Failure, FailureKind, Process};
use parking_lot::Mutex;
use sha2::{Digest, Sha256};

/// For 32-bit games, and for the rest.
const DLLS: [&str; 2] = ["impulse_overlay32.dll", "impulse_overlay.dll"];

pub struct Overlay {
    dlls: [PathBuf; 2],
    copies: PathBuf,
    /// The same for as long as we run: the host was built with them.
    images: [Mutex<Option<Arc<Image>>>; 2],
}

impl Overlay {
    /// `None` unless the DLL lies in `beside`, the executable's folder: no release brings it yet. Its copies go to `copies`.
    pub fn find(beside: &Path, copies: PathBuf) -> Option<Self> {
        let dlls = DLLS.map(|dll| beside.join(dll));
        dlls[1].is_file().then(|| Self { dlls, copies, images: Default::default() })
    }

    /// Blocking. Loads the DLL into `process` unless it is there, and links to it. `Refused`: another host has the game;
    /// `Architecture`: a 32-bit game and no DLL for it, nothing went in.
    pub fn enter(&self, process: &Process) -> Result<Canvas, Failure> {
        self.try_enter(process).map_err(Failure::from)
    }

    fn try_enter(&self, process: &Process) -> Result<Canvas> {
        let x64 = agent::x64(process)?;
        if !x64 && !self.dlls[0].is_file() {
            let error = anyhow!("process {} is 32-bit", process.pid);
            return Err(error.context(Failure::new(FailureKind::Architecture { needs_x64: true })));
        }
        let image = self.image(x64)?;
        let name = image.path().file_name().and_then(|name| name.to_str()).context("the DLL has no name")?.to_owned();
        let game = process.clone();
        // Once more into the same game only counts the load.
        let canvas = canvas::inside(process.pid, &name, move || agent::map(&game, &image))?;
        log::debug!("overlay: ours is in process {}", process.pid);
        Ok(canvas)
    }

    fn image(&self, x64: bool) -> Result<Arc<Image>> {
        let mut image = self.images[usize::from(x64)].lock();
        let image = match &mut *image {
            Some(image) => image,
            none => none.insert(Arc::new(self.copy(x64)?)),
        };
        Ok(image.clone())
    }

    /// A copy under its contents' hash: a running game holds the file, and the next build must not wait for it.
    fn copy(&self, x64: bool) -> Result<Image> {
        let dll = &self.dlls[usize::from(x64)];
        let contents = fs::read(dll).with_context(|| format!("read {}", dll.display()))?;
        let hash = format!("{:x}", Sha256::digest(&contents));
        let copy = self.copies.join(format!("impulse_overlay-{}.dll", &hash[..16]));
        let image = Image::exact(&copy, &contents).or_else(|_| {
            disk::replace(&copy, &contents)?;
            Image::exact(&copy, &contents)
        })?;
        ensure!(image.x64() == x64, "{} is for the other kind of games", dll.display());
        Ok(image)
    }
}
