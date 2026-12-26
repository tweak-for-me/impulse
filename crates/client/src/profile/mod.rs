//! `games.json`: what the user keeps about each game and each trainer.

mod collections;
mod game;
mod trainer;

use std::collections::HashMap;

use model::Ref;
use serde::{Deserialize, Serialize};

pub use collections::{Active, COLLECTIONS_LIMIT, Collection, NAME_LENGTH};
pub use game::{GameProfile, OverlayChoice, OverlayMode, ReleasePick};
pub use trainer::{ModLayout, TrainerProfile, Values};

use crate::{
    library::GameId,
    storage::{BEFORE_MOVES, Paths, Stored},
};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    games: HashMap<GameId, GameProfile>,
    #[serde(with = "crate::storage::by_ref")]
    trainers: HashMap<Ref, TrainerProfile>,
}

pub struct Profiles {
    kept: Stored<Kept>,
}

impl Profiles {
    pub fn load(paths: &Paths) -> Self {
        Self { kept: Stored::load(paths.games()) }
    }

    pub fn game(&self, game: &GameId) -> &GameProfile {
        self.kept.games.get(game).unwrap_or(GameProfile::blank())
    }

    pub fn trainer(&self, trainer: &Ref) -> &TrainerProfile {
        self.kept.trainers.get(trainer).unwrap_or(TrainerProfile::blank())
    }

    /// Forgets what the user kept of `trainer`: pins, collections, values.
    pub fn forget_trainer(&mut self, trainer: &Ref) {
        if self.kept.trainers.contains_key(trainer) {
            self.kept.edit(|kept| kept.trainers.remove(trainer));
        }
    }

    /// The games the user starred, installed or not, in no order, each with the record it shows as while not listed.
    pub fn favorites(&self) -> impl Iterator<Item = (&GameId, Option<Ref>)> {
        let record = |id: &GameId, profile: &GameProfile| id.as_record().or_else(|| Ref::parse(profile.record.as_deref()?));
        self.kept.games.iter().filter(|(_, profile)| profile.favorite).map(move |(id, profile)| (id, record(id, profile)))
    }

    /// The games the user hid, in no order.
    pub fn hidden(&self) -> impl Iterator<Item = &GameId> {
        self.kept.games.iter().filter(|(_, game)| game.hidden).map(|(id, _)| id)
    }

    /// Each game Impulse ran, in no order: when its last run went live and its seconds live.
    pub fn played(&self) -> impl Iterator<Item = (&GameId, (u64, u64))> {
        self.kept.games.iter().filter(|(_, game)| game.sessions > 0).map(|(id, game)| (id, (game.played_at, game.played)))
    }

    /// Takes each game to the row its key moved to (`Library::moved_to`), merged in key order with what the row has;
    /// whether one moved.
    pub fn moved(&mut self, moved_to: impl Fn(&GameId) -> Option<GameId>) -> bool {
        let mut moves = GameId::moves(self.kept.games.keys(), moved_to);
        if moves.is_empty() {
            return false;
        }
        moves.sort();
        self.kept.keep_copy(BEFORE_MOVES);
        self.kept.edit(|kept| {
            for (from, to) in moves {
                if let Some(mut profile) = kept.games.remove(&from) {
                    if let Some(record) = from.as_record() {
                        profile.record.get_or_insert_with(|| record.to_string());
                    }
                    kept.games.entry(to).or_default().absorb(profile);
                }
            }
        });
        true
    }

    /// Whether a collection of any trainer has a hotkey.
    pub fn keyed(&self) -> bool {
        self.kept.trainers.values().any(|trainer| trainer.keyed().next().is_some())
    }

    pub fn unkey_all(&mut self) {
        self.kept.edit(|kept| kept.trainers.values_mut().for_each(TrainerProfile::unkey));
    }

    /// Changes a game's profile and saves.
    pub fn edit_game<R>(&mut self, game: &GameId, change: impl FnOnce(&mut GameProfile) -> R) -> R {
        self.kept.edit(|kept| change(kept.games.entry(game.clone()).or_default()))
    }

    /// Changes a trainer's profile and saves.
    pub fn edit_trainer<R>(&mut self, trainer: &Ref, change: impl FnOnce(&mut TrainerProfile) -> R) -> R {
        self.kept.edit(|kept| change(kept.trainers.entry(trainer.clone()).or_default()))
    }

    /// `edit_trainer` for what may change many times a second: written by `flush`, or with the next edit.
    pub fn change_trainer(&mut self, trainer: &Ref, change: impl FnOnce(&mut TrainerProfile)) {
        change(self.kept.get_mut().trainers.entry(trainer.clone()).or_default());
    }

