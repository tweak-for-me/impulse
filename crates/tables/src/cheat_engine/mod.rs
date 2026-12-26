//! The user's Cheat Engine: the folder they chose, else the newest in Program Files. Never run in place, where our
//! `autorun` would run on their own starts too, but from our copy of it. Under Wine it is installed beside our copies, for every
//! prefix.

mod get;

use std::{
    cmp::Reverse,
    env, fs, io, mem,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::UNIX_EPOCH,
};

use anyhow::{Context, Result, anyhow, ensure};
use disk::Stored;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use model::{Elsewhere, Failure, FailureKind, Folder, Part, Ref, Text};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    engine::EXE,
    texts::{FOLDER, FOLDER_EMPTY, FOLDER_HINT, FOLDER_OLD, FOLDER_OURS, PART_ABOUT, PART_SITE, text},
};

/// The program as its maker names it.
pub const PROGRAM: &str = "Cheat Engine";
const FILE: &str = "ce.json";
const COPIES: &str = "ce";
const SHARED: &str = "cheat-engine";
const STAGED: &str = ".staged";
const SITE: &str = "https://www.cheatengine.org/downloads.php";
/// The oldest CE `rpc.lua` runs on: its TCP client came with 7.7.
const OLDEST: [u16; 4] = [7, 7, 0, 0];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// `None` follows the newest installed.
    folder: Option<PathBuf>,
}

pub struct CheatEngine {
    copies: PathBuf,
    /// Under Wine: where CE is installed, as Program Files are one prefix's.
    shared: Option<PathBuf>,
    /// CE's installers, while they wait to run.
    setup: PathBuf,
    // Held while saving, so writes happen in the order they are applied.
    chosen: Mutex<Stored<Saved>>,
    calls: AtomicU64,
    /// One copy made at a time, never while CE's installer runs; whether the other installs' copies are gone.
    copying: Mutex<bool>,
    /// Kept apart from `copying`, which a copy holds: a caller waiting on it can still follow the copy.
    progress: Mutex<Progress>,
}

/// Bytes done of the total in the copy being made, and who wants to hear of it.
#[derive(Default)]
struct Progress {
    last: Option<(u64, u64)>,
    watchers: Vec<UnboundedSender<(u64, u64)>>,
}

/// Ends the copy's progress when the copy does, however it ends: the receivers close.
struct Ending<'a>(&'a Mutex<Progress>);

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        *self.0.lock() = Progress::default();
    }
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
        short(self.version)
    }

    /// `SetupNeeded`: a failed import opens Components, which offers the update.
    fn usable(&self) -> Result<(), Failure> {
        if self.version >= OLDEST {
            return Ok(());
        }
        Err(Failure::new(FailureKind::SetupNeeded).saying(text(FOLDER_OLD).arg("version", self.label()).arg("oldest", short(OLDEST))))
    }
}

impl CheatEngine {
    pub fn load(root: &Path) -> Self {
        let chosen = Mutex::new(Stored::load(root.join(FILE)));
        let (copies, setup) = (root.join(COPIES), root.join(get::DIR));
        get::sweep(&setup);
        let shared = agent::wine().then(|| root.join(SHARED));
        Self { copies, shared, setup, chosen, calls: AtomicU64::new(0), copying: Mutex::new(false), progress: Mutex::default() }
    }

    /// The install in use (blocking): the saved choice, else the newest.
    fn install(&self) -> Option<Install> {
        self.pick(|| self.installs().into_iter().next())
    }

    fn pick(&self, newest: impl FnOnce() -> Option<Install>) -> Option<Install> {
        let chosen = self.chosen.lock().folder.clone();
        chosen.and_then(|dir| self.resolve(&dir)).or_else(newest)
    }

    /// The user's install in `dir`: never one of our copies, which go when they please.
    fn resolve(&self, dir: &Path) -> Option<Install> {
        resolve(dir).filter(|_| !self.is_ours(dir))
    }

    fn is_ours(&self, dir: &Path) -> bool {
        fs::canonicalize(dir).ok().zip(fs::canonicalize(&self.copies).ok()).is_some_and(|(dir, ours)| dir.starts_with(ours))
    }

    /// What Settings shows (blocking).
    pub fn folder(&self) -> Folder {
        let installs = self.installs();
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
        let installs = self.installs();
        let found = self.resolve(&path);
        if let Some(found) = &found {
            let newest = installs.first().is_some_and(|first| disk::same_dir(&first.dir, &found.dir));
            self.choose(call, (!newest).then_some(path.as_path()));
        }
        let mut folder = describe(Some(path.clone()), found, &installs);
        if folder.selected.is_none() && self.is_ours(&path) {
            folder.status = Err(Failure::new(FailureKind::SetupNeeded).saying(text(FOLDER_OURS)));
        }
        folder
    }

