//! The sidebar's head: the search, an open group's bar, the view, the found progress and TELEPORTABLE ONLY.

use client::map::state::{CurrentView, GroupDiff, Tally};
use gpui_kit::{
    AnyElement, App, Context, Div, IntoElement, Role as Aria, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use model::Map;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Press, Size, Variant, WithTip, anchor, button, checkbox, clipped, control, icon, icon_button, input as bare, keycap, list_row,
        pressable, progress as progress_bar, segmented, switch, text,
    },
};

use super::{
    Results, Sidebar,
    parts::{bulk, places_text},
};
use crate::{
    map::{
        board::Board,
        kind,
        views::{self, ViewPicker},
    },
    ui::{
        anchor,
        assets::Icon,
        input::slash,
        key,
        text::{t, tf},
    },
};

impl Sidebar {
    /// `/`, the open group's chip, the field, then CLEAR while something is typed, else the search's key.
    pub(super) fn search_row(&self, board: &Board, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let typed = !self.search.read(cx).value().is_empty();
        let chip = board.scoped_group().map(|group| {
            pressable("map-scope-chip", t(cx, key::MAP_BACK), Variant::Soft, Role::Accent, Size::Sm, cx)
                .flex_none()
                .max_w(px(140.))
                .gap(tk.u(1.5))
                .child(clipped("map-scope-name", Text::Tag, group.name.clone()).min_w_0())
                .child(icon(Icon::Close.path(), 8., tk.color.accent.ink))
                .on_press(cx.listener(|sidebar, _, window, cx| sidebar.open_group(None, window, cx)))
        });
        let end = if typed {
            icon_button("map-search-clear", t(cx, key::MAP_SEARCH_CLEAR), icon(Icon::Close.path(), 10., tk.color.text_3), 24., cx)
                .on_press(cx.listener(|sidebar, _, window, cx| sidebar.clear_search(window, cx)))
                .into_any_element()
        } else {
            keycap("map-search-key", t(cx, key::MAP_SEARCH_KEY), cx).into_any_element()
        };
        h_flex()
            .h(px(40.))
            .flex_none()
            .px(tk.u(3.5))
            .gap(tk.u(2.))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .child(slash(cx))
            .children(chip)
            .child(div().flex_1().min_w_0().child(bare(&self.search, Text::Field, cx)))
            .child(end)
    }

    /// What shows over the tree or the list.
    pub(super) fn head(&self, map: &Map, board: &Board, results: &Results, cx: &Context<Self>) -> Vec<AnyElement> {
        let tk = tokens(cx);
        let mut rows = Vec::new();
        if let Some(at) = board.scope() {
            rows.push(self.group_bar(board, at, cx).into_any_element());
        }
        rows.push(self.view_row(board, results.view, results.places.len(), cx).into_any_element());
        rows.push(progress(board, results.progress, cx).into_any_element());
        rows.push(self.result_bar(board, results, cx).into_any_element());
        if map.unfinished {
            let notice = h_flex().gap(tk.u(2.)).mx(tk.u(3.5)).mb(tk.u(2.)).child(icon(Icon::Warn.path(), 12., tk.color.warning.ink));
            let note = text(Text::Hint, t(cx, key::MAP_UNFINISHED), cx).flex_1().min_w_0().text_color(tk.color.text_3);
            rows.push(notice.child(note).into_any_element());
        }
        if board.teleports(map) {
            rows.push(self.teleportable(board, cx).into_any_element());
        }
        rows
    }

    /// VIEW: the user's view, a built-in one or CUSTOM; under it the bar of the user's view while it differs.
    fn view_row(&self, board: &Board, current: CurrentView, shown: usize, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let select = ViewPicker::popover(&self.views, views::face(board, current, shown, cx), cx).flex_1().min_w_0();
        let row = h_flex()
            .px(tk.u(3.5))
            .pt(tk.u(2.5))
            .gap(tk.u(2.5))
            .child(text(Text::Label, t(cx, key::MAP_VIEW), cx).text_color(tk.color.text_3))
            .child(select);
        let changed = match current {
            CurrentView::Own { changed, .. } => changed.then_some(true),
            CurrentView::Pack { changed, .. } => changed.then_some(false),
            _ => None,
        };
        v_flex()
            .child(anchor(anchor::MAP_VIEW, row))
            .children(changed.map(|own| views::changed(&self.board, &self.views, own, &self.focus, cx)))
    }

    fn result_bar(&self, board: &Board, results: &Results, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let mut row = h_flex().items_center().gap(tk.u(1.)).px(tk.u(3.5)).pb(tk.u(1.5));
        if board.scope().is_none() {
            let sidebar = cx.weak_entity();
            let options = [t(cx, key::MAP_RESULTS_GROUPS), t(cx, key::MAP_RESULTS_LIST)];
            let switch = segmented("map-results", t(cx, key::MAP_VIEW), options, usize::from(self.flat), move |at, _, cx| {
                _ = sidebar.update(cx, |sidebar, cx| {
                    sidebar.flat = at == 1;
                    sidebar.manage = false;
                    sidebar.listed = None;
                    cx.notify();
                });
            });
            row = row.child(switch.flex_1().min_w_0());
            if !self.flat {
                let label = t(cx, if self.manage { key::MAP_RESULTS_ONLY } else { key::MAP_MANAGE_GROUPS });
                let glyph = if self.manage {
                    icon(Icon::Eye.path(), 14., tk.color.accent.ink)
                } else {
                    icon(Icon::EyeOff.path(), 14., tk.color.text_2)
                };
                row = row.child(
                    icon_button("map-manage-groups", label, glyph, 26., cx)
                        .on_press(cx.listener(|sidebar, _, _, cx| {
                            sidebar.manage ^= true;
                            cx.notify();
                        }))
                        .tipped(),
                );
            }
        } else {
            let count = places_text(results.places.len(), cx);
            row = row.child(text(Text::Meta, count, cx).text_color(tk.color.text_3).flex_1());
        }
        for (on, glyph) in [(true, Icon::Check), (false, Icon::Minus)] {
            let (key, enabled) = bulk(results.progress, on);
            let button = icon_button(key.0, t(cx, key), icon(glyph.path(), 13., tk.color.text_2), 26., cx)
                .on_press_unless(!enabled, cx.listener(move |sidebar, _, window, cx| sidebar.confirm_found(None, on, window, cx)));
            row = row.child(button.tipped());
        }
        row
    }

