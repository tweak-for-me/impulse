//! What the sources need on this PC beyond the app (`model::Setup`): the parts, the downloads under way and the
//! last check. `SetupNotice` (`page/setup_notice.rs`) draws it.

use std::sync::Arc;

use client::Registry;
use futures::StreamExt as _;
use gpui_kit::{Context, Entity, EventEmitter, Task};
use model::{Failure, FailureKind, Part, Ref, Step};

use crate::sources::{Sources, SourcesChanged};

/// A progress shows in whole megabytes.
const MB: u64 = 1_000_000;

/// A part was downloaded and installed.
pub enum SetupEvent {
    Got(Ref),
}

/// The check for newer parts.
#[derive(Clone)]
pub enum Check {
    Idle,
    Running,
    Failed(Failure),
    /// Its parts replaced the list.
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
    // Dropped: the download stops, if it has not begun to install.
    _task: Task<()>,
}

pub struct Setup {
    registry: Arc<Registry>,
    /// `None` until first read.
    parts: Option<Vec<Part>>,
    gets: Vec<Get>,
    /// Each part's last failed get.
    failures: Vec<(Ref, Failure)>,
    check: Check,
    _read: Task<()>,
    _check: Task<()>,
}

impl EventEmitter<SetupEvent> for Setup {}

impl Setup {
    pub fn new(registry: Arc<Registry>, sources: &Entity<Sources>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(sources, |setup, _, _: &SourcesChanged, cx| setup.read(cx)).detach();
        let mut setup = Self {
            registry,
            parts: None,
            gets: Vec::new(),
            failures: Vec::new(),
            check: Check::Idle,
            _read: Task::ready(()),
            _check: Task::ready(()),
        };
        setup.read(cx);
        setup
    }

    /// The parts are not read yet.
    pub fn probing(&self) -> bool {
        self.parts.is_none()
    }

    pub fn parts(&self) -> &[Part] {
        self.parts.as_deref().unwrap_or_default()
    }

    /// Some part that is not optional is not on this PC.
    pub fn missing(&self) -> bool {
        self.parts().iter().any(|part| part.found.is_none() && !part.optional)
    }

    pub fn newer(&self) -> bool {
        self.parts().iter().any(|part| part.newer.is_some())
    }

    pub fn getting(&self, part: &Ref) -> Option<Getting> {
        self.gets.iter().find(|get| get.part == *part).map(|get| get.now)
    }

    pub fn failure(&self, part: &Ref) -> Option<&Failure> {
        self.failures.iter().find(|(id, _)| id == part).map(|(_, failure)| failure)
    }

    pub fn checked(&self) -> &Check {
        &self.check
    }

    /// Downloads and installs `part`; one already under way goes on.
    pub fn get(&mut self, part: &Ref, cx: &mut Context<Self>) {
        if self.getting(part).is_some() {
            return;
        }
        self.failures.retain(|(id, _)| id != part);
        let (mut steps, id) = (self.registry.get(part), part.clone());
        let task = cx.spawn(async move |setup, cx| {
            while let Some(step) = steps.next().await {
                let done = matches!(step, Step::Done(_));
                if setup.update(cx, |setup, cx| setup.step(&id, step, cx)).is_err() || done {
                    return;
                }
            }
            setup.update(cx, |setup, cx| setup.finish(&id, Err(Failure::new(FailureKind::Internal)), cx)).ok();
        });
        let now = Getting { done: 0, total: None, installing: false };
        self.gets.push(Get { part: part.clone(), now, _task: task });
        cx.notify();
    }

    /// Stops the download of `part`, unless it is installing: that finishes on its own.
    pub fn cancel(&mut self, part: &Ref, cx: &mut Context<Self>) {
        let before = self.gets.len();
        self.gets.retain(|get| get.part != *part || get.now.installing);
        if self.gets.len() != before {
            cx.notify();
        }
    }

    /// Asks the sources for newer parts; one check at a time.
    pub fn check(&mut self, cx: &mut Context<Self>) {
        if matches!(self.check, Check::Running) {
            return;
        }
        self.check = Check::Running;
        cx.notify();
        let asked = self.registry.check();
        self._check = cx.spawn(async move |setup, cx| {
            let answer = asked.await;
            setup
                .update(cx, |setup, cx| {
                    setup.check = match answer {
                        Ok(parts) => {
                            setup.parts = Some(parts);
                            Check::Done
                        }
                        Err(failure) => {
                            log::warn!("setup check: {failure}");
                            Check::Failed(failure)
                        }
                    };
                    cx.notify();
                })
                .ok();
        });
    }

    /// Reads what is on this PC; a read under way is dropped, and so is a check: it read the PC before.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        if matches!(self.check, Check::Running) {
            (self.check, self._check) = (Check::Idle, Task::ready(()));
        }
        let parts = self.registry.parts();
        self._read = cx.spawn(async move |setup, cx| {
            let mut parts = parts.await;
            setup
                .update(cx, |setup, cx| {
                    for part in &mut parts {
                        let old = setup.parts().iter().find(|old| old.id == part.id);
                        // Without the network a read knows no newer part: what a check found stays.
                        part.newer = old.and_then(|old| old.newer.clone());
                        // Installed by hand meanwhile: as if got.
                        if old.is_some_and(|old| old.found.is_none()) && part.found.is_some() {
                            cx.emit(SetupEvent::Got(part.id.clone()));
                        }
                    }
                    setup.parts = Some(parts);
                    cx.notify();
                })
                .ok();
        });
    }

    fn step(&mut self, part: &Ref, step: Step, cx: &mut Context<Self>) {
        let Some(get) = self.gets.iter_mut().find(|get| get.part == *part) else { return };
        let before = get.now.shown();
        match step {
            Step::Progress { done, total } => (get.now.done, get.now.total) = (done, total),
            Step::Installing => get.now.installing = true,
            Step::Done(result) => return self.finish(part, result, cx),
        }
        if get.now.shown() != before {
            cx.notify();
        }
    }

    fn finish(&mut self, part: &Ref, result: Result<(), Failure>, cx: &mut Context<Self>) {
        self.gets.retain(|get| get.part != *part);
        self.failures.retain(|(id, _)| id != part);
        match result {
            Ok(()) => {
                if let Some(done) = self.parts.iter_mut().flatten().find(|known| known.id == *part) {
                    done.newer = None;
                }
                cx.emit(SetupEvent::Got(part.clone()));
            }
            Err(failure) => {
                log::warn!("setup get: {failure}");
                self.failures.push((part.clone(), failure));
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
