//! The trainers the user imported, which a game's trainer link may name.

use std::{path::PathBuf, sync::Arc};

use client::{Registry, library::GameId};
use futures::{StreamExt, select};
use gpui_kit::{Context, Task};
use model::{ImportKind, Imported, SourceId};

use super::{Library, LibraryEvent};
use crate::Load;

/// The importing sources' lists, asked again whenever a source comes or goes.
pub(super) fn listen(registry: &Arc<Registry>, cx: &mut Context<Library>) -> Task<()> {
    let (registry, mut changes) = (registry.clone(), registry.changes());
    cx.spawn(async move |library, cx| {
        loop {
            let mut lists = registry.imported().fuse();
            loop {
                select! {
                    list = lists.next() => {
                        if let Some(list) = list && library.update(cx, |library, cx| library.imported(list, cx)).is_err() {
                            return;
                        }
                    }
                    _ = changes.next() => break,
                    complete => return,
                }
            }
        }
    })
}

impl Library {
    /// What the user may import as a game's trainer: each kind's source and what a file picker offers.
    pub fn import_kinds(&self) -> Vec<(SourceId, ImportKind)> {
        self.registry.import_kinds()
    }

    /// Imports `path` through `source`, then makes it `game`'s trainer; `LibraryEvent::Imported` tells how it went.
    pub fn import(&mut self, game: GameId, source: &SourceId, path: PathBuf, cx: &mut Context<Self>) {
        let imported = self.registry.import(source, path);
        cx.spawn(async move |library, cx| {
            let imported = imported.await;
            library
                .update(cx, |library, cx| {
                    if let Ok(imported) = &imported {
                        library.set_trainer(&game, Some(imported.offer.id.clone()), cx);
                    }
                    cx.emit(LibraryEvent::Imported(imported.map(|imported| imported.name)));
                })
                .ok();
        })
        .detach();
    }

    /// A game linked to an import uses it as listed now.
    fn imported(&mut self, imports: Vec<Imported>, cx: &mut Context<Self>) {
        self.imports = imports;
        self.relink(cx);
    }

    /// The shown list's trainers as linked now; a game whose trainer copy changed is `Retrained` (the same one picked
    /// again reloads nothing).
    pub(super) fn relink(&mut self, cx: &mut Context<Self>) {
        let Load::Ready(list) = &mut self.list else { return };
        for game in list.relink(|game| self.trainer_links.get(game), &self.imports) {
            cx.emit(LibraryEvent::Retrained(game));
        }
        cx.notify();
    }
}
