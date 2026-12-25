//! Our copy of Wand's trainer files, for a PC without Wand: read from WeMod's public Squirrel feed, only the files that
//! run trainers, laid out as an install (`<data dir>/wand-files/app-<version>`).

mod feed;
mod package;
#[cfg(test)]
mod tests;

use std::{
    fs,
    path::{Path, PathBuf},
    process,
    sync::atomic::{AtomicU32, Ordering},
};

use anyhow::{Context, Result, ensure};
use model::{Failure, FailureKind};

use crate::{
    install::{self, Install, PUBLISHERS},
    texts::{FILES_UNSIGNED, text},
};
pub use feed::{Release, latest};
use package::{extract, pinned};

const DIR: &str = "wand-files";
const STAGING: &str = ".staging-";

fn root(data_dir: &Path) -> PathBuf {
    data_dir.join(DIR)
}

/// Our copy's newest install (blocking).
pub fn newest(data_dir: &Path) -> Option<Install> {
    install::newest_in(&root(data_dir))
}

pub fn is_ours(data_dir: &Path, install: &Install) -> bool {
    match (fs::canonicalize(install.root()), fs::canonicalize(root(data_dir))) {
        (Ok(install), Ok(ours)) => install.starts_with(ours),
        _ => install.root().starts_with(root(data_dir)),
    }
}

/// Whether `latest` is newer than `install`, which is ours: a real install updates itself.
pub fn newer(data_dir: &Path, install: &Install, latest: &Release) -> bool {
    is_ours(data_dir, install) && latest.version.as_slice() > install.version()
}

/// Removes every version but the newest and any staging folder left by an ended start (blocking); what cannot be
/// removed (a file in use) stays for a later start.
pub fn prune(data_dir: &Path) {
    // Listed before the newest is picked: a copy published meanwhile is in neither, and stays.
    let listed: Vec<_> = fs::read_dir(root(data_dir)).into_iter().flatten().flatten().collect();
    let keep = newest(data_dir).map(|newest| newest.root().to_owned());
    let own = format!("{STAGING}{}-", process::id());
    for entry in listed {
        let name = entry.file_name().to_string_lossy().into_owned();
        let stale = match name.starts_with(STAGING) {
            true => !name.starts_with(&own),
            false => name.starts_with("app-") && keep.as_deref() != Some(entry.path().as_path()),
        };
        if stale && let Err(e) = fs::remove_dir_all(entry.path()) {
            log::debug!("Wand files: {name} stays: {e}");
        }
    }
}

/// Downloads `release`'s trainer files into our copy and returns it (blocking). `progress(done, total)` counts the
/// package's bytes fetched; `false` (nobody listens) stops and keeps nothing, and so does `installing` answering
/// `false`, asked once the files are checked and before they are put in place.
pub fn get(
    data_dir: &Path,
    release: &Release,
    progress: impl FnMut(u64, u64) -> bool,
    installing: impl FnOnce() -> bool,
) -> Result<Install> {
    let root = root(data_dir);
    let target = root.join(format!("app-{}", release.label));
    if let Some(kept) = install::resolve(&target).filter(|kept| kept.root() == target) {
        return Ok(kept);
    }
    let staging = Staging::new(&root)?;
    let read = pinned(|from, len| fetch::range(&release.url, from, len));
    let files = extract(read, release.size, staging.path(), progress)?;
    verify(&files)?;
    ensure!(install::resolve(staging.path()).is_some(), "the package lacks Wand's trainer files");
    ensure!(installing(), "nobody is waiting for the files");
    // A folder of the version that is not complete: an ended copy, in no use.
    if target.exists() {
        fs::remove_dir_all(&target).with_context(|| format!("remove {}", target.display()))?;
    }
    staging.publish(&target)?;
    log::info!("Wand files {}: {} files", release.label, files.len());
    install::resolve(&target).context("the files are not where they were put")
}

/// Every file must be signed by WeMod: the package's SHA-1 covers all of it, comes from the same host, and proves
/// nothing more.
fn verify(files: &[PathBuf]) -> Result<()> {
    for file in files {
        agent::signed(file, PUBLISHERS).context(Failure::new(FailureKind::Refused).saying(text(FILES_UNSIGNED)))?;
    }
    Ok(())
}

/// A folder beside the install that is removed unless published.
struct Staging(Option<PathBuf>);

impl Staging {
    fn new(root: &Path) -> Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = root.join(format!("{STAGING}{}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&path).with_context(|| format!("create {}", path.display()))?;
        Ok(Self(Some(path)))
    }

    fn path(&self) -> &Path {
        self.0.as_deref().unwrap_or(Path::new(""))
    }

    fn publish(mut self, to: &Path) -> Result<()> {
        disk::rename(self.path(), to).with_context(|| format!("move the files to {}", to.display()))?;
        self.0 = None;
        Ok(())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_dir_all(path);
        }
    }
}
