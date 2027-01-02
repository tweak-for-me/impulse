use std::collections::{BTreeMap, HashMap, HashSet};

use anyhow::{Result, ensure};
use model::{EngineId, Imported, Ref};
use serde::{Deserialize, Serialize};

use super::Selections;
use crate::{
    library::{GameId, Holds, tables::TableIndex},
    storage::stamp,
};

pub type GroupId = u64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableGroup {
    pub name: String,
    pub game: Option<GameId>,
    #[serde(default)]
    pub folded: bool,
}

/// Placement only. Game membership and the current table always come from the game's slots.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableGroups {
    last: GroupId,
    groups: BTreeMap<GroupId, TableGroup>,
    pub(super) members: BTreeMap<String, GroupId>,
    pub no_group_folded: bool,
}

impl TableGroups {
    pub(super) fn empty(&self) -> bool {
        self.last == 0 && self.groups.is_empty() && !self.no_group_folded
    }

    pub fn iter(&self) -> impl Iterator<Item = (GroupId, &TableGroup)> {
        self.groups.iter().map(|(&id, group)| (id, group))
    }

    pub fn get(&self, id: GroupId) -> Option<&TableGroup> {
        self.groups.get(&id)
    }

    pub fn of(&self, table: &Ref) -> Option<GroupId> {
        self.members.get(&table.to_string()).copied().filter(|id| self.groups.contains_key(id))
    }

    pub fn for_game(&self, game: &GameId) -> Option<GroupId> {
        self.iter().find(|(_, group)| group.game.as_ref() == Some(game)).map(|(id, _)| id)
    }

    /// Every game's group at once, for a look through the whole library.
    pub fn by_game(&self) -> HashMap<&GameId, GroupId> {
        self.iter().filter_map(|(id, group)| Some((group.game.as_ref()?, id))).collect()
    }

    pub(super) fn games(&self) -> impl Iterator<Item = &GameId> {
        self.groups.values().filter_map(|group| group.game.as_ref())
    }

    pub(super) fn relocate(&mut self, from: &GameId, to: GameId) {
        if let Some(id) = self.for_game(from) {
            let game = self.for_game(&to).is_none().then_some(to);
            self.groups.get_mut(&id).unwrap().game = game;
        }
    }

    pub(super) fn join(&mut self, game: &GameId, names: String) {
        if let Some(id) = self.for_game(game) {
            self.members.entry(names).or_insert(id);
        }
    }

    pub(super) fn detach(&mut self, game: &GameId, names: &str) -> Option<GroupId> {
        let id = self.for_game(game)?;
        (self.members.get(names) == Some(&id)).then(|| self.members.remove(names)).flatten()
    }
}

fn label(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(!name.is_empty() && name.chars().count() <= 255 && !name.chars().any(char::is_control), "invalid group name");
    Ok(name.into())
}

impl Selections {
    pub fn groups(&self) -> &TableGroups {
        &self.0.groups
    }

    /// The tables of `game` in no group, kept choices and other editions too: some may be missing files or private
    /// plugin choices.
    fn loose(&self, game: &GameId, engine: &EngineId) -> HashSet<&String> {
        let selection = self.0.games.get(game).into_iter();
        selection
            .flat_map(|selection| selection.slots())
            .flat_map(|(_, slot)| slot.choices.get(engine.as_str()).into_iter().chain(slot.kept.get(engine.as_str()).into_iter().flatten()))
            .filter(|name| !self.0.groups.members.contains_key(*name))
            .collect()
    }

    /// How many tables a new group of `game` would take in.
    pub fn to_group(&self, game: &GameId, engine: &EngineId, tables: &TableIndex) -> usize {
        let names = self.loose(game, engine).into_iter();
        names.filter(|name| Ref::parse(name).is_some_and(|id| tables.get(&id).is_some())).count()
    }

    pub fn ungrouped(&self, game: &GameId, engine: &EngineId, imports: &[Imported]) -> Vec<Ref> {
        let mut names = self.loose(game, engine);
        imports
            .iter()
            .filter(|t| t.asset.is_none() && t.offer.engine == *engine && names.remove(&t.offer.id.to_string()))
            .map(|t| t.offer.id.clone())
            .collect()
    }

    pub fn new_group(&mut self, name: &str, game: Option<&GameId>, engine: &EngineId, imports: &[Imported]) -> Result<GroupId> {
        let name = label(name)?;
        ensure!(game.is_none_or(|game| self.groups().for_game(game).is_none()), "the game already has a group");
        let tables = game.map(|game| self.ungrouped(game, engine, imports)).unwrap_or_default();
        self.try_update(|file| {
            let groups = &mut file.groups;
            let id = stamp(groups.last);
            groups.last = id;
            groups.groups.insert(id, TableGroup { name, game: game.cloned(), folded: false });
            groups.members.extend(tables.into_iter().map(|table| (table.to_string(), id)));
            id
        })
    }

    pub fn rename_group(&mut self, id: GroupId, name: &str) -> Result<()> {
        let name = label(name)?;
        ensure!(self.groups().get(id).is_some(), "no such group");
        self.try_update(|file| file.groups.groups.get_mut(&id).unwrap().name = name)
    }

    pub fn fold(&mut self, id: Option<GroupId>, folded: bool) -> Result<()> {
        ensure!(id.is_none_or(|id| self.groups().get(id).is_some()), "no such group");
        self.try_update(|file| match id {
            None => file.groups.no_group_folded = folded,
            Some(id) => file.groups.groups.get_mut(&id).unwrap().folded = folded,
        })
    }

    /// Like ungrouping then grouping for another game, without losing the folder or old game links.
    pub fn group_game(&mut self, id: GroupId, game: Option<&GameId>, engine: &EngineId, imports: &[Imported], holds: &Holds) -> Result<()> {
        ensure!(self.groups().get(id).is_some(), "no such group");
        let mut take = Vec::new();
        let mut add = Vec::new();
        if let Some(game) = game {
            ensure!(self.groups().for_game(game).is_none_or(|other| other == id), "the game already has a group");
            ensure!(!holds.holds_engine(game, engine), "stop the running trainer first");
            take = self.ungrouped(game, engine, imports);
            add = imports.iter().filter(|t| t.asset.is_none() && self.groups().of(&t.offer.id) == Some(id)).collect();
            ensure!(add.len() == self.groups().members.values().filter(|&&group| group == id).count(), "the group's tables changed");
            ensure!(add.iter().all(|table| table.offer.engine == *engine), "the tables use another engine");
        }
        self.try_update(|file| {
            file.groups.groups.get_mut(&id).unwrap().game = game.cloned();
            file.groups.members.extend(take.into_iter().map(|table| (table.to_string(), id)));
            if let Some(game) = game {
                file.join(game, &add, false);
            }
        })
    }

    pub fn ungroup(&mut self, id: GroupId) -> Result<()> {
        self.try_update(|file| {
            file.groups.groups.remove(&id);
            file.groups.members.retain(|_, group| *group != id);
        })
    }
}
