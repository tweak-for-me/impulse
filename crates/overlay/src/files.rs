//! The DLLs on this PC: those beside the executable, for who builds them, else the newest release of impulse-overlay
//! this build works with.

use std::{
    fs,
    path::{Path, PathBuf},
};

use agent::Image;
use anyhow::{Context, Error, Result, ensure};
use model::{Failure, FailureKind};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use updater::{File, Listed, Version};

/// For 32-bit games, and for the rest: as the releases name them.
const DLLS: [&str; 2] = ["impulse_overlay32.dll", "impulse_overlay.dll"];
/// What a DLL is called in a game goes on with its contents' hash.
pub(crate) const PREFIX: &str = "impulse_overlay-";
const MAX_DLL: u64 = 16 << 20;

pub(crate) struct Files {
    beside: Option<[PathBuf; 2]>,
    dir: PathBuf,
}

/// `release.json`: what was fetched last.
#[derive(Serialize, Deserialize)]
struct Here {
    release: Version,
    sha256: [String; 2],
    etag: Option<String>,
}

impl Files {
    pub fn new(beside: &Path, dir: PathBuf) -> Self {
        let dlls = DLLS.map(|dll| beside.join(dll));
        Self { beside: dlls[1].is_file().then_some(dlls), dir }
    }

    /// Those that enter the next game; `None`: none are here.
    pub fn release(&self) -> Option<String> {
        if self.beside.is_some() {
            return Some("local".into());
        }
        let here = self.here().filter(|here| here.sha256.iter().all(|sha256| self.path(sha256).is_file()))?;
        Some(here.release.to_string())
    }

    /// The DLL for such games, held against a change until it is dropped.
    pub fn image(&self, x64: bool) -> Result<Image> {
        let at = usize::from(x64);
        let Some(beside) = &self.beside else {
            let here = self.here().context("the overlay is not downloaded");
            return here.and_then(|here| self.kept(&here.sha256[at], x64)).context(Failure::new(FailureKind::SetupNeeded));
        };
        if !x64 && !beside[at].is_file() {
            return Err(Failure::new(FailureKind::Architecture { needs_x64: true }).into());
        }
        let contents = fs::read(&beside[at]).with_context(|| format!("read {}", beside[at].display()))?;
        self.keep(&contents, x64)
    }

    /// Takes the newest release from `feed` unless it is here; whether another came. An older one than here is taken
    /// too: a bad release is taken back by its removal.
    pub fn renew(&self, feed: &str) -> Result<bool> {
        if self.beside.is_some() {
            return Ok(false);
        }
        let here = self.here().filter(|here| [false, true].iter().all(|&x64| self.kept(&here.sha256[usize::from(x64)], x64).is_ok()));
        let Some((etag, releases)) = updater::ask(feed, here.as_ref().and_then(|here| here.etag.as_deref())).map_err(unreached)? else {
            return Ok(false);
        };
        let Some((release, dlls)) = newest(releases) else {
            ensure!(here.is_some(), "no release of the overlay for this build");
            return Ok(false);
        };
        let sha256 = dlls.each_ref().map(|dll| dll.sha256.clone());
        let came = here.is_none_or(|here| here.sha256 != sha256);
        for (x64, dll) in [false, true].into_iter().zip(&dlls) {
            if self.kept(&dll.sha256, x64).is_err() {
                self.keep(&dll.get(MAX_DLL).context(Failure::new(FailureKind::Server))?, x64)?;
            }
        }
        log::info!("the overlay's release is {release}");
        disk::write_json(&self.record(), &Here { release, sha256, etag })?;
        self.prune();
        Ok(came)
    }

    fn record(&self) -> PathBuf {
        self.dir.join("release.json")
    }

    /// `None` also for what an Impulse of another line left.
    fn here(&self) -> Option<Here> {
        disk::read::<Here>(&self.record()).filter(|here| speaks(&here.release))
    }

    fn path(&self, sha256: &str) -> PathBuf {
        self.dir.join(format!("{PREFIX}{}.dll", sha256.get(..16).unwrap_or_default()))
    }

    /// The file of that hash, unless it changed.
    fn kept(&self, sha256: &str, x64: bool) -> Result<Image> {
        let path = self.path(sha256);
        let contents = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
        ensure!(hash(&contents) == sha256, "{} changed", path.display());
        checked(&path, &contents, x64)
    }

    /// Under its contents' hash: a running game holds the file, and the next release must not wait for it.
    fn keep(&self, contents: &[u8], x64: bool) -> Result<Image> {
        let path = self.path(&hash(contents));
        checked(&path, contents, x64).or_else(|_| {
            // Nothing for the other kind of games is ever kept.
            ensure!(pe::header_of(contents).is_some_and(|header| (header.machine == pe::X64) == x64), "not a DLL for such games");
            disk::replace(&path, contents)?;
            checked(&path, contents, x64)
        })
    }

    /// The others go, but for those a game still holds.
    fn prune(&self) {
        let Some(here) = self.here() else { return };
        let kept = here.sha256.map(|sha256| self.path(&sha256));
        for file in fs::read_dir(&self.dir).into_iter().flatten().flatten().map(|entry| entry.path()) {
            let ours = file.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(PREFIX));
            if ours && !kept.contains(&file) {
                let _ = fs::remove_file(file);
            }
        }
    }
}

fn unreached(error: Error) -> Error {
    let kind = if error.is::<updater::Limited>() { FailureKind::Server } else { FailureKind::Offline };
    error.context(Failure::new(kind))
}

fn hash(contents: &[u8]) -> String {
    format!("{:x}", Sha256::digest(contents))
}

fn checked(path: &Path, contents: &[u8], x64: bool) -> Result<Image> {
    let image = Image::exact(path, contents)?;
    ensure!(image.x64() == x64, "{} is for the other kind of games", path.display());
    Ok(image)
}

/// The newest release this build works with, and its DLLs.
fn newest(releases: Vec<Listed>) -> Option<(Version, [File; 2])> {
    let whole = |release: Listed| {
        let [x86, x64] = DLLS.map(|dll| release.file(dll).cloned());
        Some((release.version, [x86?, x64?]))
    };
    let ours = releases.into_iter().filter(|release| !release.pre && speaks(&release.version)).filter_map(whole);
    ours.max_by(|a, b| a.0.cmp_precedence(&b.0))
}

/// Of the SDK's line, `major.minor`: they understand each other.
fn speaks(release: &Version) -> bool {
    Version::parse(overlay_sdk::VERSION).is_ok_and(|sdk| (sdk.major, sdk.minor) == (release.major, release.minor))
}
