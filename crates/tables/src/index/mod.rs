//! The tables the user imported. `imports.json` commits each; a table's file and CE's records of it are kept under its
//! revision, the file's SHA-256, so a crash between writes never pairs one revision's file with another's. A file
//! checked to replace a table waits in `drafts`, apart from the live ones, until `commit`.

#[cfg(test)]
mod tests;

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Result, anyhow};
use disk::Stored;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use model::{Failure, FailureKind};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
    engine::ANSWERS,
    mapping::{Records, map},
    texts::{CHANGED, TAKEN, TRUST_CHANGED, app_text},
};

const FILE: &str = "imports.json";
const FILES: &str = "files";
const RECORDS: &str = "records";
const DRAFTS: &str = "drafts";
/// Ends the revision an offer names when the user trusts the table's Lua.
const TRUSTED: &str = "+lua";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    tables: Vec<Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    /// Older downloads kept only their stem; local files kept their full path.
    #[serde(default)]
    pub filename: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    pub revision: String,
    /// The cheats it sets, as last mapped.
    pub cheats: u32,
    /// The names of the records that run Lua, as last mapped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lua: Vec<String>,
    /// Its file has a start script, which runs only when trusted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub script: bool,
    /// The user's answer on running the table's Lua, for this revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trusted: Option<bool>,
    /// Where the file was imported from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<PathBuf>,
    /// When, in Unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported: Option<u64>,
}

impl Entry {
    /// The revision as offered: the file's, and `+lua` when the user trusts its Lua.
    pub fn offered(&self) -> String {
        match self.allows_lua() {
            true => format!("{}{TRUSTED}", self.revision),
            false => self.revision.clone(),
        }
    }

    /// It runs Lua of its own when trusted.
    pub fn has_lua(&self) -> bool {
        self.script || !self.lua.is_empty()
    }

    /// Whether its Lua records map as the rest.
    pub fn allows_lua(&self) -> bool {
        self.trusted == Some(true)
    }
}

/// The file revision an offered one names, and whether it is trusted.
pub fn offered_parts(offered: &str) -> (&str, bool) {
    offered.strip_suffix(TRUSTED).map_or((offered, false), |file| (file, true))
}

/// CE's records of one revision, as `rpc.lua` answered.
#[derive(Serialize, Deserialize)]
struct Kept {
    answers: u32,
    #[serde(flatten)]
    records: Records,
}

pub struct Index {
    root: PathBuf,
    state: Mutex<State>,
}

/// One lock: a watcher gets every list in order, the first as it was when it came.
struct State {
    saved: Stored<Saved>,
    watchers: Vec<UnboundedSender<Vec<Entry>>>,
    /// The revisions of the checked files waiting in `drafts`; a restart loses them.
    drafts: HashSet<String>,
}

impl Index {
    /// Reads `imports.json` and removes the files no entry names (blocking): before anyone reads or writes them.
    pub fn load(root: &Path) -> Self {
        // A draft never outlives the run that checked it.
        let _ = fs::remove_dir_all(root.join(DRAFTS));
        let mut saved = Stored::<Saved>::load(root.join(FILE));
        for entry in &mut saved.get_mut().tables {
            if entry.filename.is_empty() {
                entry.filename = filename(entry.file.as_deref(), &entry.name);
            }
        }
        let state = Mutex::new(State { saved, watchers: Vec::new(), drafts: HashSet::new() });
        let index = Self { root: root.to_owned(), state };
        index.sweep();
        index
    }

    /// Every list from now on, the current one first.
    pub fn watch(&self) -> UnboundedReceiver<Vec<Entry>> {
        let (tx, rx) = mpsc::unbounded();
        let mut state = self.state.lock();
        let _ = tx.unbounded_send(state.saved.tables.clone());
        state.watchers.push(tx);
        rx
    }

    pub fn get(&self, id: &str) -> Option<Entry> {
        self.state.lock().find(id).cloned()
    }

    pub fn with_revision(&self, revision: &str) -> Option<Entry> {
        self.state.lock().with_revision(revision).cloned()
    }

    /// Whether the files of `revision` are kept (blocking).
    pub fn has(&self, revision: &str) -> bool {
        self.file(revision).is_file()
    }

    /// The table's text (blocking).
    pub fn text(&self, revision: &str) -> Result<String> {
        Ok(fs::read_to_string(self.file(revision))?)
    }

    /// CE's records of `revision`, unless read under another `rpc.lua` (blocking).
    pub fn records(&self, revision: &str) -> Option<Records> {
        let kept: Kept = disk::read(&self.records_file(revision))?;
        (kept.answers == ANSWERS).then_some(kept.records)
    }

    /// Keeps CE's records of `revision` while an entry has it (blocking): under the lock, so a removal meanwhile leaves
    /// no file behind.
    pub fn keep_records(&self, revision: &str, records: Records) -> Result<()> {
        let state = self.state.lock();
        if state.with_revision(revision).is_some() {
            keep(&self.records_file(revision), records)?;
        }
        Ok(())
    }

