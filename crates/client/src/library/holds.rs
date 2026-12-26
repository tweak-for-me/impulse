//! What a run occupies: its game's install and its engine's trainer. Other engines and trainers stay open to edits.

use std::sync::Arc;

use model::{EngineId, Ref};
use parking_lot::Mutex;

use super::GameId;

/// One occupied place: the trainer a run uses on an engine of a game.
#[derive(Clone, PartialEq)]
struct Slot {
    game: GameId,
    engine: EngineId,
    trainer: Ref,
}

/// Written by a run (`hold`), read by whoever changes a game's install, an engine's trainers or an import.
#[derive(Clone, Default)]
pub struct Holds(Arc<Mutex<Vec<Slot>>>);

/// The slot stays occupied while it lives.
pub struct Hold(Holds, Slot);

impl Holds {
    /// Occupies `engine` of `game` with `trainer` (the exact ref the run uses). The game's install stays held while
    /// any of its slots lives.
    pub fn hold(&self, game: GameId, engine: EngineId, trainer: Ref) -> Hold {
        let slot = Slot { game, engine, trainer };
        self.0.lock().push(slot.clone());
        Hold(self.clone(), slot)
    }

    /// Any slot of `game` lives: its install is not changed.
    pub fn holds(&self, game: &GameId) -> bool {
        self.0.lock().iter().any(|slot| slot.game == *game)
    }

    /// `engine` of `game` has a run: its choices are not changed. Another engine of the game is not asked.
    pub fn holds_engine(&self, game: &GameId, engine: &EngineId) -> bool {
        self.0.lock().iter().any(|slot| slot.game == *game && slot.engine == *engine)
    }

    /// A run, in any game, uses exactly `trainer`: its file and its trust are not changed.
    pub fn holds_trainer(&self, trainer: &Ref) -> bool {
        self.0.lock().iter().any(|slot| slot.trainer == *trainer)
    }
}

impl Hold {
    pub fn trainer(&self) -> &Ref {
        &self.1.trainer
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let mut list = self.0.0.lock();
        if let Some(at) = list.iter().position(|slot| *slot == self.1) {
            list.swap_remove(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(at: u8) -> GameId {
        GameId::parse(&format!("store:steam:{at}@c:\\g")).unwrap()
    }

    fn engine(name: &str) -> EngineId {
        EngineId::new(name).unwrap()
    }

    fn trainer(id: &str) -> Ref {
        Ref::parse(id).unwrap()
    }

    #[test]
    fn any_slot_of_a_game_holds_its_install_until_the_last_is_dropped() {
        let holds = Holds::default();
        let first = holds.hold(game(1), engine("wand"), trainer("wand:1"));
        let second = holds.hold(game(1), engine("ce"), trainer("tables:a"));
        assert!(holds.holds(&game(1)) && !holds.holds(&game(2)));
        drop(first);
        assert!(holds.holds(&game(1)), "the other engine's run still occupies it");
        drop(second);
        assert!(!holds.holds(&game(1)));
    }

    #[test]
    fn an_engine_is_held_only_in_the_game_that_runs_it() {
        let holds = Holds::default();
        let _run = holds.hold(game(1), engine("wand"), trainer("wand:1"));
        assert!(holds.holds_engine(&game(1), &engine("wand")));
        assert!(!holds.holds_engine(&game(1), &engine("ce")), "an idle engine of a held game stays open to edits");
        assert!(!holds.holds_engine(&game(2), &engine("wand")), "another game's engine is not held");
    }

    #[test]
    fn a_trainer_is_held_by_its_exact_ref_across_games() {
        let holds = Holds::default();
        let _run = holds.hold(game(1), engine("ce"), trainer("tables:a"));
        assert!(holds.holds_trainer(&trainer("tables:a")), "a game that only keeps it is not asked");
        assert!(!holds.holds_trainer(&trainer("tables:b")) && !holds.holds_trainer(&trainer("wand:a")));
    }

    #[test]
    fn equal_slots_hold_until_each_is_dropped_and_a_clone_shares_them() {
        let holds = Holds::default();
        let seen = holds.clone();
        let first = holds.hold(game(1), engine("wand"), trainer("wand:1"));
        let second = holds.hold(game(1), engine("wand"), trainer("wand:1"));
        drop(first);
        assert!(seen.holds_engine(&game(1), &engine("wand")) && seen.holds_trainer(&trainer("wand:1")));
        drop(second);
        assert!(!seen.holds(&game(1)) && !seen.holds_engine(&game(1), &engine("wand")) && !seen.holds_trainer(&trainer("wand:1")));
    }
}
