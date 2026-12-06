//! The trainers the user imported, which a game's trainer link may name.

use std::sync::Arc;

use client::Registry;
use futures::{StreamExt, select};
use gpui_kit::{Context, Task};
use model::Imported;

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
