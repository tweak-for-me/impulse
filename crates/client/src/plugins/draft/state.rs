//! What an author sees of the folder they watch: its reloads, the save that did not load, its log.

use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use model::{
    Approval, Mistake, SourceId, Wrong,
    extensions::{Level, Lifetime, Told},
    market::{Access, Change, Grant, Part, Place},
};

use crate::{plugins::Problem, storage::now};

/// Lines of the log kept.
const LINES: usize = 500;
const RELOADS: usize = 50;

/// The watched folder, as it is now. It stays after the watch ends, until the user closes it.
#[derive(Clone, Debug)]
pub struct Watched {
    pub id: SourceId,
    pub name: String,
    pub version: String,
    pub folder: PathBuf,
    /// Of the files that run.
    pub digest: String,
    /// What the user approved: a save that asks for more ends the watch.
    pub access: Access,
    /// The last fifty, the latest last: the first is the install itself.
    pub reloads: VecDeque<Reloaded>,
    /// How many times a save was loaded.
    pub count: u32,
    /// The call the user waited on longest since the last reload.
    pub slowest: Option<Slow>,
    /// The latest save, when it did not load; the one before it keeps running.
    pub failed: Option<FailedSave>,
    /// What its author wrote and nothing reads.
    pub notes: Vec<Mistake>,
    /// The script's latest exception since the last reload.
    pub fault: Option<Mistake>,
    /// The latest last.
    pub log: VecDeque<Arc<Line>>,
    /// Why nothing watches it any more, and since when, ms since 1970.
    pub ended: Option<(u64, Ended)>,
    generation: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reloaded {
    /// Ms since 1970.
    pub at: u64,
    /// From the save being read to the plugin running.
    pub took: Duration,
}

/// A call the user waited on: how long it took of what it may.
#[derive(Clone, Debug, PartialEq)]
pub struct Slow {
    /// The part's id.
    pub part: String,
    pub took: Duration,
    pub most: Duration,
}

#[derive(Clone, Debug)]
pub struct FailedSave {
    /// Ms since 1970.
    pub at: u64,
    /// `Problem::Refused` has each thing to mend, with its place, a hint, the lines around and the script's calls.
    pub problem: Problem,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Ms since 1970.
    pub at: u64,
    pub level: Level,
    /// English, or the plugin's own words.
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ended {
    ByUser,
    /// A save asks for other access or parts: it waits for the user, and the one before it keeps running.
    Asks {
        access: Change<Grant>,
        parts: Change<Part>,
    },
    /// Impulse stopped it for its failures.
    Failing,
    /// It was turned off, removed, changed or installed anew, or its folder is gone.
    Replaced,
}

impl Watched {
    pub(super) fn new(folder: PathBuf, approval: &Approval, life: &Lifetime) -> Self {
        Self {
            id: approval.id.clone(),
            name: approval.name.clone(),
            version: approval.version.clone(),
            folder,
            digest: approval.digest.clone(),
            access: approval.access.clone(),
            reloads: VecDeque::new(),
            count: 0,
            slowest: None,
            failed: None,
            notes: approval.notes.clone(),
            fault: None,
            log: VecDeque::new(),
            ended: None,
            generation: life.generation,
        }
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation
    }

    pub(super) fn say(&mut self, level: Level, text: String) {
        if self.log.len() == LINES {
            self.log.pop_front();
        }
        self.log.push_back(Line { at: now(), level, text }.into());
    }

    pub(super) fn loaded(&mut self, next: &Approval, life: &Lifetime, started: Instant) {
        let took = started.elapsed();
        self.version.clone_from(&next.version);
        self.name.clone_from(&next.name);
        self.digest.clone_from(&next.digest);
        self.notes.clone_from(&next.notes);
        (self.generation, self.slowest, self.failed, self.fault) = (life.generation, None, None, None);
        // The version before it may fail while this one is being installed.
        self.ended.take_if(|(_, why)| *why == Ended::Failing);
        if self.reloads.len() == RELOADS {
            self.reloads.pop_front();
        }
        self.reloads.push_back(Reloaded { at: now(), took });
        self.count += u32::from(self.reloads.len() > 1);
        self.say(Level::Info, format!("loaded in {} ms", took.as_millis()));
    }

    pub(super) fn not_loaded(&mut self, problem: Problem) {
        let count = if let Problem::Refused(refusal) = &problem { refusal.mistakes.len().max(1) } else { 1 };
        self.say(Level::Error, format!("not loaded: {count} mistake{}", if count == 1 { "" } else { "s" }));
        self.failed = Some(FailedSave { at: now(), problem });
    }

    pub(super) fn end(&mut self, ended: Ended) {
        if self.ended.is_some() {
            return;
        }
        if let Ended::Asks { access, parts } = &ended {
            let named = |grant: &Grant| match grant {
                Grant::Permission(name) => format!("permissions {name}"),
                Grant::Host(host) => format!("hosts {host}"),
                Grant::Link(host) => format!("links {host}"),
            };
            let place = |part: &Part| match &part.place {
                Place::Slot(slot) => format!("{slot:?}/{}", part.id).to_lowercase(),
                place => format!("{place:?}/{}", part.id).to_lowercase(),
            };
            if let Some(changes) = changes(access, named) {
                self.say(Level::Warn, format!("access changed: {changes}"));
            }
            if let Some(changes) = changes(parts, place) {
                self.say(Level::Warn, format!("parts changed: {changes}"));
            }
        }
        self.say(Level::Info, "watching stopped".into());
        self.ended = Some((now(), ended));
    }

    /// Takes what `life` says of itself; whether that is this draft's running version.
    pub(in crate::plugins) fn told(&mut self, id: &SourceId, generation: u64, told: &Told) -> bool {
        if self.id != *id || self.generation != generation {
            return false;
        }
        match told {
            Told::Said(level, text) => self.say(*level, model::clean(text).trim_end().to_owned()),
            Told::Fault { part, mistake } => {
                let said = if let Wrong::Said(why) = &mistake.what { why.as_str() } else { "failed" };
                self.say(Level::Error, format!("{}: {part}: {said}", crate::plugins::health::location(mistake)));
                self.fault = Some(mistake.clone());
            }
            Told::Ran { part, drawn: Some((took, most)) } => {
                self.say(Level::Info, format!("{part}: {} ms", took.as_millis()));
                if self.slowest.as_ref().is_none_or(|slow| slow.took < *took) {
                    self.slowest = Some(Slow { part: part.clone(), took: *took, most: *most });
                }
            }
            Told::Ran { .. } => return false,
            Told::Stopped => self.end(Ended::Failing),
        }
        true
    }
}

fn changes<T>(change: &Change<T>, name: impl Fn(&T) -> String) -> Option<String> {
    let new = change.new.iter().map(|one| format!("+ {}", name(one)));
    let all: Vec<_> = new.chain(change.gone.iter().map(|one| format!("- {}", name(one)))).collect();
    (!all.is_empty()).then(|| all.join(", "))
}
