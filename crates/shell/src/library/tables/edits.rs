use std::{cell::Cell, collections::HashMap};

use client::library::{GameId, Holds, Selections, TableAction, TableChanges};
use gpui_kit::{App, Context, Entity, Window};
use i18n::Arg;
use model::{Imported, Ref};
use tweak_ui::{Role, widgets::toast};

use super::Library;
use crate::ui::{
    assets::Icon,
    key, say,
    text::{t, tf},
};

/// Says that a change to the tables or their groups did not happen.
pub(in crate::library) fn failed(window: &mut Window, cx: &mut App) {
    say(toast(t(cx, key::TABLES_CHANGE_FAILED)).role(Role::Danger), window, cx);
}

/// Picks are in click order, not display order.
pub fn use_tables(library: &Entity<Library>, game: &GameId, ids: &[Ref], window: &mut Window, cx: &mut App) -> bool {
    library.update(cx, |library, cx| library.edit_tables(TableAction::Use(game.clone()), ids, &[], window, cx))
}

impl Library {
    pub fn use_added(&mut self, game: &GameId, table: &Imported, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.edit_tables(TableAction::Use(game.clone()), std::slice::from_ref(&table.offer.id), std::slice::from_ref(table), window, cx)
    }

    /// The groups are indexed again once `change` is in; None, and the user told, when it is refused.
    pub(in crate::library) fn edit_groups<T>(
        &mut self,
        change: impl FnOnce(&mut Selections, &[Imported], &Holds) -> anyhow::Result<T>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<T> {
        let done = change(&mut self.selections, &self.imports, &self.holds).ok();
        if done.is_some() {
            self.reindex(cx);
        } else {
            failed(window, cx);
        }
        done
    }

    /// Receipts can arrive just before the next import snapshot.
    pub(in crate::library) fn edit_tables(
        &mut self,
        action: TableAction,
        ids: &[Ref],
        receipts: &[Imported],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let imports = self.imports.clone();
        let receipts: HashMap<_, _> = receipts.iter().map(|table| (&table.offer.id, table)).collect();
        let table = |id: &Ref| receipts.get(id).copied().or_else(|| self.import_position(id).and_then(|at| imports.get(at)));
        let tables: Vec<_> = ids.iter().filter_map(table).collect();
        if tables.is_empty() || tables.len() != ids.len() {
            failed(window, cx);
            return false;
        }
        let Ok(TableChanges { done, running, undo }) = self.selections.change_tables(action.clone(), &tables, &self.holds) else {
            failed(window, cx);
            return false;
        };
        let table = |id: &Ref| receipts.get(id).copied().or_else(|| self.imported(id));
        if !running.is_empty() {
            let held = running.iter().filter_map(table).map(|t| t.name.as_str()).collect::<Vec<_>>().join(", ");
            say(toast(tf(cx, key::TABLES_HELD, &[("name", Arg::Str(&held))])).role(Role::Warning), window, cx);
        }
        let Some(undo) = undo else { return false };
        let name = &table(&done[0]).unwrap().name;
        let title = match action {
            TableAction::Move(_) => tf(cx, key::TABLES_MOVED, &[("count", Arg::Num(done.len() as f64))]),
            TableAction::Remove(_) => tf(cx, key::TABLES_REMOVED, &[("name", Arg::Str(name))]),
            TableAction::Use(_) => {
                let key = match done.len() {
                    1 => key::PAGE_TABLE_USED,
                    2 => key::CHOOSE_FIRST,
                    _ => key::TABLES_USE_MANY,
                };
                tf(cx, key, &[("name", Arg::Str(name))])
            }
        };
        self.relink(cx);
        let library = cx.weak_entity();
        let undo = Cell::new(Some(undo));
        let note = toast(title).icon(Icon::Check.path()).action_with_icon(t(cx, key::PAGE_UNDO), Icon::Undo.path(), move |window, cx| {
            let Some(undo) = undo.take() else { return };
            _ = library.update(cx, |library, cx| {
                if library.selections.undo_tables(undo, &library.imports, &library.holds).is_ok() {
                    library.relink(cx);
                } else {
                    failed(window, cx);
                }
            });
        });
        say(note, window, cx);
        true
    }
}
