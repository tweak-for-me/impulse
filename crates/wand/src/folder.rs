//! Which Wand install the trainer binaries come from: the user's choice in `wand.json`, else the newest real install,
//! else our own copy of its files (`files`), which is never a choice.

use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

use model::{Failure, FailureKind, Folder, Ref, Text};
use serde::{Deserialize, Serialize};

use crate::{
    files,
    install::{self, Install},
    texts::{FOLDER, FOLDER_EMPTY, FOLDER_HINT, text},
};

pub const ID: &str = "wand";
const FILE: &str = "wand.json";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// `None` follows the newest installed version.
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
    /// and a PC with none to our copy: a real Wand always wins.
    pub fn install(&self) -> Option<Install> {
        self.pick(|| install::installs().into_iter().next()).map(|(_, install)| install)
    }

    /// The saved choice with its folder, else the newest real install, else our newest copy.
    fn pick(&self, newest: impl FnOnce() -> Option<Install>) -> Option<(PathBuf, Install)> {
        let chosen = self.chosen().dir.clone();
        let own = |install: Install| (install.root().to_owned(), install);
        chosen
            .and_then(|dir| install::resolve(&dir).map(|found| (dir, found)))
            .or_else(|| newest().map(own))
            .or_else(|| files::newest(&self.data_dir).map(own))
    }

    /// What Settings shows (blocking); a choice that no longer resolves is shown as the newest, not erased. Our copy is
    /// shown when it is what runs, and is never among the choices.
    pub fn folder(&self) -> Folder {
        let installs = install::installs();
        let (path, found) = self.pick(|| installs.first().cloned()).unzip();
        describe(path, found, installs)
    }

    /// Numbers a call as it is made, before the blocking work runs.
    pub fn call(&self) -> u64 {
        self.calls.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Checks `path` and applies it (blocking), unless a newer call was made meanwhile; a failed write
    /// only costs the next start. The newest install is the default: choosing it, or a folder in it,
    /// clears the choice to keep following updates. Our copy is no choice either: a pick of it saves nothing.
    pub fn set(&self, call: u64, path: PathBuf) -> Folder {
        let installs = install::installs();
        let found = install::resolve(&path);
        if let Some(found) = &found {
            let is_newest = installs.first().is_some_and(|first| disk::same_dir(found.root(), first.root()));
            let wanted = (!is_newest && !files::is_ours(&self.data_dir, found)).then(|| path.clone());
            let mut chosen = self.chosen();
            if call == self.calls.load(Ordering::SeqCst) && (chosen.dir != wanted || !chosen.written) {
                let written = disk::write_json(&self.file, &Saved { wand_dir: wanted.clone() });
                if let Err(e) = &written {
                    log::warn!("{FILE} not saved: {e:#}");
                }
                *chosen = Choice { dir: wanted, written: written.is_ok() };
            }
        }
        describe(Some(path), found, installs)
    }

    fn chosen(&self) -> MutexGuard<'_, Choice> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Choice {
    dir: Option<PathBuf>,
    /// Whether `wand.json` holds `dir`: a failed write is tried again by the next choice.
    written: bool,
}

fn describe(path: Option<PathBuf>, found: Option<Install>, installs: Vec<Install>) -> Folder {
    Folder {
        id: Ref::new(&crate::source(), ID),
        label: text(FOLDER),
        hint: text(FOLDER_HINT),
        path,
        status: found
            .as_ref()
            .map(|found| Text::Plain(format!("WAND {}", found.label())))
            .ok_or_else(|| Failure::new(FailureKind::SetupNeeded).saying(text(FOLDER_EMPTY))),
        choices: installs.iter().map(|install| (install.label(), install.root().to_owned())).collect(),
        selected: found.map(|found| found.root().to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use super::*;

    #[test]
    fn a_damaged_file_means_the_default_and_an_older_call_never_saves() {
        let dir = env::temp_dir().join(format!("impulse-wand-folder-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(FILE), b"{ not json").unwrap();
        let setting = Setting::load(&dir);
        assert_eq!(setting.chosen().dir, None);

        let chosen = install::test_install(&dir.join("Wand"), "app-1.0.0", true);
        let (older, newer) = (setting.call(), setting.call());
        setting.set(newer, dir.join("nothing here"));
        let folder = setting.set(older, chosen.clone());
        assert_eq!((folder.status.ok(), folder.selected.as_ref()), (Some(Text::Plain("WAND 1.0.0".into())), Some(&chosen)));
        assert!(setting.chosen().dir.is_none() && Setting::load(&dir).chosen().dir.is_none());

        let latest = setting.call();
        setting.set(latest, chosen.clone());
        assert_eq!(Setting::load(&dir).chosen().dir, Some(chosen));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_real_install_beats_our_copy_which_is_never_a_choice() {
        let dir = env::temp_dir().join(format!("impulse-wand-folder-ours-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let setting = Setting::load(&dir);
        assert!(setting.pick(|| None).is_none());

        let ours = install::resolve(&install::test_install(&dir.join("wand-files"), "app-12.76.0", true)).unwrap();
        let real = install::resolve(&install::test_install(&dir.join("Wand"), "app-12.1.0", true)).unwrap();
        let (path, found) = setting.pick(|| None).unwrap();
        assert_eq!((found.root(), path.as_path()), (ours.root(), ours.root()), "without a real install, ours runs");
        let (_, found) = setting.pick(|| Some(real.clone())).unwrap();
        assert_eq!(found, real, "an older real install still wins");

        let call = setting.call();
        let folder = setting.set(call, ours.root().to_owned());
        assert_eq!(folder.selected.as_deref(), Some(ours.root()));
        assert!(setting.chosen().dir.is_none() && Setting::load(&dir).chosen().dir.is_none(), "never saved");
        assert!(describe(Some(ours.root().to_owned()), Some(ours.clone()), Vec::new()).choices.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }
}
