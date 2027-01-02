//! The game list: every installed game with what the app shows about it.

mod batch;
mod choice;
mod edition;
mod executable;
mod find;
mod game;
mod holds;
mod id;
mod land;
mod rows;
pub mod sources;
pub mod tables;
#[cfg(test)]
mod tests;
pub mod titles;

use std::{cmp::Ordering, collections::HashMap, path::Path, sync::Arc};

use launchers::Found;
use model::{EngineId, Imported, Ref};

pub use batch::{DeleteEnd, ImportEnd, ImportInto};
pub use choice::{Choice, Chosen, GroupId, Removed, Selections, Tab, TableAction, TableChanges, TableGroup, TableGroups, TableUndo};
pub use edition::Edition;
use edition::known_by;
pub use find::Find;
pub(crate) use game::store_of;
use game::title;
pub use game::{Game, Release, Stamp, Support, release_of};
pub use holds::{Hold, Holds};
pub use id::GameId;
pub use land::Landing;
pub use launchers::{Store, store_icon};
pub use rows::{Installs, Picked, PickedSnapshot, browse, kept, scan};
pub use titles::Links;

pub struct Library {
    games: Vec<Arc<Game>>,
    /// The source's games the list was made of: where a game may take another record's trainer from.
    pub catalog: Arc<Vec<model::Game>>,
    /// Row order is fixed for the life of a list; removing an install makes a new list.
    by_id: HashMap<GameId, usize>,
    /// Each record its rows hold, to the row it shows in (`row_of`).
    by_record: HashMap<Ref, GameId>,
    /// Picks kept by an older key, with the row each went to: `Picked::moved` follows.
    picks_moved: HashMap<GameId, rows::Relocation>,
    /// Moved installs and old keys of installs split into playable titles.
    installs_moved: Vec<(GameId, GameId)>,
}

pub enum Forgotten {
    Missing,
    Switched,
    Removed(Library),
}

impl Library {
    fn new(games: Vec<Arc<Game>>, catalog: Arc<Vec<model::Game>>) -> Self {
        let mut by_id = HashMap::with_capacity(games.len());
        for (at, game) in games.iter().enumerate() {
            by_id.entry(game.id.clone()).or_insert(at);
        }
        let mut list = Self { games, catalog, by_id, by_record: HashMap::new(), picks_moved: HashMap::new(), installs_moved: Vec::new() };
        list.index();
        list
    }

    /// Indexes each record's row again: a pick may add or take one.
    fn index(&mut self) {
        self.by_record.clear();
        for (record, at) in rows::bindings(self.games.iter().map(Arc::as_ref)) {
            self.by_record.entry(record.clone()).or_insert_with(|| self.games[at].id.clone());
        }
    }

    /// The row showing the record, else one holding it, else the row that took its pick.
    pub fn row_of(&self, record: &Ref) -> Option<&GameId> {
        self.by_record.get(record).or_else(|| {
            if self.picks_moved.is_empty() {
                return None;
            };
            self.picks_moved.get(&GameId::record(record))?.row.as_ref()
        })
    }

    /// State follows a relocated pick even when another row also shows its record.
    pub fn moved_to(&self, id: &GameId) -> Option<&GameId> {
        if let Some(pick) = self.picks_moved.get(id) {
            return pick.row.as_ref();
        }
        self.installs_moved.iter().find(|(from, _)| from == id).map(|(_, to)| to).or_else(|| self.by_record.get(&id.as_record()?))
    }

    pub fn games(&self) -> &[Arc<Game>] {
        &self.games
    }

    pub fn game(&self, id: &GameId) -> Option<&Arc<Game>> {
        self.games.get(*self.by_id.get(id)?)
    }

    /// Whether the row `id` is of `record`'s title.
    pub fn lists(&self, id: &GameId, record: &model::Game) -> bool {
        self.game(id).and_then(|game| game.record.as_deref()).is_some_and(|own| title(own) == title(record))
    }

    /// Whether `exe`, listed as `id`, is what one of `owners` is known by, and not its row's title: older builds could
    /// keep it as another game's.
    pub fn mistaken(&self, id: &GameId, exe: &Path, owners: &[&model::Game]) -> bool {
        let Some(own) = self.game(id).and_then(|game| game.record.as_deref()) else { return false };
        let mut known = owners.iter().filter(|owner| known_by(owner, exe)).peekable();
        known.peek().is_some() && !known_by(own, exe) && known.all(|owner| title(owner) != title(own))
    }

    fn game_mut(&mut self, id: &GameId) -> Option<&mut Game> {
        self.games.get_mut(*self.by_id.get(id)?).map(Arc::make_mut)
    }

    /// Uses the game's other install and keeps the choice in `picked`.
    pub fn switch(&mut self, id: &GameId, picked: &mut Picked) -> bool {
        let Some(game) = self.game_mut(id) else { return false };
        game.switch();
        let used = game.install.as_ref().is_some_and(|found| found.install.origin.is_picked());
        picked.set_used(picked.key(id, &self.picks_moved), used);
        true
    }

    /// Uses `install`, an executable the user picked, as the game's active source and keeps it in `picked`; the edition
    /// it runs is picked with it.
    pub fn pick(&mut self, id: &GameId, install: Found, picked: &mut Picked, selections: &mut Selections) {
        picked.keep(picked.key(id, &self.picks_moved), &install);
        let catalog = self.catalog.clone();
        if let Some(game) = self.game_mut(id) {
            let was = game.edition_used();
            game.other = [game.install.take(), game.other.take()].into_iter().flatten().find(|found| !found.install.origin.is_picked());
            game.install = Some(install);
            game.tell_apart(|id| catalog.iter().find(|record| record.id == *id));
            game.picked = None;
            game.judge();
            if let Some(edition) = game.edition_started() {
                selections.use_edition(id, was.as_deref().unwrap_or(&edition), &edition);
            }
            self.index();
        }
    }

