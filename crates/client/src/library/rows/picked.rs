//! `picked.json`: the executable the user picked per game, and whether it is used over the launcher's install.

use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
};

use launchers::Found;
use model::{Origin, Ref};
use serde::{Deserialize, Serialize};

use crate::{
    library::GameId,
    storage::{BEFORE_MOVES, Paths, Stored},
};

#[derive(Clone, Serialize, Deserialize)]
struct Exe {
    path: PathBuf,
    used: bool,
    /// The source's game it was picked as; a key an older build wrote is that record itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    record: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Games {
    games: BTreeMap<GameId, Exe>,
}

pub struct Picked {
    by_game: Stored<Games>,
    /// Grows with each change: a scan of an older one is stale.
    version: u64,
}

/// Read-only `Picked` for background scans.
#[derive(Clone)]
pub struct PickedSnapshot {
    games: BTreeMap<GameId, Exe>,
}

/// A pick's install, under the id it is kept by.
pub(in crate::library) struct Pick {
    pub key: GameId,
    /// Also known when the file is missing.
    pub record: Option<Ref>,
    /// `None` once its file is gone: it still holds its key.
    pub found: Option<Found>,
    pub used: bool,
}

impl Pick {
    /// A shared row may have read the file as a different release.
    pub(super) fn rebind(&mut self, record: &model::Game, all: &[model::Game]) {
        if self.record.as_ref() != Some(&record.id) {
            if let Some(Origin::Picked(exe)) = self.found.as_ref().map(|found| &found.install.origin) {
                self.found = launchers::install(Some(record), all, exe);
            }
            self.record = Some(record.id.clone());
        }
    }
}

/// A missing pick with no available row defers migration of the rest of its state too.
pub(in crate::library) struct Relocation {
    pub row: Option<GameId>,
    pub record: Option<Ref>,
}

impl Picked {
    pub fn load(paths: &Paths) -> Self {
        Self { by_game: Stored::load(paths.picked()), version: 0 }
    }

    pub fn snapshot(&self) -> PickedSnapshot {
        PickedSnapshot { games: self.by_game.games.clone() }
    }

    /// Until a live scan commits a cached row's move, source edits still address the old key.
    pub(in crate::library) fn key<'a>(&self, id: &'a GameId, moves: &'a HashMap<GameId, Relocation>) -> &'a GameId {
        if !self.by_game.games.contains_key(id)
            && let Some((from, _)) =
                moves.iter().find(|(from, pick)| pick.row.as_ref() == Some(id) && self.by_game.games.contains_key(*from))
        {
            return from;
        }
        id
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// `path` as `game`'s, the source's game `record` (none: the one it was kept with, if any), used at once.
    pub fn set(&mut self, game: &GameId, path: PathBuf, record: Option<&Ref>) {
        self.version += 1;
        self.by_game.edit(|by_game| {
            let kept = by_game.games.remove(game).and_then(|exe| exe.record);
            let exe = Exe { path, used: true, record: record.map(Ref::to_string).or(kept) };
            by_game.games.insert(game.clone(), exe);
        });
    }

    /// A picked executable's install as `game`'s, the record it was read as, used at once.
    pub fn keep(&mut self, game: &GameId, found: &Found) {
        if let Origin::Picked(path) = &found.install.origin {
            self.set(game, path.clone(), found.matches.first().map(|matched| &matched.record));
        }
    }

    pub fn forget(&mut self, game: &GameId) {
        if self.by_game.games.contains_key(game) {
            self.version += 1;
            self.by_game.edit(|by_game| by_game.games.remove(game));
        }
    }

    pub(crate) fn set_used(&mut self, game: &GameId, used: bool) {
        if self.by_game.games.contains_key(game) {
            self.version += 1;
            self.by_game.edit(|by_game| {
                if let Some(exe) = by_game.games.get_mut(game) {
                    exe.used = used;
                }
            });
        }
    }

    /// Takes each pick of a list's `Library::picks_moved` from its old key to its row's; a key changed since stays. A
    /// new version: a scan of the old keys may place them elsewhere (the last scan's list, then a new one).
    pub(super) fn moved(&mut self, moves: &HashMap<GameId, Relocation>) {
        let games = &self.by_game.games;
        let placed = moves.iter().filter_map(|(from, pick)| Some((from, pick.row.as_ref()?, &pick.record)));
        if !placed.clone().any(|(from, to, _)| games.contains_key(from) && !games.contains_key(to)) {
            return;
        }
        self.version += 1;
        self.by_game.keep_copy(BEFORE_MOVES);
        self.by_game.edit(|by_game| {
            for (from, to, record) in placed {
                if !by_game.games.contains_key(to)
                    && let Some(mut exe) = by_game.games.remove(from)
                {
                    exe.record = record.as_ref().map(Ref::to_string).or(exe.record);
                    by_game.games.insert(to.clone(), exe);
                }
            }
        });
    }
}

impl PickedSnapshot {
    #[cfg(test)]
    pub(in crate::library) fn used(&self, game: &GameId) -> Option<bool> {
        self.games.get(game).map(|exe| exe.used)
    }

    /// Each pick, as an install where its file is there, read as its record while the catalog has it (blocking: file
    /// reads per pick).
    pub(in crate::library) fn installs(&self, all: &[model::Game]) -> Vec<Pick> {
        let by_id: HashMap<&Ref, &model::Game> = all.iter().map(|game| (&game.id, game)).collect();
        let pick = |(key, exe): (&GameId, &Exe)| {
            let record = exe.record.as_deref().map_or_else(|| key.as_record(), Ref::parse);
            let found = launchers::install(record.as_ref().and_then(|record| by_id.get(record).copied()), all, &exe.path);
            Pick { key: key.clone(), record, found, used: exe.used }
        };
        self.games.iter().map(pick).collect()
    }
}
