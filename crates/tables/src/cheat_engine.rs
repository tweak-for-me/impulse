//! The user's Cheat Engine: the folder they chose, else the newest in Program Files. Never run in place, where our
//! `autorun` would run on their own starts too, but from our copy of it.

use std::{
    env, fs, io, mem,
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::UNIX_EPOCH,
};

use anyhow::{Context, Result, anyhow};
use disk::Stored;
use model::{Elsewhere, Failure, FailureKind, Folder, Part, Ref, Text};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    engine::EXE,
    texts::{FOLDER, FOLDER_EMPTY, FOLDER_HINT, PART_ABOUT, PART_SITE, text},
};

const FILE: &str = "ce.json";
const COPIES: &str = "ce";
const STAGED: &str = ".staged";
const SITE: &str = "https://www.cheatengine.org/downloads.php";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// `None` follows the newest installed.
    folder: Option<PathBuf>,
}

pub struct CheatEngine {
    copies: PathBuf,
    // Held while saving, so writes happen in the order they are applied.
    chosen: Mutex<Stored<Saved>>,
    calls: AtomicU64,
    /// One copy made at a time; whether the other installs' copies are gone.
    copying: Mutex<bool>,
}

#[derive(Clone)]
struct Install {
    dir: PathBuf,
    version: [u16; 4],
    /// Names our copy: a new version or a changed program makes a new one.
    stamp: String,
}

impl Install {
    fn label(&self) -> String {
        let [major, minor, patch, _] = self.version;
        if patch == 0 { format!("{major}.{minor}") } else { format!("{major}.{minor}.{patch}") }
    }
}

impl CheatEngine {
    pub fn load(root: &Path) -> Self {
        let chosen = Mutex::new(Stored::load(root.join(FILE)));
        Self { copies: root.join(COPIES), chosen, calls: AtomicU64::new(0), copying: Mutex::new(false) }
    }

    /// The install in use (blocking): the saved choice, else the newest.
    fn install(&self) -> Option<Install> {
        self.pick(|| installs().into_iter().next())
    }

    fn pick(&self, newest: impl FnOnce() -> Option<Install>) -> Option<Install> {
        let chosen = self.chosen().folder.clone();
        chosen.and_then(|dir| self.resolve(&dir)).or_else(newest)
    }

    /// The user's install in `dir`: never one of our copies, which go when they please.
    fn resolve(&self, dir: &Path) -> Option<Install> {
        let ours = fs::canonicalize(dir).ok().zip(fs::canonicalize(&self.copies).ok()).is_some_and(|(dir, ours)| dir.starts_with(ours));
        resolve(dir).filter(|_| !ours)
    }

    /// What Settings shows (blocking).
    pub fn folder(&self) -> Folder {
        let installs = installs();
        let found = self.pick(|| installs.first().cloned());
        describe(found.as_ref().map(|found| found.dir.clone()), found, &installs)
    }

