//! Which Wand install the trainer binaries come from: the user's choice in `wand.json`, else the newest real install,
//! else the newest of our own copies of its files (`files`). A choice of the newest is a choice to follow it.

use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use model::{Failure, FailureKind, Folder, Ref, Text, Version};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
    install::{
        self, Install,
        files::{self, Release},
    },
    texts::{FOLDER, FOLDER_EMPTY, FOLDER_HINT, FOLDER_OURS, FOLDER_REAL, text},
};

pub const ID: &str = "wand";
const FILE: &str = "wand.json";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// `None` follows the newest installed version; the folder of our copies, the newest of them.
    wand_dir: Option<PathBuf>,
}

pub struct Setting {
    data_dir: PathBuf,
    file: PathBuf,
    // Held while saving, so writes happen in the order they are applied.
    chosen: Mutex<Choice>,
    calls: AtomicU64,
}

impl Setting {
    /// A missing or damaged file means the default: settings never stop the app.
    pub fn load(data_dir: &Path) -> Self {
        let file = data_dir.join(FILE);
        let saved: Saved = disk::read(&file).unwrap_or_default();
        let choice = Choice { dir: saved.wand_dir, written: true };
        Self { data_dir: data_dir.to_owned(), file, chosen: Mutex::new(choice), calls: AtomicU64::new(0) }
    }

    /// The install runs read from (blocking). A saved choice Squirrel removed falls back to the newest real install,
    /// and a PC with none to our copy.
    pub fn install(&self) -> Option<Install> {
        self.pick(|| install::installs().into_iter().next()).1
    }

    /// The folder in use and the install found by it.
    fn pick(&self, newest: impl FnOnce() -> Option<Install>) -> (Option<PathBuf>, Option<Install>) {
        let ours = || files::kept(&self.data_dir).into_iter().next();
        if let Some(dir) = self.chosen.lock().dir.clone() {
            match install::resolve(&dir) {
                Some(found) => return (Some(dir), Some(found)),
                // Ours was asked for: no other stands in for it.
                None if files::holds(&self.data_dir, &dir) => return (Some(files::root(&self.data_dir)), ours()),
                None => {}
            }
        }
        match newest() {
            Some(real) => (Some(real.root().to_owned()), Some(real)),
            None => ours().map_or((None, None), |ours| (Some(files::root(&self.data_dir)), Some(ours))),
        }
    }

    /// What Settings shows (blocking); a choice that no longer resolves is shown as what runs, not erased.
    pub fn folder(&self) -> Folder {
        let installs = install::installs();
        let (path, found) = self.pick(|| installs.first().cloned());
        self.describe(path, found, &installs)
    }

    /// What runs and what may in its place (blocking); `feed`: what can be downloaded.
    pub fn state(&self, feed: &[Release]) -> State {
        self.state_of(install::installs(), feed)
    }

    fn state_of(&self, installs: Vec<Install>, feed: &[Release]) -> State {
        let (path, install) = self.pick(|| installs.first().cloned());
        let real = !installs.is_empty();
        let ours = path.is_none_or(|path| files::holds(&self.data_dir, &path));
        let here = match &install {
            _ if ours => files::kept(&self.data_dir),
            Some(install) if installs.contains(install) => installs,
            // One picked elsewhere stands alone.
            _ => Vec::new(),
        };
        let used = install.as_ref().map(Install::label);
        let version = |label: String, here: bool| {
            let used = used.as_ref() == Some(&label);
            Version { label, here, used, removable: ours && here && !used }
        };
        let mut versions: Vec<_> = here.iter().map(|install| (install.version().to_vec(), version(install.label(), true))).collect();
        if ours {
            versions.extend(feed.iter().map(|release| (release.version().to_vec(), version(release.label.clone(), false))));
        }
        // Stable: of one version twice, the first is the one here, or the one written last.
        versions.sort_by_key(|(number, _)| Reverse(number.clone()));
        versions.dedup_by(|later, first| later.0 == first.0);
        State { install, ours, real, versions: versions.into_iter().map(|(_, version)| version).collect() }
    }