    /// Back to the tree under the group's crumb; ON MAP for the whole group and SHOW ONLY THIS.
    fn group_bar(&self, board: &Board, at: (usize, usize), cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let group = board.layers.group(at);
        let shown = !board.saved.view().hides(&group.id);
        let back = pressable("map-back", t(cx, key::MAP_BACK), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .flex_1()
            .min_w_0()
            .justify_start()
            .px(tk.u(1.5))
            .gap(tk.u(1.5))
            .child(icon(Icon::ChevronLeft.path(), 12., tk.color.text_3))
            .child(clipped("map-crumb", Text::Tag, kind(&board.layers, at)).min_w_0().text_color(tk.color.text_2))
            .on_press(cx.listener(|sidebar, _, window, cx| sidebar.open_group(None, window, cx)));
        let (id, only) = (group.id.clone(), group.id.clone());
        let on_map =
            switch("map-on-map", t(cx, key::MAP_ON_MAP), shown, cx).size(Size::Sm).on_press(cx.listener(move |sidebar, _, _, cx| {
                sidebar.board.update(cx, |board, cx| board.filter(|view| view.hide(&id, !view.hides(&id)), cx))
            }));
        let only = button("map-view-show-only", t(cx, key::MAP_VIEW_SHOW_ONLY), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(
            cx.listener(move |sidebar, _, _, cx| {
                sidebar.board.update(cx, |board, cx| {
                    board.views(|saved, layers| saved.view_mut().show_only(std::slice::from_ref(&only), layers), cx)
                })
            }),
        );
        let controls = h_flex()
            .pl(tk.u(1.5))
            .gap(tk.u(2.))
            .child(text(Text::Label, t(cx, key::MAP_ON_MAP), cx).text_color(tk.color.text_3))
            .child(on_map)
            .child(div().flex_1())
            .child(only);
        // While the packs on change the group: ALL or only what they change.
        let packs = (group.diff != GroupDiff::default() || board.packs_only()).then(|| {
            let (picked, options) = (self.board.clone(), [t(cx, key::MAP_LIST_ALL), t(cx, key::MAP_LIST_FROM_PACKS)]);
            let pick = move |at, _: &mut Window, cx: &mut App| picked.update(cx, |board, cx| board.set_packs_only(at == 1, cx));
            segmented("map-from-packs", t(cx, key::MAP_LIST_WHICH), options, usize::from(board.packs_only()), pick).pl(tk.u(1.5))
        });
        v_flex().px(tk.u(2.)).pt(tk.u(2.)).gap(tk.u(1.)).child(h_flex().child(back)).child(controls).children(packs)
    }

    fn teleportable(&self, board: &Board, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let (name, on) = (t(cx, key::MAP_TELEPORTABLE_ONLY), board.saved.view().filters.teleport_only);
        let row = list_row("map-teleportable", false, cx)
            .h(px(30.))
            .px(tk.u(3.5))
            .gap(tk.u(2.5))
            .child(checkbox("map-teleportable-box", name.clone(), on, cx))
            .child(clipped("map-teleportable-name", Text::Label, name.clone()).min_w_0().text_color(tk.color.text_2));
        control(row, Aria::CheckBox, name, cx).aria_toggled(on.into()).on_press(cx.listener(|sidebar, _, _, cx| {
            sidebar.board.update(cx, |board, cx| board.filter(|view| view.filters.teleport_only ^= true, cx))
        }))
    }
}

/// FOUND (in the open group), how many of how many and the share, over a bar.
fn progress(board: &Board, Tally { found, total }: Tally, cx: &App) -> Div {
    let tk = tokens(cx);
    let percent = (found * 100 + total / 2).checked_div(total).unwrap_or(0);
    let label = match board.scoped_group() {
        Some(group) => tf(cx, key::MAP_FOUND_IN, &[("group", Arg::Str(&group.name))]),
        None => t(cx, key::MAP_FOUND_COUNT),
    };
    let share = if total == 0 { 0. } else { found as f32 / total as f32 };
    let numbers = h_flex()
        .flex_none()
        .gap(tk.u(1.5))
        .child(text(Text::Code, format!("{found} / {total}"), cx).text_color(if found > 0 { tk.color.accent.ink } else { tk.color.text_3 }))
        .child(text(Text::Code, tf(cx, key::MAP_FOUND_PERCENT, &[("percent", Arg::Num(percent as f64))]), cx).text_color(tk.color.text_3));
    v_flex()
        .gap(tk.u(1.5))
        .px(tk.u(3.5))
        .pt(tk.u(2.5))
        .pb(tk.u(2.5))
        .child(
            h_flex()
                .justify_between()
                .gap(tk.u(2.))
                .child(clipped("map-progress-name", Text::Meta, label.clone()).min_w_0().text_color(tk.color.text_3))
                .child(numbers),
        )
        .child(progress_bar("map-progress", label, share).h(px(3.)))
}
