use std::collections::{BTreeMap, HashSet};

use anyhow::{Result, ensure};
use model::{EngineId, Imported, Ref};

use super::{File, GroupId, Selection, Selections};
use crate::library::{Choice, GameId, Holds};

#[derive(Clone)]
pub enum TableAction {
    Move(Option<GroupId>),
    /// Share without taking the table out of another group. The first pick becomes current.
    Use(GameId),
    Remove(GameId),
}

pub struct TableChanges {
    pub done: Vec<Ref>,
    pub running: Vec<Ref>,
    pub undo: Option<TableUndo>,
}

/// A later edit of the same game or placement makes this undo stale.
pub struct TableUndo {
    engine: EngineId,
    games: BTreeMap<GameId, (Option<Selection>, Option<Selection>)>,
    places: Vec<(String, Option<GroupId>, Option<GroupId>)>,
    owners: BTreeMap<GroupId, Option<GameId>>,
    restore: HashSet<Ref>,
}

impl File {
    /// The current slot is the game's, even when another edition also offers the same table.
    pub(super) fn join(&mut self, game: &GameId, tables: &[&Imported], use_first: bool) {
        let Some(first) = tables.first() else { return };
        let engine = first.offer.engine.as_str();
        let selection = self.games.entry(game.clone()).or_default();
        let edition = selection.edition.clone();
        let slot = selection.slot_mut(edition.as_deref());
        if use_first || !slot.choices.contains_key(engine) {
            slot.take(&Choice::imported(first));
        }
        if use_first {
            selection.active = Some(engine.into());
        }
        let mut seen: HashSet<_> = selection
            .slots()
            .flat_map(|(_, slot)| slot.choices.get(engine).into_iter().chain(slot.kept.get(engine).into_iter().flatten()).cloned())
            .collect();
        let slot = selection.slot_mut(edition.as_deref());
        let new = tables.iter().map(|t| t.offer.id.to_string()).filter(|name| seen.insert(name.clone())).collect::<Vec<_>>();
        if !new.is_empty() {
            slot.kept.entry(engine.into()).or_default().splice(0..0, new);
        }
    }

    fn unlink(&mut self, game: &GameId, engine: &str, names: &HashSet<String>) {
        let Some(selection) = self.games.get_mut(game) else { return };
        for (_, slot) in selection.slots_mut() {
            slot.remove_many(engine, names);
        }
        if !selection.tidied() {
            self.games.remove(game);
        }
    }
}

impl Selections {
    /// A single atomic edit for all the permitted picks, in pick order. Blocking.
    pub fn change_tables(&mut self, action: TableAction, tables: &[&Imported], holds: &Holds) -> Result<TableChanges> {
        let mut result = TableChanges { done: Vec::new(), running: Vec::new(), undo: None };
        let Some(first) = tables.first() else { return Ok(result) };
        let engine = &first.offer.engine;
        let groups = self.groups();
        let (target, add) = match &action {
            TableAction::Move(Some(id)) => (Some(*id), groups.get(*id).ok_or_else(|| anyhow::anyhow!("no such group"))?.game.as_ref()),
            TableAction::Use(game) => (groups.for_game(game), Some(game)),
            _ => (None, None),
        };
        let mut seen = HashSet::new();
        let mut take = Vec::new();
        let mut remove = BTreeMap::<GameId, HashSet<String>>::new();
        let mut undo = TableUndo {
            engine: engine.clone(),
            games: BTreeMap::new(),
            places: Vec::new(),
            owners: BTreeMap::new(),
            restore: HashSet::new(),
        };
        for &table in tables {
            ensure!(&table.offer.engine == engine, "the tables use different engines");
            let id = &table.offer.id;
            if !seen.insert(id) {
                continue;
            }
            let old = groups.of(id);
            let owner = old.and_then(|id| groups.get(id)?.game.as_ref());
            let (new, off) = match &action {
                TableAction::Move(_) if table.asset.is_some() => anyhow::bail!("a plugin table cannot be moved"),
                TableAction::Move(_) if old == target => continue,
                TableAction::Move(_) => (target, owner),
                TableAction::Use(_) if table.asset.is_some() => (old, None),
                TableAction::Use(_) => (old.or(target), None),
                TableAction::Remove(game) => (old.filter(|_| owner != Some(game)), Some(game)),
            };
            if off.into_iter().chain(add).any(|game| holds.holds_engine(game, engine)) {
                result.running.push(id.clone());
                continue;
            }
            if off.is_some() || old.is_some() && new.is_none() {
                undo.restore.insert(id.clone());
            }
            if let Some(game) = off {
                remove.entry(game.clone()).or_default().insert(id.to_string());
            }
            if old != new {
                undo.places.push((id.to_string(), old, new));
            }
            for id in old.into_iter().chain(new) {
                undo.owners.entry(id).or_insert_with(|| groups.get(id).unwrap().game.clone());
            }
            take.push(table);
            result.done.push(id.clone());
        }
        if take.is_empty() {
            return Ok(result);
        }
        let add = add.cloned();
        self.try_update(|file| {
            for game in remove.keys().chain(&add) {
                undo.games.insert(game.clone(), (file.games.get(game).cloned(), None));
            }
            for (name, _, new) in &undo.places {
                file.place(name, *new);
            }
            for (game, names) in remove {
                file.unlink(&game, engine.as_str(), &names);
            }
            if let Some(game) = &add {
                file.join(game, &take, matches!(action, TableAction::Use(_)));
            }
            for (game, (_, after)) in &mut undo.games {
                *after = file.games.get(game).cloned();
            }
        })?;
        result.undo = Some(undo);
        Ok(result)
    }

    /// Use the current import snapshot: a table taken off its last game may since have been deleted.
    pub fn undo_tables(&mut self, mut undo: TableUndo, imports: &[Imported], holds: &Holds) -> Result<()> {
        for table in imports {
            if undo.restore.is_empty() {
                break;
            }
            undo.restore.remove(&table.offer.id);
        }
        ensure!(undo.restore.is_empty(), "a table was deleted");
        for (game, (_, after)) in &undo.games {
            ensure!(!holds.holds_engine(game, &undo.engine), "stop the running trainer first");
            ensure!(self.0.games.get(game) == after.as_ref(), "the game's tables changed");
        }
        for (id, owner) in undo.owners {
            ensure!(self.groups().get(id).is_some_and(|g| g.game == owner), "the group changed");
        }
        for (name, _, now) in &undo.places {
            ensure!(self.groups().members.get(name) == now.as_ref(), "the table moved again");
        }
        self.try_update(|file| {
            for (name, old, _) in undo.places {
                file.place(&name, old);
            }
            for (game, (before, _)) in undo.games {
                if let Some(selection) = before {
                    file.games.insert(game, selection);
                } else {
                    file.games.remove(&game);
                }
            }
        })
    }
}

impl File {
    fn place(&mut self, name: &str, group: Option<GroupId>) {
        if let Some(id) = group {
            self.groups.members.insert(name.into(), id);
        } else {
            self.groups.members.remove(name);
        }
    }
}
