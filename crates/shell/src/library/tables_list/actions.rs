use std::{
    collections::{BTreeSet, HashSet},
    rc::Rc,
};

use client::library::{GroupId, TableAction, tables::Section};
use gpui_kit::{App, Context, Entity, SharedString, Window, base::Align, component::v_flex, prelude::*};
use i18n::Arg;
use model::{Ref, Trust};
use tweak_ui::{
    Role, tokens,
    widgets::{Item, Menu, Press, Size, Variant, button, dialog, icon, icon_button},
};

use super::{Grid, Id, failed};
use crate::{
    library::{ask_trust, replace_file, save_trust},
    ui::{
        assets::Icon,
        dialog::{Kept, card, message, show},
        key,
        text::{t, tf},
    },
};

impl Grid {
    pub(super) fn menu(&self, id: &Id, name: SharedString, cx: &Context<Self>) -> Menu {
        let tk = tokens(cx);
        let (view, row, target) = (cx.entity(), id.clone(), id.clone());
        let weak = cx.weak_entity();
        Menu::new(
            name.clone(),
            move |_, cx| {
                icon_button("menu", name.clone(), icon(Icon::More.path(), 14., tokens(cx).color.text_3), 28., cx)
                    .on_click(|_, _, cx| cx.stop_propagation())
            },
            move |cx| view.read(cx).items(&view, &row, cx),
        )
        .align(Align::End)
        .width(tk.px(236.))
        .open(self.menu.as_ref() == Some(id), move |open, _, cx| {
            _ = weak.update(cx, |grid, cx| {
                grid.menu = open.then(|| target.clone());
                cx.notify();
            });
        })
    }

    pub(super) fn items(&self, view: &Entity<Self>, id: &Id, cx: &App) -> Vec<Item> {
        let library = self.library.read(cx);
        let weak = &view.downgrade();
        if let Id::Heading(Section::Group(group)) = id {
            let group = *group;
            let mut items = vec![
                Item::new(t(cx, key::GROUP_IMPORT))
                    .icon(Icon::FileImport.path())
                    .on_pick_in(weak, move |grid, _, cx| grid.import_group(group, cx)),
            ];
            if let Some(group) = group {
                let id = id.clone();
                items.push(
                    Item::new(t(cx, key::GROUP_RENAME))
                        .icon(Icon::Edit.path())
                        .on_pick_in(weak, move |grid, w, cx| grid.rename(id.clone(), w, cx)),
                );
                let game = library.selections.groups().get(group).and_then(|g| g.game.as_ref()).and_then(|id| library.game(id));
                let label = game.map(|g| g.name.to_string().into()).unwrap_or_else(|| t(cx, key::GROUP_NEW_NO_GAME));
                items.push(Item::new(t(cx, key::GROUP_GAME)).icon(Icon::Play.path()).meta(label).on_pick_in(weak, move |grid, _, cx| {
                    grid.games(Some(Id::Heading(Section::Group(Some(group)))), cx);
                }));
                items.push(Item::new(t(cx, key::GROUP_UNGROUP)).icon(Icon::Unlink.path()).meta(t(cx, key::GROUP_STAYS)).rule().on_pick_in(
                    weak,
                    move |grid, w, cx| {
                        grid.library.update(cx, |lib, cx| lib.edit_groups(|groups, _, _| groups.ungroup(group), w, cx));
                    },
                ));
            }
            return items;
        }
        let Id::Local(trainer) = id else { return vec![] };
        let Some(table) = library.table_index().get(trainer) else { return vec![] };
        let use_id = id.clone();
        let rename = id.clone();
        let mut items = vec![
            Item::new(t(cx, key::TABLES_USE_FOR))
                .icon(Icon::Plus.path())
                .on_pick_in(weak, move |grid, _, cx| grid.games(Some(use_id.clone()), cx)),
            Item::new(t(cx, key::TABLES_MOVE)).icon(Icon::Folder.path()).branch(self.moves(view, Some(id), cx)),
            Item::new(t(cx, key::TABLES_RENAME))
                .icon(Icon::Edit.path())
                .on_pick_in(weak, move |grid, w, cx| grid.rename(rename.clone(), w, cx)),
        ];
        let replace = trainer.clone();
        items.push(
            Item::new(t(cx, key::SOURCES_TABLE_REPLACE))
                .rule()
                .icon(Icon::FileImport.path())
                .disabled(table.running || table.reading)
                .on_pick_in(weak, move |grid, _, cx| replace_file(&grid.library, replace.clone(), cx)),
        );
        if let Some(file) = table.file.clone() {
            items.push(Item::new(t(cx, key::SOURCES_TABLE_SHOW)).icon(Icon::Folder.path()).on_pick(move |_, cx| cx.reveal_path(&file)));
        }
        if let Some(trust) = table.code {
            let label = if trust == Trust::Trusted { key::SOURCES_TABLE_CODE_KEEP_OFF } else { key::SOURCES_TABLE_CODE_TRUST };
            let trainer = trainer.clone();
            let revision = library.imported(&trainer).and_then(|t| t.offer.revision.clone());
            items.push(
                Item::new(t(cx, label))
                    .icon(Icon::Check.path())
                    .disabled(table.running || table.reading)
                    .on_pick_in(weak, move |grid, w, cx| grid.trust(&trainer, revision.as_deref(), w, cx)),
            );
        }
        if table.running {
            items.push(Item::new(t(cx, key::SOURCES_HELD)).disabled(true));
        }
        let id = id.clone();
        items.push(
            Item::new(t(cx, key::SOURCES_TABLE_DELETE))
                .rule()
                .danger()
                .disabled(table.running || table.reading)
                .icon(Icon::Trash.path())
                .on_pick_in(weak, move |grid, w, cx| grid.confirm(id.clone(), w, cx)),
        );
        items
    }