    pub fn part(&self) -> Part {
        let found = self.install();
        let newer = found.as_ref().filter(|found| found.version < get::VERSION).map(|_| Text::Plain(short(get::VERSION)));
        Part {
            id: part_id(),
            name: Text::Plain(PROGRAM.into()),
            about: text(PART_ABOUT),
            found: found.map(|install| Text::Plain(install.label())),
            newer,
            versions: Vec::new(),
            elsewhere: Some(Elsewhere { text: text(PART_SITE), url: SITE.into() }),
            get: true,
            // Tables only.
            optional: true,
        }
    }

    /// Downloads CE's installer and runs it (blocking), then follows the newest install, unless a folder was chosen
    /// since `call`. `progress` as `fetch::save`'s; `installing` answering `false` stops before the installer runs.
    pub fn get(&self, call: u64, progress: impl FnMut(u64, Option<u64>) -> bool, installing: impl FnOnce() -> bool) -> Result<()> {
        let installer = get::Installer::download(&self.setup, progress)?;
        ensure!(installing(), "nobody is waiting for Cheat Engine");
        // Held until the new install is chosen: no copy reads an install being written, and one waiting reads the new.
        let _copying = self.copying.lock();
        installer.run(self.shared.as_deref())?;
        drop(installer);
        let found = self.installs().into_iter().next().filter(|install| install.version >= get::VERSION);
        let found =
            found.ok_or_else(|| anyhow!("no Cheat Engine {} after its installer", short(get::VERSION)).context(get::unfinished()))?;
        self.choose(call, None);
        log::info!("Cheat Engine {} installed in {}", dotted(found.version), found.dir.display());
        Ok(())
    }

    /// Whether the install in use has no copy of ours yet (blocking): `copy` would take a while.
    pub fn needs_copy(&self) -> bool {
        self.install().is_some_and(|install| install.usable().is_ok() && !self.copies.join(&install.stamp).join(EXE).is_file())
    }

    /// Bytes done of the total, as a copy goes (the latest first, when one is under way); closed when it ends. Nothing
    /// comes when no copy follows.
    pub fn subscribe(&self) -> UnboundedReceiver<(u64, u64)> {
        let (tx, rx) = mpsc::unbounded();
        let mut progress = self.progress.lock();
        if let Some(last) = progress.last {
            let _ = tx.unbounded_send(last);
        }
        progress.watchers.push(tx);
        rx
    }

    fn report(&self, done: u64, total: u64) {
        let mut progress = self.progress.lock();
        progress.last = Some((done, total));
        progress.watchers.retain(|tx| tx.unbounded_send((done, total)).is_ok());
    }

    /// Our copy of the install in use, made first when that install is new to us (blocking). The first call removes
    /// the other copies: no CE of this session ran from them, and one of another keeps its files open.
    pub fn copy(&self) -> Result<PathBuf> {
        // Taken first: the install is read and stamped after any installer that was running.
        let mut swept = self.copying.lock();
        let _ending = Ending(&self.progress);
        let install = self.install().ok_or_else(|| anyhow!("no Cheat Engine").context(missing()))?;
        install.usable().map_err(|old| {
            anyhow!("Cheat Engine {} in {} is older than {}", dotted(install.version), install.dir.display(), short(OLDEST)).context(old)
        })?;
        if !mem::replace(&mut *swept, true) {
            self.sweep(&install.stamp);
        }
        let copy = self.copies.join(&install.stamp);
        if !copy.join(EXE).is_file() {
            self.make(&install, &copy)?;
        }
        Ok(copy)
    }

    fn sweep(&self, kept: &str) {
        for entry in fs::read_dir(&self.copies).into_iter().flatten().flatten().filter(|entry| entry.file_name() != kept) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }

    /// Without the install's scripts: they would ask what no one sees on CE's desktop, or reach the network.
    fn make(&self, install: &Install, copy: &Path) -> Result<()> {
        let staged = self.copies.join(format!("{}{STAGED}", install.stamp));
        let _ = fs::remove_dir_all(&staged);
        let tree = walk(&install.dir, Path::new(""), Some("autorun")).with_context(|| format!("read {}", install.dir.display()))?;
        let total = tree.iter().filter_map(|(_, bytes)| *bytes).sum();
        let mut done = 0;
        self.report(done, total);
        fs::create_dir_all(staged.join("autorun")).with_context(|| format!("create {}", staged.display()))?;
        for (path, bytes) in &tree {
            let (from, to) = (install.dir.join(path), staged.join(path));
            if bytes.is_none() {
                fs::create_dir_all(&to).with_context(|| format!("create {}", to.display()))?;
                continue;
            }
            done += fs::copy(&from, &to).with_context(|| format!("copy {}", from.display()))?;
            self.report(done, total);
        }
        disk::rename(&staged, copy).with_context(|| format!("move {} to {}", staged.display(), copy.display()))
    }

