//! The tables the user imported. `imports.json` commits each; a table's file and CE's records of it are kept under its
//! revision, the file's SHA-256, so a crash between writes never pairs one revision's file with another's.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use anyhow::Result;
use disk::Stored;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use serde::{Deserialize, Serialize};

use crate::engine::{ANSWERS, Record};

const FILE: &str = "imports.json";
const FILES: &str = "files";
const RECORDS: &str = "records";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    tables: Vec<Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub revision: String,
    /// The cheats it sets, as last mapped.
    pub cheats: u32,
}

/// CE's records of one revision, as `rpc.lua` answered.
#[derive(Serialize, Deserialize)]
struct Kept {
    answers: u32,
    records: Vec<Record>,
}

pub struct Index {
    root: PathBuf,
    state: Mutex<State>,
}

/// One lock: a watcher gets every list in order, the first as it was when it came.
struct State {
    saved: Stored<Saved>,
    watchers: Vec<UnboundedSender<Vec<Entry>>>,
}

impl Index {
    /// Reads `imports.json` and removes the files no entry names (blocking): before anyone reads or writes them.
    pub fn load(root: &Path) -> Self {
        let state = Mutex::new(State { saved: Stored::load(root.join(FILE)), watchers: Vec::new() });
        let index = Self { root: root.to_owned(), state };
        index.sweep();
        index
    }

    pub fn is_empty(&self) -> bool {
        self.state().saved.tables.is_empty()
    }

    /// Every list from now on, the current one first.
    pub fn watch(&self) -> UnboundedReceiver<Vec<Entry>> {
        let (tx, rx) = mpsc::unbounded();
        let mut state = self.state();
        let _ = tx.unbounded_send(state.saved.tables.clone());
        state.watchers.push(tx);
        rx
    }

    pub fn get(&self, id: &str) -> Option<Entry> {
        self.state().saved.tables.iter().find(|entry| entry.id == id).cloned()
    }

    pub fn with_revision(&self, revision: &str) -> Option<Entry> {
        self.state().saved.tables.iter().find(|entry| entry.revision == revision).cloned()
    }

    /// The table's text (blocking).
    pub fn text(&self, revision: &str) -> Result<String> {
        Ok(fs::read_to_string(self.file(revision))?)
    }

    /// CE's records of `revision`, unless read under another `rpc.lua` (blocking).
    pub fn records(&self, revision: &str) -> Option<Vec<Record>> {
        let kept: Kept = disk::read(&self.records_file(revision))?;
        (kept.answers == ANSWERS).then_some(kept.records)
    }

    pub fn keep_records(&self, revision: &str, records: Vec<Record>) -> Result<()> {
        disk::write_json(&self.records_file(revision), &Kept { answers: ANSWERS, records })
    }

    /// Keeps `text` and its records, then commits the entry (blocking). A table of that revision listed meanwhile is
    /// the one answered: one file imported twice at once is one table.
    pub fn add(&self, entry: Entry, text: &[u8], records: Vec<Record>) -> Result<Entry> {
        disk::replace(&self.file(&entry.revision), text)?;
        self.keep_records(&entry.revision, records)?;
        let mut state = self.state();
        if let Some(listed) = state.saved.tables.iter().find(|listed| listed.revision == entry.revision) {
            return Ok(listed.clone());
        }
        state.change(|tables| tables.push(entry.clone()))?;
        Ok(entry)
    }

    /// Its files stay until the next start: a sheet may be reading them.
    pub fn remove(&self, id: &str) -> Result<()> {
        self.state().change(|tables| tables.retain(|entry| entry.id != id))
    }

    /// A count mapped anew; a failed save holds until the app closes.
    pub fn set_cheats(&self, id: &str, cheats: u32) {
        let mut state = self.state();
        if state.saved.tables.iter().any(|entry| entry.id == id && entry.cheats != cheats) {
            state.saved.edit(|saved| saved.tables.iter_mut().filter(|entry| entry.id == id).for_each(|entry| entry.cheats = cheats));
            state.tell();
        }
    }

    /// Removes what no entry names, a write cut short too; never when `imports.json` could not be read, which names
    /// none.
    fn sweep(&self) {
        let state = self.state();
        if !state.saved.saves() {
            return;
        }
        let used: HashSet<&str> = state.saved.tables.iter().map(|entry| entry.revision.as_str()).collect();
        for dir in [FILES, RECORDS] {
            for file in fs::read_dir(self.root.join(dir)).into_iter().flatten().flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                if !used.contains(name.split_once('.').map_or(name.as_str(), |(revision, _)| revision)) {
                    let _ = fs::remove_file(file.path());
                }
            }
        }
    }

    fn file(&self, revision: &str) -> PathBuf {
        self.root.join(FILES).join(format!("{revision}.CT"))
    }

    fn records_file(&self, revision: &str) -> PathBuf {
        self.root.join(RECORDS).join(format!("{revision}.json"))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    /// Saves the changed list, then tells the watchers; `Err` keeps the list as it was.
    fn change(&mut self, change: impl FnOnce(&mut Vec<Entry>)) -> Result<()> {
        self.saved.try_edit(|saved| change(&mut saved.tables))?;
        self.tell();
        Ok(())
    }

    fn tell(&mut self) {
        let Self { saved, watchers } = self;
        watchers.retain(|tx| tx.unbounded_send(saved.tables.clone()).is_ok());
    }
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use futures::{StreamExt, executor::block_on_stream};

    use super::*;

    #[test]
    fn the_index_commits_tables_tells_its_watchers_and_sweeps_what_none_names_at_load() {
        let root = env::temp_dir().join(format!("impulse-tables-index-{}", process::id()));
        let _ = fs::remove_dir_all(&root);
        let index = Index::load(&root);
        let ids = |tables: Vec<Entry>| tables.into_iter().map(|entry| entry.id).collect::<Vec<_>>();
        let mut told = block_on_stream(index.watch().map(ids));
        let entry = |id: &str, revision: &str| Entry { id: id.into(), name: String::new(), revision: revision.into(), cheats: 1 };
        index.add(entry("a", "r1"), b"one", Vec::new()).unwrap();
        index.add(entry("b", "r2"), b"two", Vec::new()).unwrap();
        assert_eq!(index.add(entry("c", "r2"), b"two", Vec::new()).unwrap().id, "b", "one revision is one table");
        index.remove("a").unwrap();
        let lists: Vec<Vec<String>> = told.by_ref().take(4).collect();
        assert_eq!(lists, [vec![], vec!["a".to_owned()], vec!["a".into(), "b".into()], vec!["b".into()]]);
        assert!(index.records("r1").is_some() && index.text("r1").is_ok(), "kept until the next start");

        fs::write(root.join(FILES).join(format!("{}x", disk::TEMP)), b"").unwrap();
        let again = Index::load(&root);
        let left: Vec<String> =
            fs::read_dir(root.join(FILES)).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap()).collect();
        assert_eq!(left, ["r2.CT"]);
        assert_eq!(
            (again.text("r2").unwrap().as_str(), ids(block_on_stream(again.watch()).next().unwrap())),
            ("two", vec!["b".to_owned()])
        );

        disk::write_json(&index.records_file("r2"), &Kept { answers: ANSWERS + 1, records: Vec::new() }).unwrap();
        assert!(index.records("r2").is_none(), "read again under another rpc.lua");

        fs::write(root.join(FILE), r#"{"version":999}"#).unwrap();
        drop(Index::load(&root));
        assert!(root.join(FILES).join("r2.CT").is_file(), "an index this build cannot read names nothing gone");
        fs::remove_dir_all(root).unwrap();
    }
}