    /// Numbers a call as it is made, before the blocking work runs.
    pub fn call(&self) -> u64 {
        self.calls.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Checks `path` and saves it (blocking), unless a newer call was made meanwhile. Choosing the newest install
    /// clears the choice, to keep following it.
    pub fn set(&self, call: u64, path: PathBuf) -> Folder {
        let installs = installs();
        let found = self.resolve(&path);
        if let Some(found) = &found {
            let newest = installs.first().is_some_and(|first| disk::same_dir(&first.dir, &found.dir));
            let mut chosen = self.chosen();
            if call == self.calls.load(Ordering::SeqCst) {
                chosen.edit(|saved| saved.folder = (!newest).then(|| path.clone()));
            }
        }
        describe(Some(path), found, &installs)
    }

    pub fn part(&self) -> Part {
        Part {
            id: Ref::new(&crate::source(), "cheat-engine"),
            name: Text::Plain("Cheat Engine".into()),
            about: text(PART_ABOUT),
            found: self.install().map(|install| Text::Plain(install.label())),
            newer: None,
            elsewhere: Some(Elsewhere { text: text(PART_SITE), url: SITE.into() }),
            get: false,
            // Tables only.
            optional: true,
        }
    }

    /// Our copy of the install in use, made first when that install is new to us (blocking). The first call removes
    /// the other copies: no CE of this session ran from them, and one of another keeps its files open.
    pub fn copy(&self) -> Result<PathBuf> {
        let install = self.install().ok_or_else(|| anyhow!("no Cheat Engine").context(missing()))?;
        let copy = self.copies.join(&install.stamp);
        let mut swept = self.copying.lock().unwrap_or_else(PoisonError::into_inner);
        if !mem::replace(&mut *swept, true) {
            for entry in fs::read_dir(&self.copies).into_iter().flatten().flatten() {
                if entry.file_name() != install.stamp.as_str() {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
        if !copy.join(EXE).is_file() {
            let staged = self.copies.join(format!("{}{STAGED}", install.stamp));
            let _ = fs::remove_dir_all(&staged);
            // Without its scripts: they would ask what no one sees on CE's desktop, or reach the network.
            copy_dir(&install.dir, &staged, Some("autorun")).with_context(|| format!("copy {}", install.dir.display()))?;
            fs::create_dir_all(staged.join("autorun"))?;
            disk::rename(&staged, &copy)?;
        }
        Ok(copy)
    }

    fn chosen(&self) -> MutexGuard<'_, Stored<Saved>> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Why CE cannot run: the user gets it, or picks its folder.
pub fn missing() -> Failure {
    Failure::new(FailureKind::SetupNeeded).saying(text(FOLDER_EMPTY))
}

/// The install in `dir`, if it holds CE.
fn resolve(dir: &Path) -> Option<Install> {
    let exe = dir.join(EXE);
    let file = fs::metadata(&exe).ok()?;
    let version = pe::version(&exe)?;
    let modified = file.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    // Its folder too: two with one program may differ in the rest.
    let folder = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_owned()).to_string_lossy().to_lowercase();
    let place: String = Sha256::digest(folder.as_bytes())[..4].iter().map(|byte| format!("{byte:02x}")).collect();
    let stamp = format!("{}-{:x}-{modified:x}-{place}", version.map(|part| part.to_string()).join("."), file.len());
    Some(Install { dir: dir.to_owned(), version, stamp })
}

/// The installs in Program Files, newest first.
fn installs() -> Vec<Install> {
    let roots = ["ProgramFiles", "ProgramFiles(x86)"].into_iter().filter_map(env::var_os).map(PathBuf::from);
    let folders = roots.flat_map(|root| fs::read_dir(root).into_iter().flatten().flatten());
    let named = folders.filter(|entry| entry.file_name().to_string_lossy().to_lowercase().starts_with("cheat engine"));
    let mut found: Vec<Install> = named.filter_map(|entry| resolve(&entry.path())).collect();
    found.sort_by_key(|install| std::cmp::Reverse(install.version));
    found
}

fn describe(path: Option<PathBuf>, found: Option<Install>, installs: &[Install]) -> Folder {
    Folder {
        id: Ref::new(&crate::source(), "cheat-engine"),
        label: text(FOLDER),
        hint: text(FOLDER_HINT),
        path,
        status: found.as_ref().map(|found| Text::Plain(format!("CHEAT ENGINE {}", found.label()))).ok_or_else(missing),
        choices: installs.iter().map(|install| (install.label(), install.dir.clone())).collect(),
        selected: found.map(|found| found.dir),
    }
}

/// `leave`: a folder of `from`'s own not copied.
fn copy_dir(from: &Path, to: &Path, leave: Option<&str>) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            if leave.is_some_and(|leave| entry.file_name().eq_ignore_ascii_case(leave)) {
                continue;
            }
            copy_dir(&entry.path(), &target, None)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