    pub(super) fn moves(&self, view: &Entity<Self>, id: Option<&Id>, cx: &App) -> Vec<Item> {
        let ids: Rc<[Ref]> = self.ids(id).into();
        let groups = self.library.read(cx).selections.groups();
        let mut groups_sorted = groups.iter().collect::<Vec<_>>();
        groups_sorted.sort_by_cached_key(|(_, g)| g.name.to_lowercase());
        let item = |target: Option<GroupId>, name: gpui_kit::SharedString| {
            let ids = ids.clone();
            let game = target.and_then(|id| groups.get(id)).and_then(|g| g.game.as_ref()).and_then(|id| self.library.read(cx).game(id));
            let face = match game {
                Some(game) => Item::new(name.clone()).picture(name, game.thumbnail.clone().map(crate::ui::art::source)),
                None => Item::new(name).icon(if target.is_some() { Icon::Folder } else { Icon::Minus }.path()),
            };
            face.checked(ids.len() == 1 && groups.of(&ids[0]) == target)
                .on_pick_in(&view.downgrade(), move |grid, w, cx| grid.move_to(&ids, target, w, cx))
        };
        let mut items = groups_sorted.into_iter().map(|(id, g)| item(Some(id), g.name.clone().into())).collect::<Vec<_>>();
        let picked = ids.clone();
        items.push(
            Item::new(t(cx, key::GROUP_NEW_OPTION))
                .icon(Icon::Plus.path())
                .rule()
                .on_pick_in(&view.downgrade(), move |grid, w, cx| grid.new_group(picked.to_vec(), w, cx)),
        );
        items.push(item(None, t(cx, key::GROUP_NONE)));
        items
    }

    pub(super) fn move_to(&mut self, ids: &[Ref], target: Option<GroupId>, window: &mut Window, cx: &mut Context<Self>) {
        if self.library.update(cx, |lib, cx| lib.edit_tables(TableAction::Move(target), ids, &[], window, cx)) {
            self.selection.clear();
            cx.notify();
        }
    }