    /// The installs in Program Files and the shared one, newest first.
    fn installs(&self) -> Vec<Install> {
        let mut found: Vec<Install> = program_files().chain(self.shared.clone()).filter_map(|dir| resolve(&dir)).collect();
        found.sort_by_key(|install| Reverse(install.version));
        found
    }

    /// Saves `folder` (`None`: follow the newest), unless a newer call was made meanwhile.
    fn choose(&self, call: u64, folder: Option<&Path>) {
        let mut chosen = self.chosen.lock();
        if call == self.calls.load(Ordering::SeqCst) {
            chosen.edit(|saved| saved.folder = folder.map(Path::to_path_buf));
        }
    }
}

/// Why CE cannot run: the user gets it, or picks its folder.
fn missing() -> Failure {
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
    let stamp = format!("{}-{:x}-{modified:x}-{place}", dotted(version), file.len());
    Some(Install { dir: dir.to_owned(), version, stamp })
}

fn short([major, minor, patch, _]: [u16; 4]) -> String {
    if patch == 0 { format!("{major}.{minor}") } else { format!("{major}.{minor}.{patch}") }
}

fn dotted(version: [u16; 4]) -> String {
    version.map(|part| part.to_string()).join(".")
}

/// CE's folders in Program Files.
fn program_files() -> impl Iterator<Item = PathBuf> {
    let roots = ["ProgramFiles", "ProgramFiles(x86)"].into_iter().filter_map(env::var_os).map(PathBuf::from);
    let folders = roots.flat_map(|root| fs::read_dir(root).into_iter().flatten().flatten());
    let named = folders.filter(|entry| entry.file_name().to_string_lossy().to_lowercase().starts_with("cheat engine"));
    named.map(|entry| entry.path())
}

fn part_id() -> Ref {
    Ref::new(&crate::source(), "cheat-engine")
}

fn describe(path: Option<PathBuf>, found: Option<Install>, installs: &[Install]) -> Folder {
    Folder {
        id: part_id(),
        part: part_id(),
        label: text(FOLDER),
        hint: text(FOLDER_HINT),
        path,
        name: None,
        status: found
            .as_ref()
            .ok_or_else(missing)
            .and_then(|found| found.usable().map(|()| Text::Plain(format!("CHEAT ENGINE {}", found.label())))),
        choices: installs.iter().map(|install| (Text::Plain(install.label()), install.dir.clone())).collect(),
        selected: found.map(|found| found.dir),
    }
}

/// What a copy of `root` takes from its folder `under`, parents first: a folder (`None`) or a file and its bytes.
/// `leave`: a folder of `root`'s own not taken.
fn walk(root: &Path, under: &Path, leave: Option<&str>) -> io::Result<Vec<(PathBuf, Option<u64>)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root.join(under))? {
        let entry = entry?;
        let path = under.join(entry.file_name());
        if !entry.file_type()?.is_dir() {
            found.push((path, Some(entry.metadata()?.len())));
        } else if !leave.is_some_and(|leave| entry.file_name().eq_ignore_ascii_case(leave)) {
            let inside = walk(root, &path, None)?;
            found.push((path, None));
            found.extend(inside);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(version: [u16; 4]) -> Install {
        Install { dir: PathBuf::from("ce"), version, stamp: String::new() }
    }

    #[test]
    fn an_install_before_7_7_is_refused_with_its_version() {
        let old = describe(None, Some(install([7, 6, 0, 8629])), &[]).status.unwrap_err();
        let said = text(FOLDER_OLD).arg("version", "7.6").arg("oldest", "7.7");
        assert_eq!((old.kind, old.message), (FailureKind::SetupNeeded, Some(said)));
        assert!(describe(None, Some(install([7, 7, 3, 1])), &[]).status.is_ok());
    }

    /// Downloads CE's installer (35 MB) and installs CE for the whole PC: run it as administrator, else UAC asks.
    #[test]
    #[ignore = "installs Cheat Engine"]
    fn the_pinned_installer_installs_its_release() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let ce = CheatEngine::load(root);
        let mut reads = 0;
        let progress = |_, _| {
            reads += 1;
            true
        };
        ce.get(ce.call(), progress, || true).unwrap();
        assert!(reads > 0);
        let part = ce.part();
        assert!(part.found.is_some() && part.newer.is_none(), "{:?} -> {:?}", part.found, part.newer);
        assert_eq!(fs::read_dir(root.join(get::DIR)).unwrap().count(), 0, "the installer is not kept");
    }
}
