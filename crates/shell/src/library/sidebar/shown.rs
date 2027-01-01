//! A section heading shares the first game's slot so Tab always has a game on either side.

use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, IntoElement, MouseButton, Pixels, Window,
    component::{h_flex, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    tokens,
    widgets::{RowOffsets, scroll_area},
};

use super::{
    CELL, Shape, Sidebar,
    entries::HIDDEN,
    row::{TITLE, section_title},
};
use crate::ui::{key, text::t};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Head {
    None,
    Title(usize),
    Rule,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Item {
    section: usize,
    at: usize,
    /// Numbered across sections before filtering.
    number: usize,
    head: Head,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Layout {
    rail: bool,
    top: Pixels,
    row: Pixels,
    rule: Pixels,
}

impl Layout {
    fn height(self, item: Item) -> Pixels {
        self.row
            + match item.head {
                Head::None => px(0.),
                Head::Title(_) => px(TITLE),
                Head::Rule => self.rule,
            }
    }
}

#[derive(Default)]
pub(super) struct Shown {
    layout: Layout,
    items: Vec<Item>,
    offsets: RowOffsets,
    /// Hidden games the list leaves out: neither asked for nor searched.
    pub(super) left_out: usize,
    trainer_filtered: bool,
}

impl Shown {
    pub(super) fn matches(&self) -> usize {
        self.items.len()
    }

    fn measure(&mut self, layout: Layout) {
        self.layout = layout;
        self.offsets = RowOffsets::new(self.items.iter().map(|&item| layout.height(item)));
    }
}

fn items<T>(sections: &[Vec<T>], keep: impl Fn(&T) -> bool, rail: bool) -> Vec<Item> {
    let mut items = Vec::new();
    let mut first = 1;
    for (section, entries) in sections.iter().enumerate() {
        let start = items.len();
        let kept = entries.iter().enumerate().filter(|(_, entry)| rail || keep(entry));
        items.extend(kept.map(|(at, _)| Item { section, at, number: first + at, head: Head::None }));
        first += entries.len();
        let count = items.len() - start;
        if count == 0 {
            continue;
        }
        if rail && start > 0 {
            items[start].head = Head::Rule;
        } else if !rail && (section == HIDDEN || !sections[0].is_empty()) {
            items[start].head = Head::Title(count);
        }
    }
    items
}

impl Sidebar {
    fn layout(&self, rail: bool, cx: &App) -> Layout {
        let tk = tokens(cx);
        let top = tk.u(if rail { 2.5 } else { 1. });
        Layout { rail, top, row: self.row_height(rail), rule: px(1.) + tk.u(1.5) * 2. }
    }

    pub(super) fn refilter(&mut self, cx: &App) {
        let rail = self.shape(cx) == Shape::Rail;
        let query = &self.query;
        let all = self.listing.show_hidden || !(rail || query.is_empty());
        self.shown.left_out = if all { 0 } else { self.sections[HIDDEN].len() };
        let sections = if all { &self.sections[..] } else { &self.sections[..HIDDEN] };
        self.shown.items = items(sections, |entry| self.search(entry).contains(query), rail);
        self.shown.trainer_filtered = self.shown.items.is_empty()
            && self.listing.trainer_only
            && (rail || query.is_empty() || self.library.read(cx).games().iter().any(|game| game.search.contains(query)));
        self.shown.measure(self.layout(rail, cx));
    }

    /// A resize, tour or change of lead can switch to the rail, which ignores the query.
    pub(super) fn reshape(&mut self, cx: &mut Context<Self>) {
        if self.shown.layout.rail != (self.shape(cx) == Shape::Rail) {
            self.refilter(cx);
        }
        cx.notify();
    }

    pub(super) fn list(&mut self, rail: bool, total: usize, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let layout = self.layout(rail, cx);
        if self.shown.layout != layout {
            self.shown.measure(layout);
        }
        if self.shown.items.is_empty() {
            let none = (total > 0).then(|| self.no_matches(rail, self.shown.trainer_filtered, cx));
            return scroll_area("games")
                .flex_1()
                .when(!rail, |area| area.on_mouse_down(MouseButton::Right, Self::on_right_off(cx)))
                .child(v_flex().pt(layout.top).pb(tk.u(3.)).when(rail, |area| area.items_center()).children(none))
                .into_any_element();
        }
        let area = v_flex()
            .id("games")
            .relative()
            .flex_1()
            .min_h_0()
            .when(!rail, |area| area.on_mouse_down(MouseButton::Right, Self::on_right_off(cx)));
        let (keys, view) = (cx.entity(), cx.entity());
        let list = self.shown.offsets.windowed(
            v_flex().id("game-rows").size_full().pt(layout.top).pb(tk.u(3.)),
            &self.scroll,
            move |i, cx| {
                let view = keys.read(cx);
                let item = view.shown.items[i];
                ElementId::Integer(view.entry_key(&view.sections[item.section][item.at]))
            },
            move |i, window, cx| view.update(cx, |view, cx| view.item(view.shown.items[i], layout, window, cx)),
        );
        area.child(list).vertical_scrollbar(&self.scroll).into_any_element()
    }

    fn item(&self, item: Item, layout: Layout, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Item { section, at, number, head } = item;
        let slot = v_flex();
        let slot = match head {
            Head::None => slot,
            Head::Title(count) => {
                let name = [key::LIBRARY_FAVORITES, key::LIBRARY_GAMES, key::LIBRARY_HIDDEN][section];
                slot.child(section_title(t(cx, name), count, px(TITLE), cx))
            }
            Head::Rule => slot.child(
                h_flex().h(layout.rule).flex_none().justify_center().child(div().w(px(CELL)).h(px(1.)).bg(tokens(cx).color.stroke_1)),
            ),
        };
        slot.child(self.row(&self.sections[section][at], number, layout.rail, layout.row, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(favorites: &[&str], games: &[&str], query: &str, rail: bool) -> Vec<Item> {
        items(&[favorites.to_vec(), games.to_vec()], |name| name.contains(query), rail)
    }

    #[test]
    fn filtering_keeps_original_numbers_and_counts_only_matching_games() {
        assert_eq!(of(&[], &["ark", "cube"], "", false)[0].head, Head::None);
        assert_eq!(
            of(&["zeta"], &["ark", "arc", "cube"], "ar", false),
            [Item { section: 1, at: 0, number: 2, head: Head::Title(2) }, Item { section: 1, at: 1, number: 3, head: Head::None },]
        );
        assert!(of(&["zeta"], &["ark"], "qq", false).is_empty());
    }

    #[test]
    fn hidden_games_come_last_under_a_title_of_their_own() {
        let sections = [vec![], vec!["ark"], vec!["cube"]];
        assert_eq!(
            items(&sections, |_| true, false),
            [Item { section: 1, at: 0, number: 1, head: Head::None }, Item { section: HIDDEN, at: 0, number: 2, head: Head::Title(1) },]
        );
        assert_eq!(items(&sections, |name| *name == "cube", false)[0].head, Head::Title(1));
    }

    #[test]
    fn rail_ignores_the_query_and_only_separates_nonempty_sections() {
        assert_eq!(
            of(&["zeta"], &["ark"], "qq", true),
            [Item { section: 0, at: 0, number: 1, head: Head::None }, Item { section: 1, at: 0, number: 2, head: Head::Rule },]
        );
        assert_eq!(of(&[], &["ark"], "", true)[0].head, Head::None);
    }

    #[test]
    fn the_first_row_includes_its_title_or_rule() {
        for (rail, height, expected) in [(false, 52., [78., 78.]), (true, 40., [40., 53.])] {
            let layout = Layout { rail, top: px(4.), row: px(height), rule: px(13.) };
            let heights: Vec<_> = of(&["one"], &["two"], "", rail).into_iter().map(|item| layout.height(item)).collect();
            assert_eq!(heights, expected.map(px));
        }
    }
}