    pub(super) fn trust(&mut self, id: &Ref, revision: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        let Some(table) = library.imported(id).filter(|table| table.asset.is_none()) else { return };
        let Some(revision) = revision.filter(|revision| Some(*revision) == table.offer.revision.as_deref()) else {
            failed(window, cx);
            return;
        };
        if library.in_a_run(id) {
            failed(window, cx);
            return;
        }
        if table.code.as_ref().is_some_and(|code| code.trust == Trust::Trusted) {
            save_trust(&self.library, id, revision, false, window, cx);
        } else if !self.question.is_open(cx) {
            self.question = ask_trust(&self.library, &table.clone(), window, cx);
        }
    }

    pub(super) fn confirm(&mut self, id: Id, window: &mut Window, cx: &mut Context<Self>) {
        if self.question.is_open(cx) || !matches!(id, Id::Local(_)) {
            return;
        }
        let library = self.library.read(cx);
        let ids = self.ids(Some(&id));
        if ids.len() == 1 && library.table_index().get(&ids[0]).is_some_and(|table| table.reading || table.running) {
            return;
        }
        let offers: Vec<_> = ids.iter().filter_map(|id| library.imported(id).map(|t| t.offer.clone())).collect();
        let Some(first) = offers.first().and_then(|o| library.imported(&o.id)) else { return };
        let many = offers.len() > 1;
        let title = if many {
            tf(cx, key::TABLES_DELETE_MANY, &[("count", Arg::Num(offers.len() as f64))])
        } else {
            tf(cx, key::SOURCES_TABLE_DELETE_TITLE, &[("name", Arg::Str(&first.name))])
        };
        let used = ids.iter().filter_map(|id| library.table_index().get(id)).filter(|t| !t.games.is_empty()).collect::<Vec<_>>();
        let games = || used.iter().flat_map(|table| table.games.iter());
        let names = games().map(|g| g.name.as_ref()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        let serves = if names.is_empty() {
            t(cx, if many { key::TABLES_DELETE_UNUSED } else { key::SOURCES_TABLE_DELETE_SERVES_NONE })
        } else {
            // Two installs may have one name.
            let count = games().map(|g| &g.id).collect::<HashSet<_>>().len();
            tf(
                cx,
                if many { key::TABLES_DELETE_LINKED } else { key::SOURCES_TABLE_DELETE_SERVES },
                &[("count", Arg::Num(count as f64)), ("used", Arg::Num(used.len() as f64)), ("games", Arg::Str(&names.join(", ")))],
            )
        };
        let goes = t(cx, if many { key::TABLES_DELETE_MANY_GOES } else { key::SOURCES_TABLE_DELETE_GOES });
        let library = self.library.clone();
        let offers: Rc<[_]> = offers.into();
        let asked = dialog(title.clone(), move |handle, _, cx| {
            let (cancel, sure) = (handle.clone(), handle.clone());
            let (library, offers) = (library.clone(), offers.clone());
            let buttons = [
                button("cancel", t(cx, key::CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, w, cx| cancel.close(w, cx)),
                button("delete", t(cx, key::SOURCES_TABLE_DELETE), Variant::Solid, Role::Danger, Size::Md, cx).on_press(move |_, w, cx| {
                    if !sure.is_open(cx) {
                        return;
                    }
                    sure.close(w, cx);
                    library.update(cx, |lib, cx| lib.delete_tables(&offers, w, cx));
                }),
            ];
            let body = v_flex().gap(tokens(cx).u(2.)).child(serves.clone()).child(goes.clone());
            card(title.clone(), None, message(body, buttons, cx), cx).tile(Icon::Trash.path(), Role::Danger).w(tokens(cx).px(480.))
        })
        .alert();
        let focus = self.focus.clone();
        let asked = asked.on_close(move |window, cx| focus.focus(window, cx));
        self.question = show(asked, window, cx);
    }
}
