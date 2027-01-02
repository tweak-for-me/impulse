use gpui_kit::{
    Context, Div, IntoElement, Stateful,
    component::{
        h_flex,
        input::{MoveDown, MoveUp},
        v_flex,
    },
    prelude::*,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Menu, Press, Size, Variant, WithTip, button, button_with_icon, clipped, empty, icon, icon_button, pressable, text, tip},
};

use super::{Grid, Id};
use crate::{
    library::{BrowseFinders, find_for, import},
    ui::{
        assets::Icon,
        dialog::Kept,
        input::{clear_filter, field, slash},
        key,
        text::{t, tf},
    },
};

impl super::Library {
    pub(crate) fn find_tables_button(&self, variant: Variant, role: Role, cx: &gpui_kit::App) -> Stateful<Div> {
        if self.sites().next().is_none() {
            return button("find-tables", t(cx, key::TABLES_GET_FINDER), variant, role, Size::Md, cx);
        }
        let label = t(cx, key::TABLES_FIND);
        if let Some(credit) = self.finder_credit() {
            pressable("find-tables", label.clone(), variant, role, Size::Md, cx)
                .aria_description(credit.name.clone())
                .child(credit.picture(16.).tip(tip(credit.name.clone())))
                .child(label)
        } else {
            button_with_icon("find-tables", label, Icon::Search.path(), variant, role, Size::Md, cx)
        }
    }
}

