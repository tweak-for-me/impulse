//! The trainers chosen for one game: a library game's, or one edition's of it.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::library::Choice;

/// As text: a choice that does not parse is ignored.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Slot {
    /// What each engine's choice names (`Choice::names`).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, String>,
    /// Each engine's other choices, newest first.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub kept: BTreeMap<String, Vec<String>>,
    /// An older build's trainer link, named the same way, until a listed trainer says its engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy: Option<String>,
    /// The program its trainers attach to in place of the one each names, by its file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process: Option<String>,
}

/// Where a removed choice was: in use, with the one that took its place, or at an index among the kept.
pub(super) enum Was {
    InUse(Option<String>),
    Kept(usize),
}

impl Slot {
    /// Takes each engine's choice of `other` where it has none; the rest of `other` is kept, after its own.
    pub fn absorb(&mut self, other: Slot) {
        self.legacy = self.legacy.take().or(other.legacy);
        self.process = self.process.take().or(other.process);
        for (engine, choice) in other.choices {
            if self.choices.contains_key(&engine) {
                self.keep(&engine, choice, usize::MAX);
            } else {
                self.drop_kept(&engine, &choice);
                self.choices.insert(engine, choice);
            }
        }
        for (engine, kept) in other.kept {
            for choice in kept {
                self.keep(&engine, choice, usize::MAX);
            }
        }
    }

    /// Uses `choice`, in place of a pending link too.
    pub fn take(&mut self, choice: &Choice) {
        self.legacy = None;
        self.set_current(choice.offer.engine.as_str(), choice.names().to_string());
    }

    /// Uses `names` on `engine`, the one it replaces kept first.
    fn set_current(&mut self, engine: &str, names: String) {
        self.drop_kept(engine, &names);
        if let Some(was) = self.choices.insert(engine.into(), names) {
            self.keep(engine, was, 0);
        }
    }

    /// Keeps `choice` at `at` (or last) among `engine`'s other choices, unless it is in use or kept.
    fn keep(&mut self, engine: &str, choice: String, at: usize) {
        if self.choices.get(engine) == Some(&choice) {
            return;
        }
        let kept = self.kept.entry(engine.into()).or_default();
        if !kept.contains(&choice) {
            kept.insert(at.min(kept.len()), choice);
        }
    }

    /// Where `names` was among `engine`'s kept ones, once dropped.
    fn drop_kept(&mut self, engine: &str, names: &str) -> Option<usize> {
        let kept = self.kept.get_mut(engine)?;
        let at = kept.iter().position(|kept| kept == names);
        kept.retain(|kept| kept != names);
        if kept.is_empty() {
            self.kept.remove(engine);
        }
        at
    }

    /// Drops `names` from `engine`: in use, the newest kept takes its place. Where it was.
    pub fn remove(&mut self, engine: &str, names: &str) -> Option<Was> {
        if self.choices.get(engine).is_some_and(|choice| choice == names) {
            match self.kept.get(engine).and_then(|kept| kept.first()).cloned() {
                Some(next) => {
                    self.drop_kept(engine, &next);
                    self.choices.insert(engine.into(), next);
                }
                None => {
                    self.choices.remove(engine);
                }
            }
            return Some(Was::InUse(self.choices.get(engine).cloned()));
        }
        self.drop_kept(engine, names).map(Was::Kept)
    }

    /// Puts a removed choice back where it was; not in use again once the user has chosen another.
    pub fn restore(&mut self, engine: &str, names: String, was: Was) {
        match was {
            Was::Kept(at) => self.keep(engine, names, at),
            Was::InUse(next) if self.choices.get(engine) == next.as_ref() => self.set_current(engine, names),
            Was::InUse(_) => self.keep(engine, names, 0),
        }
    }

    /// Only promote a kept choice after dropping all the deleted ones.
    pub fn remove_many(&mut self, engine: &str, names: &HashSet<String>) {
        if let Some(kept) = self.kept.get_mut(engine) {
            kept.retain(|name| !names.contains(name));
            if kept.is_empty() {
                self.kept.remove(engine);
            }
        }
        if let Some(current) = self.choices.get(engine).filter(|name| names.contains(*name)).cloned() {
            self.remove(engine, &current);
        }
    }

    pub fn purge(&mut self, names: &HashSet<String>) {
        let engines: Vec<_> = self.engines().map(|(engine, _)| engine.clone()).collect();
        for engine in engines {
            self.remove_many(&engine, names);
        }
        self.legacy.take_if(|legacy| names.contains(legacy));
    }

    pub fn holds_any(&self, names: &HashSet<String>) -> bool {
        self.legacy.iter().chain(self.choices.values()).chain(self.kept.values().flatten()).any(|choice| names.contains(choice))
    }

    /// Each engine it has a choice of, with the one in use first.
    pub fn engines(&self) -> impl Iterator<Item = (&String, impl Iterator<Item = &String>)> {
        let engines = self.choices.keys().chain(self.kept.keys().filter(|engine| !self.choices.contains_key(*engine)));
        engines.map(|engine| (engine, self.choices.get(engine).into_iter().chain(self.kept.get(engine).into_iter().flatten())))
    }
}
