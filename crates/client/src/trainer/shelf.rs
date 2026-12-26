//! The sheets by game and engine: each engine's copy, which engine a game shows, and the newer copy that waits while a
//! run holds the shown one. A run holds a sheet, never a game: its copy stays whichever engine shows.

use std::collections::HashMap;

use model::{EngineId, Failure, Ref};

use super::{Keys, Sheet, SheetId};
use crate::{
    Load,
    library::{GameId, Stamp},
    profile::{Profiles, TrainerProfile},
};

/// A game's trainer in one engine: what a copy belongs to.
pub type Slot = (GameId, EngineId);

#[derive(Default)]
struct Entry {
    shown: Option<Load<Sheet>>,
    waiting: Option<Sheet>,
}

impl Entry {
    fn ready(&self) -> Option<&Sheet> {
        self.shown.as_ref()?.ready()
    }

    /// The shown copy, then the waiting one.
    fn copies_mut(&mut self) -> impl Iterator<Item = &mut Sheet> {
        self.shown.as_mut().and_then(Load::ready_mut).into_iter().chain(self.waiting.as_mut())
    }
}

#[derive(Default)]
struct Rows {
    /// The engine whose copy the game shows.
    selected: Option<EngineId>,
    engines: HashMap<EngineId, Entry>,
}

#[derive(Default)]
pub struct Shelf {
    games: HashMap<GameId, Rows>,
    /// Where each copy, shown or waiting, is: a sheet is found by its id without a scan.
    at: HashMap<SheetId, Slot>,
    /// A run's sheets stay shown while held. A list: a late release never frees a newer hold.
    held: Vec<SheetId>,
}

impl Shelf {
    fn entry(&self, game: &GameId, engine: &EngineId) -> Option<&Entry> {
        self.games.get(game)?.engines.get(engine)
    }

    fn entry_mut(&mut self, game: &GameId, engine: &EngineId) -> &mut Entry {
        self.games.entry(game.clone()).or_default().engines.entry(engine.clone()).or_default()
    }

    /// Shows `engine` for `game` (`None`: none). Whether it changed.
    pub fn select(&mut self, game: &GameId, engine: Option<EngineId>) -> bool {
        if engine.is_none() && !self.games.contains_key(game) {
            return false;
        }
        let rows = self.games.entry(game.clone()).or_default();
        std::mem::replace(&mut rows.selected, engine) != rows.selected
    }

    pub fn selected(&self, game: &GameId) -> Option<&EngineId> {
        self.games.get(game)?.selected.as_ref()
    }

    /// Whether `game` shows `engine`'s copy.
    pub fn shows(&self, game: &GameId, engine: &EngineId) -> bool {
        self.selected(game) == Some(engine)
    }

    /// The engines `game` has a slot in.
    pub fn engines_of(&self, game: &GameId) -> Vec<EngineId> {
        self.games.get(game).map_or_else(Vec::new, |rows| rows.engines.keys().cloned().collect())
    }

    /// The selected engine's load.
    pub fn get(&self, game: &GameId) -> Option<&Load<Sheet>> {
        self.entry(game, self.selected(game)?)?.shown.as_ref()
    }

    /// The selected engine's copy.
    pub fn sheet(&self, game: &GameId) -> Option<&Sheet> {
        self.get(game)?.ready()
    }

    pub fn sheet_mut(&mut self, game: &GameId) -> Option<&mut Sheet> {
        let rows = self.games.get_mut(game)?;
        rows.engines.get_mut(rows.selected.as_ref()?)?.shown.as_mut()?.ready_mut()
    }

    /// The copy `id` names, shown or waiting, whichever engine shows.
    pub fn exact(&self, id: SheetId) -> Option<&Sheet> {
        let (game, engine) = self.at.get(&id)?;
        let entry = self.entry(game, engine)?;
        entry.ready().into_iter().chain(&entry.waiting).find(|sheet| sheet.id == id)
    }

    /// The copy `id` names, to change, and the game it is of.
    pub fn exact_mut(&mut self, id: SheetId) -> Option<(GameId, &mut Sheet)> {
        let (game, engine) = self.at.get(&id)?;
        let sheet = self.games.get_mut(game)?.engines.get_mut(engine)?.copies_mut().find(|sheet| sheet.id == id)?;
        Some((game.clone(), sheet))
    }

    /// The game a copy is of.
    pub fn game_of(&self, id: SheetId) -> Option<&GameId> {
        self.at.get(&id).map(|(game, _)| game)
    }

    fn all_mut(&mut self) -> impl Iterator<Item = &mut Sheet> {
        self.games.values_mut().flat_map(|rows| rows.engines.values_mut()).flat_map(Entry::copies_mut)
    }

    /// Every copy of `trainer`, shown or waiting, takes `profile`'s pins and folds.
    pub fn restore(&mut self, trainer: &Ref, profile: &TrainerProfile) {
        for sheet in self.all_mut().filter(|sheet| sheet.trainer == *trainer) {
            sheet.restore(profile);
        }
    }

    /// Every copy of `trainer`, shown or waiting, takes its keys; the games whose selected copy it reached.
    pub fn rebind(&mut self, trainer: &Ref, keys: impl Fn(&Sheet) -> Keys) -> Vec<GameId> {
        for sheet in self.all_mut().filter(|sheet| sheet.trainer == *trainer) {
            sheet.lay(keys(sheet));
        }
        self.games.keys().filter(|game| self.sheet(game).is_some_and(|sheet| sheet.trainer == *trainer)).cloned().collect()
    }