    /// Forgets the game's picked executable in `picked` and updates the list.
    pub fn forget(&mut self, id: &GameId, picked: &mut Picked) -> Forgotten {
        picked.forget(picked.key(id, &self.picks_moved));
        let Some(game) = self.game_mut(id) else { return Forgotten::Missing };
        if game.unpick() {
            self.index();
            return Forgotten::Switched;
        }
        let games = self.games.iter().filter(|game| game.id != *id).cloned().collect();
        Forgotten::Removed(Self::new(games, self.catalog.clone()))
    }

    /// Gives each game the engine and trainer `selections` chose of the engines `on`, an older build's link taking its
    /// engine once its trainer is listed. Returns games whose selected engine or trainer stamp changed.
    pub fn select(&mut self, selections: &mut Selections, imports: &[Imported], on: &[EngineId]) -> Vec<GameId> {
        selections.resolve(&self.catalog, imports);
        let (mut read, mut shown) = (Vec::new(), false);
        for game in &mut self.games {
            if let Some(picked) = selections.edition(&game.id).filter(|picked| game.picked.as_deref() != Some(picked)) {
                let game = Arc::make_mut(game);
                let (was, record) = (game.stamp.clone(), game.record_id().cloned());
                game.use_edition(picked);
                shown |= game.record_id() != record.as_ref();
                if game.stamp != was {
                    read.push(game.id.clone());
                }
            }
        }
        // `row_of` finds a record's row by the one shown first.
        if shown {
            self.index();
        }
        let changed = self.relink(|game| selections.chosen(&game.id, game.edition().as_deref()), imports, on);
        read.retain(|id| !changed.contains(id));
        [changed, read].concat()
    }

    /// Gives each game what `chosen` names (`choice::resolve`).
    fn relink(&mut self, chosen: impl Fn(&Game) -> Chosen, imports: &[Imported], on: &[EngineId]) -> Vec<GameId> {
        let selections: Vec<_> = self.games.iter().map(|game| chosen(game)).collect();
        let ids = selections.iter().flat_map(|selection| &selection.engines).flat_map(|(_, current, kept)| current.iter().chain(kept));
        let find = choice::lookup(&self.catalog, imports, ids);
        let mut changed = Vec::new();
        for (game, mut selection) in self.games.iter_mut().zip(selections) {
            let process = selection.process.take();
            if process.as_deref() != game.process.as_deref() {
                Arc::make_mut(game).process = process.map(Into::into);
            }
            let (engine, tabs) = choice::resolve(game, selection, on, &find);
            if (&engine, &tabs) != (&game.engine, &game.tabs) {
                let game = Arc::make_mut(game);
                let switched = game.engine != engine;
                let was = game.stamp.clone();
                (game.engine, game.tabs) = (engine, tabs);
                game.judge();
                if switched || game.stamp != was {
                    changed.push(game.id.clone());
                }
            }
        }
        changed
    }

    /// The games that keep `trainer` (`Choice::names`), in use or not.
    pub fn keeping<'a>(&'a self, trainer: &'a Ref) -> impl Iterator<Item = &'a Arc<Game>> {
        self.games.iter().filter(move |game| game.trainer_ids().any(|id| id == trainer))
    }

    /// `keeping` for many trainers in one pass, in library order.
    pub fn keeping_many<'a>(&'a self, trainers: impl IntoIterator<Item = &'a Ref>) -> HashMap<&'a Ref, Vec<&'a Game>> {
        let mut groups: HashMap<_, Vec<&Game>> = trainers.into_iter().map(|id| (id, Vec::new())).collect();
        for game in &self.games {
            for id in game.trainer_ids() {
                if let Some(group) = groups.get_mut(id)
                    && group.last().is_none_or(|last| !std::ptr::eq(*last, game.as_ref()))
                {
                    group.push(game);
                }
            }
        }
        groups
    }

    /// The catalog's records with a trainer, by index, in the trainer picker's order: `game`'s own first, then its
    /// title's, then the other editions of its install, then the likest to its name.
    pub fn trainer_records(&self, game: &Game) -> Vec<usize> {
        let with: Vec<usize> = (0..self.catalog.len()).filter(|&at| self.catalog[at].trainer.is_some()).collect();
        let mut order: Vec<usize> =
            titles::likeness(&game.name, with.iter().map(|&at| self.catalog[at].name.as_str())).into_iter().map(|at| with[at]).collect();
        let ids = game.launcher_ids();
        let same = |record: &model::Game| ids.clone().any(|(own, id)| launchers::same_install(record, own, id));
        let group = |record: &model::Game| {
            if game.record.as_deref().is_some_and(|own| title(own) == title(record)) {
                0
            } else if same(record) || game.matches().any(|matched| matched.record == record.id) {
                1
            } else {
                2
            }
        };
        order.sort_by_key(|&at| (group(&self.catalog[at]), game.record_id() != Some(&self.catalog[at].id)));
        order
    }
}

/// Lower-case display names in list order, ignoring search aliases and a leading "the".
pub fn by_name(a: &str, b: &str) -> Ordering {
    let a = a.split('\n').next().unwrap_or_default();
    let b = b.split('\n').next().unwrap_or_default();
    let (x, y) = (a.strip_prefix("the ").unwrap_or(a), b.strip_prefix("the ").unwrap_or(b));
    x.cmp(y).then(a.cmp(b))
}