    /// The user chose our copies, or one of them.
    pub fn chose_ours(&self) -> bool {
        self.chosen.lock().dir.as_ref().is_some_and(|dir| files::holds(&self.data_dir, dir))
    }

    /// Numbers a call as it is made, before the blocking work runs.
    pub fn call(&self) -> u64 {
        self.calls.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Checks `path` and applies it (blocking), unless a newer call was made meanwhile; a failed write only costs the
    /// next start. What runs without a choice is saved as none, so a newer one is followed: the newest install or a
    /// folder in it, and our copies while there is no install. Our copies are a choice before the first is here.
    pub fn set(&self, call: u64, path: PathBuf) -> Folder {
        self.set_among(call, path, &install::installs())
    }

    fn set_among(&self, call: u64, path: PathBuf, installs: &[Install]) -> Folder {
        let found = install::resolve(&path);
        let root = files::root(&self.data_dir);
        if found.is_some() || disk::same_dir(&path, &root) {
            let follows = match (installs.first(), &found) {
                (Some(first), Some(found)) => disk::same_dir(found.root(), first.root()),
                (Some(_), None) => false,
                (None, _) => disk::same_dir(&path, &root),
            };
            let wanted = (!follows).then(|| path.clone());
            let mut chosen = self.chosen.lock();
            if call == self.calls.load(Ordering::SeqCst) && (chosen.dir != wanted || !chosen.written) {
                let written = disk::write_json(&self.file, &Saved { wand_dir: wanted.clone() });
                if let Err(e) = &written {
                    log::warn!("{FILE} not saved: {e:#}");
                }
                *chosen = Choice { dir: wanted, written: written.is_ok() };
            }
        }
        self.describe(Some(path), found, installs)
    }

    fn describe(&self, path: Option<PathBuf>, found: Option<Install>, installs: &[Install]) -> Folder {
        let root = files::root(&self.data_dir);
        let ours = path.as_ref().is_some_and(|path| files::holds(&self.data_dir, path));
        let real = installs.first().map(|first| first.root().to_owned());
        let selected = match &found {
            _ if ours => Some(root.clone()),
            Some(found) if installs.contains(found) => real.clone(),
            _ => None,
        };
        Folder {
            id: Ref::new(&crate::source(), ID),
            part: Ref::new(&crate::source(), super::FILES),
            label: text(FOLDER),
            hint: text(FOLDER_HINT),
            path,
            name: ours.then(|| text(FOLDER_OURS)),
            status: found
                .map(|found| Text::Plain(format!("WAND {}", found.label())))
                .ok_or_else(|| Failure::new(FailureKind::SetupNeeded).saying(text(FOLDER_EMPTY))),
            choices: real.map(|real| (text(FOLDER_REAL), real)).into_iter().chain([(text(FOLDER_OURS), root)]).collect(),
            selected,
        }
    }
}

/// What runs, and the versions the user may use.
pub struct State {
    pub install: Option<Install>,
    /// It is one of our copies, or is to be.
    pub ours: bool,
    /// Wand is installed, whatever runs.
    pub real: bool,
    /// Newest first.
    pub versions: Vec<Version>,
}

struct Choice {
    dir: Option<PathBuf>,
    /// Whether `wand.json` holds `dir`: a failed write is tried again by the next choice.
    written: bool,
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_damaged_file_means_the_default_and_an_older_call_never_saves() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(dir.join(FILE), b"{ not json").unwrap();
        let setting = Setting::load(dir);
        assert_eq!(setting.chosen.lock().dir, None);

        let chosen = install::test_install(&dir.join("Wand"), "app-1.0.0", true);
        let (older, newer) = (setting.call(), setting.call());
        setting.set(newer, dir.join("nothing here"));
        let folder = setting.set(older, chosen.clone());
        assert_eq!((folder.status.ok(), folder.path.as_ref()), (Some(Text::Plain("WAND 1.0.0".into())), Some(&chosen)));
        assert_eq!((folder.selected, folder.name), (None, None), "neither the installed Wand nor ours");
        assert!(setting.chosen.lock().dir.is_none() && Setting::load(dir).chosen.lock().dir.is_none());

