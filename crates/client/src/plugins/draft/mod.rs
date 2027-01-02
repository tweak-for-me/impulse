//! A plugin run from its author's folder and loaded again on every save, for this session.

mod state;
#[cfg(test)]
mod tests;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

use anyhow::Context;
use model::{Approval, Failure, FailureKind, Installed, PluginOrigin, SourceId, extensions::Lifetime, market::Part};

pub use self::state::{Ended, FailedSave, Line, Reloaded, Slow, Watched};
use super::{Event, Plugins, Problem};

/// The right to load a folder's saves, which only an explicit install gives. Reloads advance the generation, never the
/// approval.
pub struct Draft {
    folder: PathBuf,
    original: Approval,
    digest: String,
    expected: Arc<Lifetime>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reload {
    Unchanged,
    Installed,
    /// The save did not load; the one before it runs on.
    Failed,
    /// It asks for other access: nothing watches the folder any more.
    Review,
    Stopped,
}

impl Draft {
    pub fn live(&self) -> bool {
        self.expected.live()
    }
}

impl Plugins {
    /// The watched folder as it is now, or as its watch ended.
    pub fn watched(&self) -> Option<Watched> {
        self.watch.draft.lock().clone()
    }

    /// Ends the watch: the plugin runs on as it is.
    pub fn stop_watching(&self) {
        self.note(|draft| draft.end(Ended::ByUser));
    }

    /// The folder can be watched no more.
    pub fn lose_watched(&self) {
        self.note(|draft| draft.end(Ended::Replaced));
    }

    /// The plugin whose folder is watched, until that ends.
    pub fn watching(&self) -> Option<SourceId> {
        self.watch.draft.lock().as_ref().filter(|draft| draft.ended.is_none()).map(|draft| draft.id.clone())
    }

    /// Forgets a watch that ended.
    pub fn close_watched(&self) {
        self.watch.draft.lock().take_if(|draft| draft.ended.is_some());
        self.tell(Event::Draft);
    }

    pub fn clear_watched_log(&self) {
        self.note(|draft| draft.log.clear());
    }

    /// Ends the watch when what runs is not what it loaded. Called under `order`, once something else was changed.
    pub(super) fn recheck_watch(&self) {
        let watched = self.watch.draft.lock().as_ref().map(|draft| (draft.id.clone(), draft.generation()));
        if let Some((id, generation)) = watched
            && self.running(&id).is_none_or(|life| life.generation != generation)
        {
            self.note(|draft| draft.end(Ended::Replaced));
        }
    }

    fn note(&self, change: impl FnOnce(&mut Watched)) {
        self.note_while(&AtomicBool::new(false), change);
    }

    /// A watch is `stopped` before another takes its place: what it still reads is not the other's.
    fn note_while(&self, stopped: &AtomicBool, change: impl FnOnce(&mut Watched)) {
        if let Some(draft) = self.watch.draft.lock().as_mut().filter(|_| !stopped.load(Ordering::Acquire)) {
            change(draft);
        }
        self.tell(Event::Draft);
    }

    /// Installs the folder as the user approved it and begins its watch (blocking).
    pub fn install_draft(&self, folder: PathBuf, original: Approval) -> Result<Draft, Failure> {
        if self.safe_mode() || !folder.is_dir() {
            return Err(Failure::new(FailureKind::Refused));
        }
        let started = Instant::now();
        let order = self.order.lock();
        self.install_ordered(&folder, &original, &origin(&folder), None)?;
        let expected = self.running(&original.id).ok_or_else(|| Failure::new(FailureKind::Refused))?;
        let mut watched = Watched::new(folder.clone(), &original, &expected);
        watched.loaded(&original, &expected, started);
        *self.watch.draft.lock() = Some(watched);
        drop(order);
        self.touch();
        self.tell(Event::Draft);
        Ok(Draft { folder, digest: original.digest.clone(), original, expected })
    }

    fn running(&self, id: &SourceId) -> Option<Arc<Lifetime>> {
        self.active.read().iter().find(|a| a.id == *id && a.life.live()).map(|a| a.life.clone())
    }

    /// Loads the folder's latest save (blocking). Inspection may overlap a manual change: only the generation this watch
    /// installed is replaced.
    pub fn reload_draft(&self, draft: &mut Draft, stopped: &AtomicBool) -> Reload {
        let started = Instant::now();
        let done = self.reload(draft, stopped, started);
        match &done {
            Ok(Reload::Stopped) => self.note_while(stopped, |watched| watched.end(Ended::Replaced)),
            Err(problem) => self.note_while(stopped, |watched| watched.not_loaded(problem.clone())),
            Ok(Reload::Installed) => self.touch(),
            // The save in place may follow one that did not load.
            Ok(Reload::Unchanged) => self.note_while(stopped, |watched| watched.failed = None),
            Ok(_) => {}
        }
        done.unwrap_or(Reload::Failed)
    }

    fn reload(&self, draft: &mut Draft, stopped: &AtomicBool, started: Instant) -> Result<Reload, Problem> {
        if self.safe_mode() || stopped.load(Ordering::Acquire) || !draft.expected.live() || !draft.folder.is_dir() {
            return Ok(Reload::Stopped);
        }
        let next = self.inspect(&draft.folder)?;
        let _order = self.order.lock();
        let id = &draft.original.id;
        if self.running(id).is_none_or(|life| life.generation != draft.expected.generation) || stopped.load(Ordering::Acquire) {
            return Ok(Reload::Stopped);
        }
        if let Some(asks) = asks(&draft.original, &next) {
            self.note(|watched| watched.end(asks));
            return Ok(Reload::Review);
        }
        if next.digest == draft.digest {
            return Ok(Reload::Unchanged);
        }
        // After admission, a fault in the previous generation cannot veto an already committed replacement.
        self.install_ordered(&draft.folder, &next, &origin(&draft.folder), None)?;
        let Some(life) = self.running(id) else { return Ok(Reload::Stopped) };
        self.note(|watched| watched.loaded(&next, &life, started));
        draft.expected = life;
        draft.digest = next.digest;
        Ok(Reload::Installed)
    }

    /// Copies an installed plugin whose files the user changed to the new folder `to`, to be watched as their draft
    /// (blocking).
    pub fn copy_to_draft(&self, plugin: &Installed, to: &Path) -> Result<(), Failure> {
        if fs::read_dir(to).is_ok_and(|mut entries| entries.next().is_some()) {
            return Err(Failure { detail: "the folder is not empty".into(), ..Failure::new(FailureKind::Refused) });
        }
        Ok(copy(&plugin.folder, to)?)
    }
}

fn copy(from: &Path, to: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(to).with_context(|| format!("create {}", to.display()))?;
    for entry in fs::read_dir(from).with_context(|| format!("read {}", from.display()))? {
        let entry = entry?;
        let (kind, target) = (entry.file_type()?, to.join(entry.file_name()));
        if kind.is_dir() {
            copy(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target).with_context(|| format!("copy {}", entry.path().display()))?;
        }
    }
    Ok(())
}

fn origin(folder: &Path) -> PluginOrigin {
    PluginOrigin::File { name: super::file_name(folder) }
}

/// What `next` asks for that differs from what the user approved, more or less.
fn asks(original: &Approval, next: &Approval) -> Option<Ended> {
    let access = next.access.since(&original.access);
    let parts = Part::since(&next.parts, &original.parts);
    let same = original.id == next.id
        && [&access.new, &access.gone].iter().all(|grants| grants.is_empty())
        && [&parts.new, &parts.gone].iter().all(|parts| parts.is_empty());
    (!same).then_some(Ended::Asks { access, parts })
}
