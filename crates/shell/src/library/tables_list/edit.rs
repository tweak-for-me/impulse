use std::rc::Rc;

use client::library::{GameId, GroupId, tables::Section};
use gpui_kit::{
    App, Context, Div, Entity, Focusable, SharedString, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
    },
    prelude::*,
};
use i18n::Arg;
use model::Ref;
use tweak_ui::{
    Text, tokens,
    widgets::{Dropdown, MenuEvent, clipped, icon},
};

use super::{Grid, Id};
use crate::ui::{
    assets::Icon,
    input::{field, input},
    key, say_failure,
    text::{t, tf},
};

pub(super) struct Edit {
    pub id: Option<Id>,
    input: Entity<InputState>,
    _watch: Vec<Subscription>,
    move_ids: Vec<Ref>,
    labels: Rc<[SharedString]>,
    query: String,
    games: Rc<[GameId]>,
}

impl Grid {
    pub(super) fn new_group(&mut self, ids: Vec<Ref>, window: &mut Window, cx: &mut Context<Self>) {
        self.selection.clear();
        self.start_edit(None, String::new(), ids, window, cx);
    }

    pub(super) fn rename(&mut self, id: Id, window: &mut Window, cx: &mut Context<Self>) {
        let lib = self.library.read(cx);
        let name = match &id {
            Id::Local(id) => lib.imported(id).map(|table| table.name.clone()),
            Id::Heading(Section::Group(Some(id))) => lib.selections.groups().get(*id).map(|group| group.name.clone()),
            _ => None,
        };
        if let Some(name) = name {
            self.start_edit(Some(id), name, vec![], window, cx);
        }
    }

    fn start_edit(&mut self, id: Option<Id>, name: String, move_ids: Vec<Ref>, window: &mut Window, cx: &mut Context<Self>) {
        let (input, relabel) = input(if id.is_none() { key::GROUP_NEW } else { key::TABLES_RENAME }, window, cx);
        input.update(cx, |field, cx| {
            field.set_value(name, window, cx);
            field.focus(window, cx);
            field.select_all(window, cx);
        });
        let enter = cx.subscribe_in(&input, window, |grid, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                let first = grid.edit.as_ref().and_then(|e| e.games.first()).cloned();
                grid.save(first, window, cx);
            }
        });
        let mut watch = vec![relabel, enter];
        if id.is_none() {
            watch.push(cx.observe(&input, |grid, field, cx| {
                let Some(edit) = &mut grid.edit else { return };
                let value = field.read(cx).value();
                let name = value.trim();
                if edit.query == name {
                    return;
                }
                edit.query = name.to_owned();
                let query = name.to_lowercase();
                let lib = grid.library.read(cx);
                let owned = lib.selections.groups().by_game();
                let mut options = lib
                    .games()
                    .iter()
                    .filter(|game| !query.is_empty() && game.name.to_lowercase().contains(&query) && !owned.contains_key(&game.id))
                    .collect::<Vec<_>>();
                options.sort_by_key(|game| game.name.len());
                edit.games = options.iter().map(|game| game.id.clone()).collect();
                let plain = tf(cx, key::GROUP_NEW_NAMED, &[("name", Arg::Str(name))]);
                edit.labels = options.iter().map(|game| SharedString::from(game.name.as_ref())).chain([plain]).collect();
                cx.notify();
            }));
        }
        self.edit = Some(Edit { id, input, _watch: watch, move_ids, query: String::new(), games: Rc::default(), labels: Rc::default() });
        cx.notify();
    }

    fn save(&mut self, game: Option<GameId>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.edit.take() else { return };
        let name = edit.input.read(cx).value().trim().to_owned();
        if name.is_empty() {
            self.edit = Some(edit);
            return;
        }
        self.focus.focus(window, cx);
        self.library.update(cx, |lib, cx| match edit.id {
            Some(Id::Local(id)) => say_failure(lib.registry.rename(&id, name), key::TABLES_NOT_CHANGED, window, cx),
            Some(Id::Heading(Section::Group(Some(id)))) => {
                lib.edit_groups(|groups, _, _| groups.rename_group(id, &name), window, cx);
            }
            None => {
                let Some((_, kind)) = lib.table_import() else { return };
                let engine = kind.engine.clone();
                let name = game.as_ref().and_then(|id| lib.game(id)).map_or(name, |game| game.name.to_string());
                let made = lib.edit_groups(|groups, imports, _| groups.new_group(&name, game.as_ref(), &engine, imports), window, cx);
                if let Some(group) = made {
                    self.selection.focus = Some(Id::Heading(Section::Group(Some(group))));
                    if !edit.move_ids.is_empty() {
                        lib.edit_tables(client::library::TableAction::Move(Some(group)), &edit.move_ids, &[], window, cx);
                    }
                }
            }
            _ => (),
        });
        cx.notify();
    }

    pub(super) fn editor(&self, edit: &Edit, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let label = t(cx, if edit.id.is_some() { key::TABLES_RENAME } else { key::GROUP_NEW });
        let field = field(&edit.input, label.clone(), cx).dense().h(tk.px(26.));
        if edit.id.is_some() {
            return h_flex().flex_1().min_w_0().child(field.flex_1().min_w_0());
        }
        let games = edit.games.clone();
        let face = h_flex().id("create-group").w(tk.px(300.)).min_w_0().child(field.flex_1());
        let weak = cx.weak_entity();
        let mut menu = Dropdown::windowed(
            move |_| face,
            label,
            edit.labels.clone(),
            None,
            tk.px(330.),
            move |event, window, cx| {
                if let MenuEvent::Pick(at) = event {
                    _ = weak.update(cx, |grid, cx| grid.save(games.get(at).cloned(), window, cx));
                }
            },
        )
        .editable(&edit.input.read(cx).focus_handle(cx))
        .open(!edit.input.read(cx).value().trim().is_empty());
        if !edit.labels.is_empty() {
            let last = edit.labels.len() - 1;
            if last > 0 {
                menu = menu.group(0, t(cx, key::GROUP_YOUR_GAMES), None);
            }
            let lib = self.library.clone();
            let games = edit.games.clone();
            menu = menu
                .option_lead(super::games::thumbnail(lib.clone(), games.clone()))
                .footer(last)
                .icon(last, Icon::Folder.path())
                .meta(last, t(cx, key::GROUP_NEW_NO_GAME))
                .details(move |at, cx| {
                    let Some(game) = games.get(at) else { return (t(cx, key::GROUP_NEW_NO_GAME), vec![]) };
                    let count = lib.read(cx).to_group(game);
                    (tf(cx, key::GROUP_NEW_TAKES, &[("count", Arg::Num(count as f64))]), vec![])
                });
        }
        let hint = clipped("new-hint", Text::Hint, t(cx, key::GROUP_NEW_HINT)).text_color(tk.color.text_3).min_w_0();
        h_flex().child(
            tweak_ui::widgets::group_row("new-group-row", t(cx, key::GROUP_NEW), "")
                .w_full()
                .lead(icon(Icon::Folder.path(), 14., tk.color.text_3))
                .editor(menu)
                .trailing(hint.mr(tk.u(10.))),
        )
    }

    pub(super) fn import_group(&self, group: Option<GroupId>, cx: &mut App) {
        let Some((source, _)) = self.library.read(cx).table_import() else { return };
        super::super::importing::pick_many(
            &self.library,
            source.clone(),
            group.map_or(client::library::ImportInto::NoGroup, client::library::ImportInto::Group),
            cx,
        );
    }
}