        let latest = setting.call();
        setting.set(latest, chosen.clone());
        assert_eq!(Setting::load(dir).chosen.lock().dir, Some(chosen));
    }

    fn found(root: &Path, folder: &str) -> Install {
        install::resolve(&install::test_install(root, folder, true)).unwrap()
    }

    #[test]
    fn what_runs_by_default_is_no_choice_and_any_other_is_kept() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let setting = Setting::load(dir);
        assert_eq!(setting.pick(|| None), (None, None));

        let root = files::root(dir);
        let (old, new) = (found(&root, "app-12.1.0"), found(&root, "app-12.76.0"));
        let real = found(&dir.join("Wand"), "app-12.0.0");
        assert_eq!(setting.pick(|| None), (Some(root.clone()), Some(new.clone())), "without a real install, ours runs");
        assert_eq!(setting.pick(|| Some(real.clone())).1.as_ref(), Some(&real), "an older real install still wins");

        let set = |path: &Path, installs: &[Install]| {
            let folder = setting.set_among(setting.call(), path.to_owned(), installs);
            assert_eq!(Setting::load(dir).chosen.lock().dir, setting.chosen.lock().dir);
            (setting.chosen.lock().dir.clone(), folder)
        };
        assert_eq!(set(&root, &[]).0, None, "ours is what runs");
        assert_eq!(set(old.root(), &[]).0.as_deref(), Some(old.root()));
        let (chosen, folder) = set(&root, std::slice::from_ref(&real));
        assert_eq!((chosen.as_ref(), folder.selected.as_ref(), folder.name), (Some(&root), Some(&root), Some(text(FOLDER_OURS))));
        assert_eq!(setting.pick(|| Some(real.clone())).1, Some(new), "chosen, ours beats a real install");
        assert_eq!(set(real.root(), std::slice::from_ref(&real)).0, None);
        assert_eq!(set(&root.join("typo"), std::slice::from_ref(&real)).0, None, "a path to nothing changes nothing");
    }

    #[test]
    fn our_copies_chosen_and_gone_are_missing_not_replaced_by_the_install() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let setting = Setting::load(dir);
        let real = found(&dir.join("Wand"), "app-12.0.0");
        setting.set_among(setting.call(), files::root(dir), std::slice::from_ref(&real));
        assert_eq!(setting.pick(|| Some(real.clone())), (Some(files::root(dir)), None));
        let state = setting.state_of(vec![real], &[]);
        assert!(state.ours && state.real && state.install.is_none() && state.versions.is_empty());
    }

    #[test]
    fn versions_are_ours_and_the_feeds_or_the_installed_ones() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let setting = Setting::load(dir);
        let kept = found(&files::root(dir), "app-12.9.0");
        let feed = [Release::named("12.10.0"), Release::named("12.9.0")];
        let row = |label: &str, here, used, removable| Version { label: label.into(), here, used, removable };
        assert_eq!(setting.state_of(Vec::new(), &feed).versions, [row("12.10.0", false, false, false), row("12.9.0", true, true, false)]);

        found(&files::root(dir), "app-12.10.0");
        assert_eq!(setting.state_of(Vec::new(), &feed).versions, [row("12.10.0", true, true, false), row("12.9.0", true, false, true)]);
        setting.set_among(setting.call(), kept.root().to_owned(), &[]);
        let state = setting.state_of(Vec::new(), &[]);
        assert_eq!((state.install, state.versions[0].removable), (Some(kept), true), "an older one chosen, the newest may go");

        let installs = vec![found(&dir.join("Wand"), "app-13.0.0"), found(&dir.join("Wand"), "app-12.0.0")];
        setting.set_among(setting.call(), installs[1].root().to_owned(), &installs);
        let state = setting.state_of(installs, &feed);
        assert_eq!((state.ours, state.versions), (false, vec![row("13.0.0", true, false, false), row("12.0.0", true, true, false)]));
    }
}