    /// The copies in play: each game's selected one, and the others a run holds.
    pub fn sheets(&self) -> impl Iterator<Item = &Sheet> {
        let shown = self
            .games
            .values()
            .flat_map(|rows| rows.engines.iter().map(move |(engine, entry)| (rows.selected.as_ref() == Some(engine), entry)));
        shown.filter_map(|(selected, entry)| entry.ready().filter(|sheet| selected || self.held.contains(&sheet.id)))
    }

    /// The newest copy's trainer in the slot, waiting or shown.
    pub fn trainer(&self, game: &GameId, engine: &EngineId) -> Option<&Ref> {
        self.newest(game, engine).map(|sheet| &sheet.trainer)
    }

    /// The newest copy in the slot, waiting or shown, is of `stamp` and needs no refresh.
    pub fn is_current(&self, game: &GameId, engine: &EngineId, stamp: &Stamp) -> bool {
        self.newest(game, engine).is_some_and(|sheet| !sheet.stale && sheet.stamp == *stamp)
    }

    /// The copy waiting for a run to end, else the one shown.
    fn newest(&self, game: &GameId, engine: &EngineId) -> Option<&Sheet> {
        let entry = self.entry(game, engine)?;
        entry.waiting.as_ref().or_else(|| entry.ready())
    }

    fn shown_held(&self, game: &GameId, engine: &EngineId) -> bool {
        self.entry(game, engine).and_then(Entry::ready).is_some_and(|sheet| self.held.contains(&sheet.id))
    }

    /// Shows `sheet` in its slot unless a run holds the shown one: it then waits. `true` when shown.
    pub fn put(&mut self, game: &GameId, engine: &EngineId, sheet: Sheet) -> bool {
        let (id, held) = (sheet.id, self.shown_held(game, engine));
        let entry = self.entry_mut(game, engine);
        let mut gone: Vec<Sheet> = entry.waiting.take().into_iter().collect();
        if held {
            entry.waiting = Some(sheet);
        } else if let Some(Load::Ready(old)) = entry.shown.replace(Load::Ready(sheet)) {
            gone.push(old);
        }
        for old in gone {
            self.at.remove(&old.id);
        }
        self.at.insert(id, (game.clone(), engine.clone()));
        !held
    }

    /// No copy on disk: the first download runs.
    pub fn pending(&mut self, game: &GameId, engine: &EngineId) {
        self.entry_mut(game, engine).shown.get_or_insert(Load::Pending);
    }

    /// A stale copy still beats an error, and the next open asks again.
    pub fn failed(&mut self, game: &GameId, engine: &EngineId, error: Failure) {
        let entry = self.entry_mut(game, engine);
        if let Some(sheet) = &mut entry.waiting {
            sheet.stale = true;
        }
        match entry.shown.as_mut().and_then(Load::ready_mut) {
            Some(sheet) => sheet.stale = true,
            None => entry.shown = Some(Load::Failed(error)),
        }
    }

    /// The copies of `slot`, or of every slot, ask their source again at their next open: the content language changed.
    pub fn outdate(&mut self, slot: Option<(&GameId, &EngineId)>) {
        for (game, rows) in &mut self.games {
            for (engine, entry) in &mut rows.engines {
                if slot.is_none_or(|(only_game, only_engine)| only_game == game && only_engine == engine) {
                    entry.copies_mut().for_each(|sheet| sheet.stale = true);
                }
            }
        }
    }

    /// Another trainer is in use in the slot: its copies go, but a run's held one stays. Whether a shown one went.
    pub fn forget(&mut self, game: &GameId, engine: &EngineId) -> bool {
        let keep = self.shown_held(game, engine);
        let Some(entry) = self.games.get_mut(game).and_then(|rows| rows.engines.get_mut(engine)) else { return false };
        if let Some(sheet) = entry.waiting.take() {
            self.at.remove(&sheet.id);
        }
        let Some(shown) = entry.shown.take_if(|_| !keep) else { return false };
        if let Load::Ready(sheet) = shown {
            self.at.remove(&sheet.id);
        }
        true
    }

    pub fn games(&self) -> Vec<GameId> {
        self.games.keys().cloned().collect()
    }

    pub fn is_held(&self, id: SheetId) -> bool {
        self.held.contains(&id)
    }

    pub fn hold(&mut self, id: SheetId) {
        self.held.push(id);
    }

    /// One hold less. With none left on the slot's shown copy, the waiting one shows, with the pins and folds set while
    /// it waited: its slot.
    pub fn release(&mut self, id: SheetId, profiles: &Profiles) -> Option<Slot> {
        if let Some(at) = self.held.iter().position(|held| *held == id) {
            self.held.swap_remove(at);
        }
        let (game, engine) = self.at.get(&id)?.clone();
        if self.shown_held(&game, &engine) {
            return None;
        }
        let entry = self.games.get_mut(&game)?.engines.get_mut(&engine)?;
        let mut sheet = entry.waiting.take()?;
        sheet.restore(profiles.trainer(&sheet.trainer));
        if let Some(Load::Ready(old)) = entry.shown.replace(Load::Ready(sheet)) {
            self.at.remove(&old.id);
        }
        Some((game, engine))
    }

    /// The sources changed or the caches were cleared: every copy goes but a run's held one. The slots whose shown copy
    /// went.
    pub fn drop_unheld(&mut self) -> Vec<Slot> {
        let mut slots: Vec<Slot> =
            self.games.iter().flat_map(|(game, rows)| rows.engines.keys().map(|engine| (game.clone(), engine.clone()))).collect();
        slots.retain(|(game, engine)| self.forget(game, engine));
        for rows in self.games.values_mut() {
            rows.engines.retain(|_, entry| entry.shown.is_some());
        }
        slots
    }
}
