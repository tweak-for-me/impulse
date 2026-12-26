//! What the sources need on this PC beyond the app (`model::Setup`): the parts, the downloads under way and the
//! checks for newer ones, shared by the first run, Sources and the missing-components notice.

mod rows;

use std::{mem, sync::Arc};

use client::Registry;
use futures::StreamExt as _;
use gpui_kit::{Context, Entity, EventEmitter, Task};
use model::{Failure, FailureKind, Part, Ref, SourceId, Step};

use crate::sources::{Sources, SourcesChanged};

pub use rows::{row, rows};

/// A progress shows in whole megabytes.
const MB: u64 = 1_000_000;

/// A part was installed, or another version of it put to use.
pub enum SetupEvent {
    Got(Ref),
}

/// A source's check for newer parts.
pub enum Check {
    /// Dropped: its answer is not waited for.
    Running {
        _task: Task<()>,
    },
    Failed(Failure),
    Done,
}

/// A download under way.
#[derive(Clone, Copy)]
pub struct Getting {
    done: u64,
    total: Option<u64>,
    /// Past the point where it can be cancelled.
    pub installing: bool,
}

impl Getting {
    pub fn done_mb(self) -> u64 {
        self.done / MB
    }

    pub fn total_mb(self) -> Option<u64> {
        self.total.map(|total| total / MB)
    }

    /// Of the whole, once it is known.
    pub fn fraction(self) -> Option<f32> {
        self.total.filter(|&total| total > 0).map(|total| self.done as f32 / total as f32)
    }

    /// What a view of it shows: it is drawn again only when this changes.
    fn shown(self) -> (u64, Option<u64>, bool) {
        (self.done_mb(), self.total_mb(), self.installing)
    }
}

struct Get {
    part: Ref,
    now: Getting,
    /// A version that is here is put to use: nothing to show.
    quiet: bool,
    // Dropped: the download stops, if it has not begun to install.
    _task: Task<()>,
}

pub struct Setup {
    registry: Arc<Registry>,
    /// `None` until first read.
    parts: Option<Vec<Part>>,
    gets: Vec<Get>,
    /// Each part's last failed get, and the version it was for.
    failures: Vec<(Ref, Option<String>, Failure)>,
    /// Those made since the start.
    checks: Vec<(SourceId, Check)>,
    /// A read is under way: the rows shown may be the sources' before.
    reading: bool,
    _read: Task<()>,
}

impl EventEmitter<SetupEvent> for Setup {}

impl Setup {
    pub fn new(registry: Arc<Registry>, sources: &Entity<Sources>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(sources, |setup, _, changed: &SourcesChanged, cx| {
            // Its verdict was the source's before.
            let (again, kept): (Vec<_>, _) =
                mem::take(&mut setup.checks).into_iter().partition(|(source, _)| changed.changed.contains(source));
            setup.checks = kept;
            for (source, _) in again {
                setup.check(&source, cx);
            }
            setup.read(cx);
        })
        .detach();
        let mut setup = Self {
            registry,
            parts: None,
            gets: Vec::new(),
            failures: Vec::new(),
            checks: Vec::new(),
            reading: false,
            _read: Task::ready(()),
        };
        setup.read(cx);
        setup
    }

    /// The parts are not read yet, or are read again.
    pub fn probing(&self) -> bool {
        self.parts.is_none() || self.reading
    }

    pub fn parts(&self) -> &[Part] {
        self.parts.as_deref().unwrap_or_default()
    }

    /// Some part that is not optional is not on this PC.
    pub fn missing(&self) -> bool {
        self.parts().iter().any(|part| part.found.is_none() && !part.optional)
    }

    /// What is under way for `part`, to show.
    pub fn getting(&self, part: &Ref) -> Option<Getting> {
        self.gets.iter().find(|get| get.part == *part && !get.quiet).map(|get| get.now)
    }

    pub fn failure(&self, part: &Ref) -> Option<&Failure> {
        self.failures.iter().find(|(id, ..)| id == part).map(|(.., failure)| failure)
    }

    pub fn checked(&self, source: &SourceId) -> Option<&Check> {
        self.checks.iter().find(|(id, _)| id == source).map(|(_, check)| check)
    }

    /// Downloads and installs the newest `part`; one already under way goes on.
    pub fn get(&mut self, part: &Ref, cx: &mut Context<Self>) {
        self.put(part, None, cx);
    }

    /// Does what failed again.
    pub fn retry(&mut self, part: &Ref, cx: &mut Context<Self>) {
        let version = self.failures.iter().find(|(id, ..)| id == part).and_then(|(_, version, _)| version.clone());
        self.put(part, version, cx);
    }