    /// Keeps `text` and its records, then commits the entry (blocking). A table of that revision listed meanwhile is
    /// the one answered: one file imported twice at once is one table. Under the lock: a removal meanwhile would take
    /// the files written.
    pub fn add(&self, entry: Entry, text: &[u8], records: Records) -> Result<Entry> {
        let mut state = self.state.lock();
        if let Some(listed) = state.with_revision(&entry.revision) {
            return Ok(listed.clone());
        }
        disk::replace(&self.file(&entry.revision), text)?;
        keep(&self.records_file(&entry.revision), records)?;
        state.saved.try_edit(|saved| saved.tables.push(entry.clone()))?;
        state.tell();
        Ok(entry)
    }

    /// Explicitly adding a plugin's private copy makes it visible, with the same revision and choices.
    pub fn claim(&self, id: &str, name: String, filename: String, file: Option<PathBuf>) -> Result<(Entry, bool)> {
        let mut state = self.state.lock();
        let mut entry = state.find(id).cloned().ok_or_else(missing)?;
        if entry.asset.take().is_none() {
            return Ok((entry, true));
        }
        entry.name = name;
        entry.filename = filename;
        entry.file = file;
        entry.imported = Some(now());
        state.update(&entry)?;
        state.tell();
        Ok((entry, false))
    }

    /// Keeps a checked file and its records apart from the live ones (blocking).
    pub fn stage(&self, revision: &str, text: &[u8], records: Records) -> Result<()> {
        disk::replace(&self.draft_file(revision), text)?;
        keep(&self.draft_records(revision), records)?;
        self.state.lock().drafts.insert(revision.to_owned());
        Ok(())
    }

    /// Makes the staged file of `revision` the one of entry `id`, if that entry still has `base` (blocking). The files move
    /// and the entry changes under one lock, so a second commit over the same base finds the first one's.
    /// `file`: where the checked file came from.
    pub fn commit(&self, id: &str, base: &str, revision: &str, file: Option<PathBuf>) -> Result<Entry> {
        let mut state = self.state.lock();
        let entry = state.find(id).cloned().ok_or_else(missing)?;
        if entry.asset.is_some() {
            return Err(missing());
        }
        if entry.revision != base {
            let changed = Failure::new(FailureKind::Refused).saying(app_text(CHANGED));
            return Err(anyhow!("table {id} changed since the check").context(changed));
        }
        if revision == base {
            return Ok(entry);
        }
        if let Some(other) = state.with_revision(revision) {
            let taken = Failure::new(FailureKind::Refused).saying(app_text(TAKEN).arg("name", other.name.clone()));
            return Err(anyhow!("revision is table {}", other.id).context(taken));
        }
        let gone = || Failure::new(FailureKind::NotFound);
        if !state.drafts.contains(revision) {
            return Err(anyhow!("no checked file").context(gone()));
        }
        let kept: Kept = disk::read(&self.draft_records(revision)).ok_or_else(|| anyhow!("checked records not read").context(gone()))?;
        for dir in [FILES, RECORDS] {
            fs::create_dir_all(self.root.join(dir))?;
        }
        disk::rename(&self.draft_file(revision), &self.file(revision))?;
        disk::rename(&self.draft_records(revision), &self.records_file(revision))?;
        // A new file is asked again.
        let mapped = map(&kept.records, false);
        let updated = Entry {
            revision: revision.to_owned(),
            cheats: mapped.count(),
            lua: mapped.lua,
            script: mapped.script,
            trusted: None,
            filename: filename(file.as_deref(), &entry.name),
            file,
            imported: Some(now()),
            ..entry
        };
        state.update(&updated)?;
        state.drafts.remove(revision);
        if state.with_revision(base).is_none() {
            self.drop_files(base);
        }
        state.tell();
        Ok(updated)
    }

