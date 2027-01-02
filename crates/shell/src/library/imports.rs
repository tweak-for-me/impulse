//! The trainers the user imported, which a game's trainer choice may name.

use std::{cmp::Reverse, sync::Arc};

use client::Registry;
use futures::{StreamExt, select};
use gpui_kit::{App, Context, Task};
use model::{EngineId, ImportKind, Imported, Ref, SourceId};

use super::{Library, LibraryEvent};

/// The importing sources' lists, asked again whenever a source comes or goes.
pub(super) fn listen(registry: &Arc<Registry>, cx: &mut Context<Library>) -> Task<()> {
    let (registry, mut changes) = (registry.clone(), registry.changes());
    cx.spawn(async move |library, cx| {
        loop {
            let mut lists = registry.imported().fuse();
            loop {
                select! {
                    list = lists.next() => {
                        if let Some(list) = list && library.update(cx, |library, cx| library.listed_imports(list, cx)).is_err() {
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
    pub fn import_kinds(&self) -> &[(SourceId, ImportKind)] {
        &self.kinds
    }

    /// The source the tables list imports through, and what it imports.
    pub fn table_import(&self) -> Option<&(SourceId, ImportKind)> {
        self.kinds.first()
    }

    /// The source whose imports `engine` runs, and what it imports.
    pub fn import_kind(&self, engine: &EngineId) -> Option<&(SourceId, ImportKind)> {
        self.kinds.iter().find(|(_, kind)| kind.engine == *engine)
    }

    /// The import listed as `trainer`.
    pub fn imported(&self, trainer: &Ref) -> Option<&Imported> {
        self.imports.get(self.import_position(trainer)?)
    }

    /// The engines on.
    pub(super) fn on(&self, cx: &App) -> Vec<EngineId> {
        self.engines.read(cx).enabled().map(|engine| engine.id.clone()).collect()
    }

    /// A game linked to an import uses it as listed now.
    fn listed_imports(&mut self, mut imports: Vec<Imported>, cx: &mut Context<Self>) {
        imports.sort_by_key(|imported| Reverse(imported.imported));
        // A list follows every change of the sources: their kinds are asked again with it.
        (self.imports, self.kinds) = (Arc::new(imports), self.registry.import_kinds());
        self.import_positions();
        self.relink(cx);
    }

    /// The shown list's trainers as chosen now; a game whose trainer copy changed is `Retrained` (the same one picked
    /// again reloads nothing).
    pub(super) fn relink(&mut self, cx: &mut Context<Self>) {
        let on = self.on(cx);
        let Some(list) = &mut self.list else {
            cx.emit(super::TablesChanged);
            return;
        };
        for game in list.select(&mut self.selections, &self.imports, &on) {
            cx.emit(LibraryEvent::Retrained(game));
        }
        super::rows_changed(cx);
    }
}