impl Grid {
    pub(super) fn toolbar(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let choose = self.game.is_some();
        let mut row =
            h_flex().gap(tk.u(2.)).h(tk.px(if choose { 55. } else { 45. })).border_b_1().border_color(tk.color.stroke_1).flex_none();
        if !choose && !self.selection.picked.is_empty() {
            return self.bulk(cx);
        }
        let total = self.list.total;
        if !choose {
            row = row
                .child(text(Text::Eyebrow, t(cx, key::PAGE_TABLES), cx).text_color(tk.color.text_3))
                .child(text(Text::Eyebrow, "/", cx).text_color(tk.color.text_4))
                .child(clipped("count", Text::Eyebrow, self.count.clone()).text_color(tk.color.text_2).flex_1().min_w_0());
        }
        if choose || total > 0 {
            let key = if choose { key::CHOOSE_FILTER } else { key::TABLES_FILTER };
            let filter = field(&self.filter, t(cx, key), cx)
                .leading(slash(cx))
                .capture_action(cx.listener(|grid, _: &MoveDown, w, cx| grid.focus_rows(true, w, cx)))
                .capture_action(cx.listener(|grid, _: &MoveUp, w, cx| grid.focus_rows(false, w, cx)))
                .when(!self.query.is_empty(), |field| field.trailing(clear_filter("clear-tables", &self.filter, cx)));
            row =
                row.child(filter.when(choose, |field| field.flex_1()).when(!choose, |field| {
                    field.w(tk.px(168.)).min_w(tk.px(96.)).h(tk.px(tk.character.controls[Size::Sm as usize].height))
                }));
        }
        if choose {
            return row.px(tk.u(4.));
        }
        if total > 0 {
            row = row.child(
                button_with_icon("new-group", t(cx, key::GROUP_NEW), Icon::Plus.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(cx.listener(|grid, _, window, cx| grid.new_group(vec![], window, cx))),
            );
        }
        row.child(self.import_button(Variant::Outline, Size::Sm, cx))
    }

    pub(super) fn import_button(&self, variant: Variant, size: Size, cx: &Context<Self>) -> Stateful<Div> {
        let role = if matches!(variant, Variant::Solid) { Role::Accent } else { Role::Neutral };
        button_with_icon("import-table", t(cx, key::PAGE_TABLE_IMPORT), Icon::FileImport.path(), variant, role, size, cx).on_press(
            cx.listener(|grid, _, window, cx| {
                let Some((source, _)) = grid.library.read(cx).table_import() else { return };
                let source = source.clone();
                grid.dialog.close(window, cx);
                import(&grid.library, grid.game.as_ref().map(|g| g.0.clone()), source, None, cx);
            }),
        )
    }

    pub(super) fn find_button(&self, variant: Variant, cx: &Context<Self>) -> Stateful<Div> {
        let role = if matches!(variant, Variant::Solid) { Role::Accent } else { Role::Neutral };
        self.library.read(cx).find_tables_button(variant, role, cx).on_press(cx.listener(|grid, _, window, cx| {
            grid.dialog.close(window, cx);
            if let Some((game, _)) = &grid.game {
                find_for(&grid.library, game, window, cx);
            } else if grid.library.read(cx).sites().next().is_none() {
                grid.library.update(cx, |_, cx| cx.emit(BrowseFinders));
            } else {
                grid.question = crate::discovery::open(&grid.library, None, window, cx);
            }
        }))
    }

    pub(super) fn clear_button(&self, cx: &Context<Self>) -> Stateful<Div> {
        button("clear", t(cx, key::TABLES_CLEAR), Variant::Ghost, Role::Neutral, Size::Md, cx).on_press(cx.listener(|grid, _, _, cx| {
            grid.selection.clear();
            cx.notify();
        }))
    }

    fn bulk(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let label = self
            .selection
            .caption
            .get_or_init(|| tf(cx, key::TABLES_SELECTED, &[("count", Arg::Num(self.selection.picked.len() as f64))]))
            .clone();
        let clear = icon_button("clear", t(cx, key::TABLES_CLEAR), icon(Icon::Close.path(), 14., tk.color.text_3), 28., cx).on_press(
            cx.listener(|grid, _, _, cx| {
                grid.selection.clear();
                cx.notify();
            }),
        );
        let view = cx.entity();
        let moves = Menu::new(
            t(cx, key::TABLES_MOVE),
            |_, cx| {
                button_with_icon("move", t(cx, key::TABLES_MOVE), Icon::Folder.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .child(icon(Icon::ChevronDown.path(), 12., tokens(cx).color.text_2))
            },
            move |cx| view.read(cx).moves(&view, None, cx),
        );
        let use_for = self.game_menu(
            button_with_icon("use-for", t(cx, key::TABLES_USE_FOR), Icon::Plus.path(), Variant::Outline, Role::Neutral, Size::Sm, cx),
            None,
            cx,
        );
        let delete =
            button_with_icon("delete", t(cx, key::SOURCES_TABLE_DELETE), Icon::Trash.path(), Variant::Outline, Role::Danger, Size::Sm, cx)
                .on_press(cx.listener(|grid, _, window, cx| {
                    if let Some(id) = grid.selection.picked.first() {
                        grid.confirm(id.clone(), window, cx);
                    }
                }));
        h_flex()
            .gap(tk.u(2.))
            .h(tk.px(45.))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .flex_none()
            .child(clear)
            .child(clipped("selected", Text::Name, label).min_w_0().flex_1())
            .child(moves)
            .child(use_for)
            .child(delete)
    }

    pub(super) fn empty(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let tk = tokens(cx);
        let blank = self.query.trim().is_empty();
        let content = if blank {
            empty(Icon::FilePlus.path(), t(cx, key::SOURCES_TABLES_EMPTY))
                .text(t(cx, key::SOURCES_TABLES_EMPTY_HINT))
                .action(self.import_button(Variant::Solid, Size::Md, cx))
                .action(self.find_button(Variant::Outline, cx))
        } else {
            let title = tf(cx, key::CHOOSE_NONE, &[("count", Arg::Num(self.list.total as f64)), ("query", Arg::Str(&self.query))]);
            empty(Icon::Filter.path(), title)
                .action(self.find_button(Variant::Solid, cx))
                .action(self.import_button(Variant::Outline, Size::Md, cx))
                .action(
                    button("all", t(cx, key::MAP_SHOW_ALL), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(|grid, _, window, cx| grid.clear(window, cx))),
                )
        };
        let height = if self.page.is_some() { 400. } else { 200. };
        v_flex().id("empty-tables").items_center().justify_center().min_h(tk.px(height)).flex_1().child(content)
    }

    pub(super) fn ids(&self, id: Option<&Id>) -> Vec<model::Ref> {
        if let Some(id) = id
            && !self.selection.selected(id)
        {
            return id.table().cloned().into_iter().collect();
        }
        self.selection
            .picked
            .iter()
            .filter_map(|id| match id {
                Id::Local(id) => Some(id.clone()),
                _ => None,
            })
            .collect()
    }
}
