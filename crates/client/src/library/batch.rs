use model::{Failure, FailureKind, Imported, Offer, Ref};

use super::{GameId, GroupId, Holds, Selections, TableAction, TableUndo};
use crate::Registry;

#[derive(Clone)]
pub enum ImportInto {
    NoGroup,
    Group(GroupId),
    Game(GameId),
}

impl ImportInto {
    /// The group it names, `Some(None)` for none; a game's place is its own list.
    pub fn group(&self) -> Option<Option<GroupId>> {
        match self {
            Self::NoGroup => Some(None),
            Self::Group(id) => Some(Some(*id)),
            Self::Game(_) => None,
        }
    }
}

pub enum ImportEnd {
    Imported {
        table: Box<Imported>,
        undo: Option<TableUndo>,
    },
    /// The table itself succeeded, but the destination changed or was held.
    Unplaced {
        table: Box<Imported>,
        reason: Failure,
    },
    AlreadyHere {
        id: Ref,
        group: Option<GroupId>,
    },
    NotTable,
    Failed(Failure),
}

impl ImportEnd {
    /// The table this import brought.
    pub fn table(&self) -> Option<&Imported> {
        match self {
            Self::Imported { table, .. } | Self::Unplaced { table, .. } => Some(table),
            _ => None,
        }
    }
}

pub enum DeleteEnd {
    Deleted,
    Running,
    Failed(Failure),
}

impl Selections {
    /// Apply each receipt once, before polling the next file. Blocking.
    pub fn finish_import(&mut self, result: Result<Imported, Failure>, into: &ImportInto, holds: &Holds) -> ImportEnd {
        let table = match result {
            Ok(table) => Box::new(table),
            Err(error) if error.kind == FailureKind::Unsupported => return ImportEnd::NotTable,
            Err(error) => return ImportEnd::Failed(error),
        };
        if table.duplicate {
            return ImportEnd::AlreadyHere { group: self.groups().of(&table.offer.id), id: table.offer.id };
        }
        let action = match into {
            ImportInto::NoGroup => return ImportEnd::Imported { table, undo: None },
            ImportInto::Group(id) => TableAction::Move(Some(*id)),
            ImportInto::Game(game) => TableAction::Use(game.clone()),
        };
        match self.change_tables(action, &[&table], holds) {
            Ok(changes) if changes.running.is_empty() => ImportEnd::Imported { table, undo: changes.undo },
            Ok(_) => ImportEnd::Unplaced { table, reason: Failure::new(FailureKind::Refused) },
            Err(error) => ImportEnd::Unplaced { table, reason: error.into() },
        }
    }

    /// Run off the UI thread. Only successful ids should have their pins and hotkeys cleared.
    pub async fn delete_tables(&mut self, registry: &Registry, offers: &[Offer], holds: &Holds) -> Vec<(Ref, DeleteEnd)> {
        let mut results = Vec::with_capacity(offers.len());
        let mut ready = Vec::new();
        let mut positions = Vec::new();
        for offer in offers {
            if !holds.holds_trainer(&offer.id) {
                positions.push(results.len());
                ready.push(offer.clone());
            }
            results.push((offer.id.clone(), DeleteEnd::Running));
        }
        for (index, result) in positions.into_iter().zip(registry.delete_many(&ready).await) {
            results[index].1 = match result {
                Ok(()) => DeleteEnd::Deleted,
                Err(error) => DeleteEnd::Failed(error),
            };
        }
        self.purge_many(results.iter().filter_map(|(id, end)| matches!(end, DeleteEnd::Deleted).then_some(id)));
        results
    }
}