    pub fn flush(&mut self) {
        self.kept.flush();
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use model::SourceId;

    use super::*;
    use crate::storage::{migrate, temp_paths};

    #[test]
    fn a_v1_profile_splits_into_its_game_and_trainer_and_survives_a_reload() {
        let paths = temp_paths();
        fs::write(paths.games(), br#"{"old":{"favorite":true,"save_mods":true,"folded":["PLAYER"]}}"#).unwrap();
        migrate(&paths, &SourceId::new("s").unwrap());
        let (old, trainer) = (GameId::record(&Ref::parse("s:old").unwrap()), Ref::parse("s:old").unwrap());
        let mut profiles = Profiles::load(&paths);
        assert!(profiles.game(&old).favorite && profiles.trainer(&trainer).save_mods);
        assert!(profiles.trainer(&trainer).folded_labels.contains("PLAYER") && profiles.trainer(&trainer).pinned.is_none());
        let new = GameId::record(&Ref::parse("s:new").unwrap());
        assert!(!profiles.game(&new).favorite);
        profiles.edit_game(&new, |game| game.sessions += 1);
        profiles.edit_trainer(&trainer, |trainer| {
            trainer.collect("Boss", "skull", 0).unwrap().keep_mod("a", Some(1.));
        });
        let back = Profiles::load(&paths);
        assert!(back.game(&old).favorite && back.game(&new).sessions == 1);
        assert_eq!(back.trainer(&trainer).collections[0].mods["a"], 1.);
    }

    #[test]
    fn games_kept_by_records_merge_into_their_row_and_a_star_keeps_its_record() {
        let paths = temp_paths();
        let record = |id: &str| GameId::record(&Ref::parse(id).unwrap());
        let row = GameId::parse("store:steam:1@c:\\g").unwrap();
        let mut profiles = Profiles::load(&paths);
        let map = Ref::parse("m:isle").unwrap();
        profiles.edit_game(&record("s:1"), |game| (game.sessions, game.played, game.last, game.teleport_lift) = (2, 60, 10, Some(1.)));
        profiles.edit_game(&record("s:2"), |game| game.set_map(&map));
        profiles.edit_game(&record("s:2"), |game| {
            (game.favorite, game.sessions, game.played, game.last, game.teleport_lift) = (true, 1, 5, 5, Some(2.));
            game.set_overlay(Some(OverlayMode::Off));
        });
        profiles.edit_game(&record("s:3"), |game| game.favorite = true);
        // An install that moved: its game goes to the new folder's row, read as no record.
        let (old, new) = (GameId::parse("store:steam:4@c:\\old").unwrap(), GameId::parse("store:steam:4@d:\\new").unwrap());
        profiles.edit_game(&old, |game| (game.favorite, game.hidden) = (true, true));
        let moved_to = |key: &GameId| match key.as_record() {
            Some(of) => (of.id() != "3").then(|| row.clone()),
            None => (*key == old).then(|| new.clone()),
        };
        assert!(profiles.moved(moved_to));
        assert!(profiles.game(&record("s:3")).favorite, "a record no row holds stays");
        assert!(profiles.game(&new).favorite && profiles.game(&new).record.is_none() && !profiles.game(&old).favorite);
        let moved = Profiles::load(&paths);
        assert_eq!(moved.hidden().collect::<Vec<_>>(), [&new]);
        let game = moved.game(&row);
        assert_eq!((game.favorite, game.sessions, game.played, game.last, game.teleport_lift), (true, 3, 65, 10, Some(1.)));
        assert_eq!((game.overlay(), game.map()), (Some(OverlayMode::Off), Some(map)));
        let favorites: HashMap<_, _> = moved.favorites().map(|(id, record)| (id.clone(), record)).collect();
        assert_eq!(favorites[&row], Ref::parse("s:1"), "the first record's, in key order");
        assert!(paths.games().with_extension("v2.json").exists());

        let mut starred = GameProfile::default();
        starred.toggle_favorite(Ref::parse("s:9").as_ref());
        assert_eq!((starred.favorite, starred.record.as_deref()), (true, Some("s:9")));
    }

    #[test]
    fn one_game_history_serves_trainers_with_their_own_save_settings() {
        let values = |value| Values::from([("a".to_owned(), value)]);
        let mut on = TrainerProfile { save_mods: true, values: values(1.), ..Default::default() };
        let mut off = TrainerProfile { values: values(2.), ..Default::default() };
        let mut game = GameProfile::default();
        game.opened(5);
        assert_eq!(on.saved(), Some(&values(1.)));
        assert!(off.saved().is_none());
        on.keep(|_| (values(3.), None));
        off.keep(|_| panic!("saving is off"));
        game.closed(20);
        assert_eq!((game.sessions, game.played, game.last), (1, 20, 20));
        assert_eq!((on.values, off.values), (values(3.), values(2.)));
    }
}