    pub fn rename(&self, id: &str, name: &str) -> Result<()> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 255 || name.chars().any(char::is_control) {
            return Err(anyhow!("invalid table name").context(Failure::new(FailureKind::Refused)));
        }
        let mut state = self.state.lock();
        let mut entry = state.find(id).cloned().ok_or_else(missing)?;
        if entry.asset.is_some() {
            return Err(missing());
        }
        entry.name = name.into();
        state.update(&entry)?;
        state.tell();
        Ok(())
    }

    pub fn remove(&self, id: &str, offered: Option<&str>) -> Result<()> {
        Ok(self.remove_many([(id, offered)]).pop().unwrap()?)
    }

    /// One commit and one snapshot, even for thousands of rows. A table already gone is no error.
    pub fn remove_many<'a>(&self, offers: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Vec<Result<(), Failure>> {
        let mut state = self.state.lock();
        let entries: HashMap<_, _> = state.saved.tables.iter().map(|e| (e.id.as_str(), e)).collect();
        let mut remove = HashSet::new();
        let mut results: Vec<_> = offers
            .into_iter()
            .map(|(id, offered)| {
                let Some(entry) = entries.get(id) else { return Ok(()) };
                if entry.asset.is_some() {
                    return Err(missing().into());
                }
                if offered.map(|revision| offered_parts(revision).0) != Some(entry.revision.as_str()) {
                    return Err(Failure::new(FailureKind::Refused).saying(app_text(TRUST_CHANGED)));
                }
                remove.insert(id);
                Ok(())
            })
            .collect();
        if remove.is_empty() {
            return results;
        }
        let mut files = HashSet::new();
        if let Err(error) = state.saved.try_edit(|saved| {
            saved.tables.retain(|entry| {
                if !remove.contains(entry.id.as_str()) {
                    return true;
                }
                files.insert(entry.revision.clone());
                false
            })
        }) {
            let failure = crate::failed("table delete", error);
            for result in results.iter_mut().filter(|r| r.is_ok()) {
                *result = Err(failure.clone());
            }
            return results;
        }
        for entry in &state.saved.tables {
            files.remove(&entry.revision);
        }
        for revision in files {
            self.drop_files(&revision);
        }
        state.tell();
        results
    }

    /// The count and the Lua of `revision`'s records mapped anew, with or without trust; held only while that is still
    /// the entry's, and a failed save holds until the app closes.
    pub fn set_mapped(&self, id: &str, revision: &str, trusted: bool, cheats: u32, lua: &[String], script: bool) {
        let mut state = self.state.lock();
        let current = |entry: &Entry| entry.id == id && entry.revision == revision && entry.allows_lua() == trusted;
        let stale = |entry: &Entry| entry.cheats != cheats || entry.lua != lua || entry.script != script;
        if state.saved.tables.iter().any(|entry| current(entry) && stale(entry)) {
            state.saved.edit(|saved| {
                for entry in saved.tables.iter_mut().filter(|entry| current(entry)) {
                    (entry.cheats, entry.lua, entry.script) = (cheats, lua.to_vec(), script);
                }
            });
            state.tell();
        }
    }

    /// Records the user's answer on the Lua of the table's file, offered as `offered` (blocking): refused when the entry
    /// is no longer that one.
    pub fn trust(&self, id: &str, offered: &str, trusted: bool) -> Result<Entry> {
        let mut state = self.state.lock();
        let entry = state.find(id).cloned().ok_or_else(missing)?;
        if entry.offered() != offered {
            let changed = Failure::new(FailureKind::Refused).saying(app_text(TRUST_CHANGED));
            return Err(anyhow!("table {id} changed since it was offered").context(changed));
        }
        // The count follows the new mapping, also for a table no sheet shows now.
        let cheats = self.records(&entry.revision).map_or(entry.cheats, |records| map(&records, trusted).count());
        let updated = Entry { trusted: Some(trusted), cheats, ..entry };
        state.update(&updated)?;
        state.tell();
        Ok(updated)
    }

    /// Removes what no entry names, a write cut short too; never when `imports.json` is gone, damaged or not this
    /// version's: it names none, and the files are all that is left of the user's tables.
    fn sweep(&self) {
        let state = self.state.lock();
        let damaged = self.root.join(FILE).with_extension("damaged.json").exists();
        if !state.saved.saves() || state.saved.tables.is_empty() || damaged {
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

    /// Under the index lock, once no entry references this revision.
    fn drop_files(&self, revision: &str) {
        let _ = fs::remove_file(self.file(revision));
        let _ = fs::remove_file(self.records_file(revision));
    }

    fn draft_file(&self, revision: &str) -> PathBuf {
        self.root.join(DRAFTS).join(format!("{revision}.CT"))
    }

    fn draft_records(&self, revision: &str) -> PathBuf {
        self.root.join(DRAFTS).join(format!("{revision}.json"))
    }

    fn file(&self, revision: &str) -> PathBuf {
        self.root.join(FILES).join(format!("{revision}.CT"))
    }

    fn records_file(&self, revision: &str) -> PathBuf {
        self.root.join(RECORDS).join(format!("{revision}.json"))
    }
}

pub fn filename(path: Option<&Path>, stem: &str) -> String {
    path.and_then(Path::file_name).map_or_else(|| format!("{stem}.CT"), |leaf| leaf.to_string_lossy().into_owned())
}

/// Unix seconds.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

pub fn missing() -> anyhow::Error {
    anyhow!("no such table").context(Failure::new(FailureKind::NotFound))
}

fn keep(path: &Path, records: Records) -> Result<()> {
    disk::write_json(path, &Kept { answers: ANSWERS, records })
}

impl State {
    fn find(&self, id: &str) -> Option<&Entry> {
        self.saved.tables.iter().find(|entry| entry.id == id)
    }

    fn with_revision(&self, revision: &str) -> Option<&Entry> {
        self.saved.tables.iter().find(|entry| entry.revision == revision)
    }

    /// Puts `updated` in place of the entry of its id.
    fn update(&mut self, updated: &Entry) -> Result<()> {
        self.saved
            .try_edit(|saved| saved.tables.iter_mut().filter(|entry| entry.id == updated.id).for_each(|entry| *entry = updated.clone()))
    }

    fn tell(&mut self) {
        let Self { saved, watchers, .. } = self;
        watchers.retain(|tx| tx.unbounded_send(saved.tables.clone()).is_ok());
    }
}