    /// Puts `version` of `part` to use, the newest for `None`; it is downloaded first when it is not here.
    pub fn put(&mut self, part: &Ref, version: Option<String>, cx: &mut Context<Self>) {
        if self.gets.iter().any(|get| get.part == *part) {
            return;
        }
        self.failures.retain(|(id, ..)| id != part);
        let known = self.parts().iter().find(|known| known.id == *part);
        let quiet = known.is_some_and(|known| known.versions.iter().any(|known| known.here && Some(&known.label) == version.as_ref()));
        let (mut steps, id) = (self.registry.get(part, version.as_deref()), part.clone());
        let task = cx.spawn(async move |setup, cx| {
            while let Some(step) = steps.next().await {
                let done = matches!(step, Step::Done(_));
                if setup.update(cx, |setup, cx| setup.step(&id, &version, step, cx)).is_err() || done {
                    return;
                }
            }
            setup.update(cx, |setup, cx| setup.finish(&id, version, Err(Failure::new(FailureKind::Internal)), cx)).ok();
        });
        let now = Getting { done: 0, total: None, installing: false };
        self.gets.push(Get { part: part.clone(), now, quiet, _task: task });
        cx.notify();
    }

    /// Deletes `version` of `part`.
    pub fn remove(&self, part: &Ref, version: &str, cx: &mut Context<Self>) -> Task<Result<(), Failure>> {
        let removed = self.registry.remove_version(part, version);
        cx.spawn(async move |setup, cx| {
            let answer = removed.await;
            setup.update(cx, |setup, cx| setup.read(cx)).ok();
            answer
        })
    }

    /// Stops the download of `part`, unless it is installing: that finishes on its own.
    pub fn cancel(&mut self, part: &Ref, cx: &mut Context<Self>) {
        let before = self.gets.len();
        self.gets.retain(|get| get.part != *part || get.now.installing);
        if self.gets.len() != before {
            cx.notify();
        }
    }

    /// Both the notice and Sources can be visible on return from an external installer.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if !self.probing() {
            self.read(cx);
        }
    }

    /// Asks the network what `source` has newer, once a start unless it failed.
    pub fn check(&mut self, source: &SourceId, cx: &mut Context<Self>) {
        if matches!(self.checked(source), Some(Check::Running { .. } | Check::Done)) {
            return;
        }
        let (asked, id) = (self.registry.check(source), source.clone());
        let task = cx.spawn(async move |setup, cx| {
            let answer = asked.await;
            setup
                .update(cx, |setup, cx| {
                    setup.checks.retain(|(known, _)| *known != id);
                    setup.checks.push((id, answer.map_or_else(Check::Failed, |()| Check::Done)));
                    setup.read(cx);
                    cx.notify();
                })
                .ok();
        });
        self.checks.retain(|(known, _)| known != source);
        self.checks.push((source.clone(), Check::Running { _task: task }));
        cx.notify();
    }

    /// Only local probes publish installed versions and report a manual installation.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let parts = self.registry.parts();
        self.reading = true;
        self._read = cx.spawn(async move |setup, cx| {
            let parts = parts.await;
            setup
                .update(cx, |setup, cx| {
                    for part in &parts {
                        if part.found.is_some() && setup.parts().iter().any(|old| old.id == part.id && old.found.is_none()) {
                            cx.emit(SetupEvent::Got(part.id.clone()));
                        }
                    }
                    // A source gone took its parts: their downloads stop, their failures go.
                    let listed = |id: &Ref| parts.iter().any(|part| part.id == *id);
                    setup.gets.retain(|get| listed(&get.part));
                    setup.failures.retain(|(id, ..)| listed(id));
                    (setup.parts, setup.reading) = (Some(parts), false);
                    cx.notify();
                })
                .ok();
        });
    }

    fn step(&mut self, part: &Ref, version: &Option<String>, step: Step, cx: &mut Context<Self>) {
        let Some(get) = self.gets.iter_mut().find(|get| get.part == *part) else { return };
        let before = get.now.shown();
        match step {
            Step::Progress { done, total } => (get.now.done, get.now.total) = (done, total),
            Step::Installing => get.now.installing = true,
            Step::Done(result) => return self.finish(part, version.clone(), result, cx),
        }
        if get.now.shown() != before {
            cx.notify();
        }
    }

    fn finish(&mut self, part: &Ref, version: Option<String>, result: Result<(), Failure>, cx: &mut Context<Self>) {
        self.gets.retain(|get| get.part != *part);
        self.failures.retain(|(id, ..)| id != part);
        match result {
            Ok(()) => {
                if let Some(done) = self.parts.iter_mut().flatten().find(|known| known.id == *part) {
                    done.newer = None;
                }
                cx.emit(SetupEvent::Got(part.clone()));
            }
            Err(failure) => {
                log::warn!("setup get: {failure}");
                self.failures.push((part.clone(), version, failure));
            }
        }
        self.read(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_progress_shows_whole_megabytes_and_its_share_once_the_total_is_known() {
        let now = Getting { done: 25 * MB + 400, total: None, installing: false };
        assert_eq!((now.done_mb(), now.total_mb(), now.fraction()), (25, None, None));
        let now = Getting { total: Some(100 * MB), ..now };
        assert_eq!((now.done_mb(), now.total_mb()), (25, Some(100)));
        assert!((now.fraction().unwrap_or_default() - 0.25).abs() < 0.001);
    }

    #[test]
    fn bytes_within_a_megabyte_do_not_change_what_shows() {
        let before = Getting { done: 2 * MB, total: Some(70 * MB), installing: false };
        let after = Getting { done: 2 * MB + 5_000, ..before };
        assert_eq!(before.shown(), after.shown());
    }
}
