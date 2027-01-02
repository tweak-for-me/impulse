//! What a plugin holds in place of our ids: a game's names its folder, a trainer's or a map's its source.

use std::{
    collections::VecDeque,
    rc::Weak,
    sync::{
        LazyLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use client::{library::GameId, map::Pinned};
use model::{Map, Ref};
use rustc_hash::FxHashMap as HashMap;

use crate::run::RunId;

/// Pins are handed out one found at a time for as long as the app runs: only the newest can be marked.
const PINS: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Target {
    Game(GameId),
    Run(RunId),
    /// By its trainer: an id is only its own within it.
    Collection(Ref, u32),
    Map(Ref),
}

#[derive(Default)]
pub(super) struct Handles {
    of: HashMap<Target, u64>,
    targets: HashMap<u64, Target>,
    pins: VecDeque<(u64, Weak<Map>, Pinned)>,
}

/// Counted from the clock, never from zero: a handle a plugin kept from an earlier start must name nothing, not another
/// target.
fn fresh() -> u64 {
    static NEXT: LazyLock<AtomicU64> =
        LazyLock::new(|| AtomicU64::new(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_micros() as u64)));
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Handles {
    pub fn of(&mut self, target: Target) -> u64 {
        *self.of.entry(target).or_insert_with_key(|target| {
            let handle = fresh();
            self.targets.insert(handle, target.clone());
            handle
        })
    }

    pub fn get(&self, handle: u64) -> Option<&Target> {
        self.targets.get(&handle)
    }

    /// Its id may name another one from now on.
    pub fn forget(&mut self, target: &Target) {
        if let Some(handle) = self.of.remove(target) {
            self.targets.remove(&handle);
        }
    }

    pub fn of_pin(&mut self, map: &Weak<Map>, pin: &Pinned) -> u64 {
        if self.pins.len() == PINS {
            self.pins.pop_front();
        }
        let handle = fresh();
        self.pins.push_back((handle, map.clone(), pin.clone()));
        handle
    }

    pub fn pin(&self, handle: u64) -> Option<(&Weak<Map>, &Pinned)> {
        self.pins.iter().find(|(kept, ..)| *kept == handle).map(|(_, map, pin)| (map, pin))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trainer() -> Ref {
        Ref::parse("s:t").unwrap()
    }

    #[test]
    fn a_reused_collection_id_never_answers_to_the_deleted_ones_handle() {
        let mut handles = Handles::default();
        let collection = Target::Collection(trainer(), 1);
        let deleted = handles.of(collection.clone());
        assert_eq!(handles.of(collection.clone()), deleted, "stable while it is there");
        handles.forget(&collection);
        let reused = handles.of(collection.clone());
        assert_ne!(reused, deleted);
        assert_eq!((handles.get(deleted), handles.get(reused)), (None, Some(&collection)));
    }

    #[test]
    fn a_new_run_of_the_same_game_is_another_target() {
        let mut handles = Handles::default();
        let [first, second] = [1, 2].map(|id| handles.of(Target::Run(RunId::test(id))));
        assert_eq!(handles.get(first), Some(&Target::Run(RunId::test(1))));
        assert_eq!(handles.get(second), Some(&Target::Run(RunId::test(2))));
    }

    #[test]
    fn a_handle_of_another_plugin_or_an_earlier_start_names_nothing() {
        let (mut one, mut other) = (Handles::default(), Handles::default());
        let game = Target::Game(GameId::parse(r"store:steam:1@c:\g").unwrap());
        let theirs = one.of(game.clone());
        let ours = other.of(game);
        assert!(other.get(theirs).is_none());
        assert!((0..100).all(|early| other.get(early).is_none()));
        assert!(ours < 1 << 53, "exact in a script");
    }

    #[test]
    fn only_the_newest_pins_can_be_marked() {
        let mut handles = Handles::default();
        let pin = Pinned::Map("a".into());
        let copy = Weak::new();
        let given: Vec<u64> = (0..=PINS).map(|_| handles.of_pin(&copy, &pin)).collect();
        assert!(handles.pin(given[0]).is_none());
        assert!(given[1..].iter().all(|&handle| handles.pin(handle).is_some_and(|(map, kept)| map.ptr_eq(&copy) && kept == &pin)));
        assert!(handles.get(given[PINS]).is_none(), "a pin is no other target");
    }
}
