//! The start that did not finish: what was starting then is suspended, and the user says what starts again.

use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use model::{Failure, SourceId};

use super::{Event, Plugins};

/// The start's marker file. Drop it when the window has stayed up, or on a clean exit before then.
#[must_use]
pub struct Starting {
    marker: PathBuf,
    /// Which of this run's starts it is, of how many: only the last one's marker is there to go.
    start: usize,
    starts: Arc<AtomicUsize>,
}

impl Drop for Starting {
    fn drop(&mut self) {
        if self.start == self.starts.load(Ordering::Acquire)
            && let Err(e) = disk::found(fs::remove_file(&self.marker))
        {
            log::warn!("plugin start marker: {e}");
        }
    }
}

/// The last start did not finish.
#[derive(Clone, Debug, PartialEq)]
pub struct Suspended {
    /// The plugin that was starting then; `None` when all had started.
    pub plugin: Option<SourceId>,
}

impl Plugins {
    /// Starts the plugins that are on, unless the last start did not finish or `disabled` (blocking, before the window).
    pub fn boot(&self, disabled: bool) -> Option<Starting> {
        let marker = self.paths.plugin_start();
        let left = disk::found(fs::read_to_string(&marker)).unwrap_or_else(|_| Some(String::new()));
        self.safe.store(disabled, Ordering::Release);
        if disabled {
            // A start without plugins ends what the last crash suspended.
            return left.map(|_| self.starting(marker));
        }
        if self.host.enabled().is_empty() {
            return None;
        }
        if let Some(left) = left {
            let plugin = left.lines().last().and_then(SourceId::new).filter(|id| id.plugin_id().is_some());
            log::warn!("the previous start did not finish; plugins are suspended");
            self.safe.store(true, Ordering::Release);
            *self.suspended.lock() = Some(Suspended { plugin });
            return Some(self.starting(marker));
        }
        self.start_marked()
    }

    /// No plugin runs in this start.
    pub fn safe_mode(&self) -> bool {
        self.safe.load(Ordering::Acquire)
    }

    /// Why none runs, when the last start is the reason.
    pub fn suspended(&self) -> Option<Suspended> {
        self.suspended.lock().clone()
    }

    /// Starts the plugins now that they are suspended, first turning `without` off for good (blocking). Hold what it
    /// gives for ten seconds, or to the exit.
    pub fn resume(&self, without: Option<&SourceId>) -> Result<Option<Starting>, Failure> {
        if let Some(id) = without {
            self.host.set_enabled(id, false)?;
        }
        *self.suspended.lock() = None;
        self.safe.store(false, Ordering::Release);
        let starting = self.start_marked();
        self.touch();
        Ok(starting)
    }

    fn starting(&self, marker: PathBuf) -> Starting {
        let start = self.starts.fetch_add(1, Ordering::AcqRel) + 1;
        Starting { marker, start, starts: self.starts.clone() }
    }

    fn start_marked(&self) -> Option<Starting> {
        let path = self.paths.plugin_start();
        match File::create(&path) {
            Ok(mut file) => {
                let marker = self.starting(path);
                self.start(|id| {
                    // Its name is in the file before its first line runs: a crash of ours leaves the file as it is.
                    let _ = writeln!(file, "{}", id.map_or("", SourceId::as_str));
                });
                Some(marker)
            }
            Err(e) => {
                log::warn!("cannot mark plugin startup: {e}");
                self.safe.store(true, Ordering::Release);
                self.tell(Event::Active);
                None
            }
        }
    }

    /// Adds every enabled plugin that opens; one that does not keeps its failure.
    pub(super) fn start(&self, mut mark: impl FnMut(Option<&SourceId>)) {
        let _order = self.order.lock();
        for id in self.host.enabled() {
            mark(Some(&id));
            if let Err(e) = self.activate(&id) {
                log::warn!("plugin {}: {e}", id.as_str());
            }
        }
        mark(None);
    }
}
