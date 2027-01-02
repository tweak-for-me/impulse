use std::{mem, path::PathBuf, sync::Arc};

use blocking::unblock;
use client::library::{GameId, sources};
use futures::channel::oneshot;
use gpui_kit::{Context, Task};
use model::Ref;

use super::{Catalog, Library};

#[derive(Clone)]
pub(super) struct Found {
    pub exe: PathBuf,
    pub games: Catalog,
    /// Indices into `games` of those that keep their executable where `exe` is.
    pub owners: Vec<usize>,
    pub named: String,
}

impl Library {
    pub(super) fn current_lookup(&self, found: &Found) -> bool {
        Arc::ptr_eq(&found.games, &self.catalog)
    }

    pub(super) fn trainer_records(&self) -> impl Iterator<Item = &model::Game> {
        self.catalog.iter().filter(|game| game.trainer.is_some())
    }

    /// A pick before the first catalog shares the source's pending read.
    pub(super) fn find(&mut self, exe: PathBuf, cx: &mut Context<Self>) -> Task<Found> {
        let games = self.catalog.clone();
        let waiting = (games.is_empty() && !self.catalog_ready).then(|| {
            let (tx, rx) = oneshot::channel();
            self.waiting.push(tx);
            rx
        });
        cx.spawn(async move |_, _| {
            let games = match waiting {
                Some(rx) => rx.await.unwrap_or_default(),
                None => games,
            };
            unblock(move || {
                let (owners, named) = (sources::owners(&games, &exe), sources::own_name(&exe));
                Found { exe, games, owners, named }
            })
            .await
        })
    }

    pub(super) fn add_as(&mut self, exe: PathBuf, record: &Ref, cx: &mut Context<Self>) {
        self.add(exe, Some(record), cx).detach();
    }

    /// The picker may still display a previous catalog. No record means a standalone game, not a missing choice.
    pub(super) fn add(&mut self, exe: PathBuf, selected: Option<&Ref>, cx: &mut Context<Self>) -> Task<Option<GameId>> {
        let standalone = GameId::exe(&exe);
        let (id, record, row) = match selected {
            Some(record) => {
                let Some(at) = self.catalog.iter().position(|game| game.id == *record) else { return Task::ready(None) };
                let (id, record) = sources::added(&self.catalog, at, &exe);
                let own = |id: &&GameId| self.lists(id, &self.catalog[at]);
                let wrong = |id: &GameId| self.game(id).is_some() && !own(&id);
                // Listed as another title, it is made this one in place.
                let row = match wrong(&standalone) {
                    true => None,
                    false => [&standalone, &id].into_iter().find(own).or_else(|| self.row_of(&record)).cloned(),
                };
                let taken = wrong(&standalone) || wrong(&id);
                (if taken { standalone } else { id }, Some(record), row)
            }
            None => (standalone.clone(), None, self.game(&standalone).map(|_| standalone)),
        };
        if let Some(row) = row {
            self.reopen(row.clone(), exe, record.as_ref(), cx);
            return Task::ready(Some(row));
        }
        self.picked.set(&id, exe, record.as_ref());
        let (told, landed) = oneshot::channel();
        self.adding.push((id, told));
        self.rescan(cx);
        cx.spawn(async move |_, _| landed.await.ok().flatten())
    }

    /// A scan with every pick landed: the games added before it open, and their adds learn whether their file was there.
    pub(super) fn landed(&mut self, cx: &mut Context<Self>) {
        let mut adding = mem::take(&mut self.adding);
        let mut several = false;
        if let Some(list) = &self.list {
            for (id, _) in &mut adding {
                // The same scan may have found the launcher's install around it.
                if let Some(row) = list.moved_to(id) {
                    *id = row.clone();
                }
                several |= list.added(id, &mut self.selections);
            }
        }
        if several {
            self.relink(cx);
        }
        for (id, told) in adding {
            let listed = self.game(&id).is_some();
            if listed {
                self.open(id.clone(), cx);
            }
            told.send(listed.then_some(id)).ok();
        }
    }
}
