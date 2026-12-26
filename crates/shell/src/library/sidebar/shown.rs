//! The filtered rows and their heights. The viewport borrows the same sizes until the list or its geometry changes.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Context, IntoElement, MouseButton, Pixels, Size, Window,
    component::{h_flex, scroll::ScrollableElement, v_flex, v_virtual_list},
    div,
    prelude::*,
    px, size,
};
use tweak_ui::{tokens, widgets::scroll_area};

use super::{
    CELL, Shape, Sidebar,
    entries::HIDDEN,
    row::{TITLE, section_title},
};
use crate::ui::{key, text::t};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Inset,
    Title {
        section: usize,
        count: usize,
    },
    Rule,
    /// Numbered across both sections before filtering.
    Entry {
        section: usize,
        at: usize,
        number: usize,
    },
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
        match item {
            Item::Inset => self.top,
            Item::Title { .. } => px(TITLE),
            Item::Rule => self.rule,
            Item::Entry { .. } => self.row,
        }
    }
}

#[derive(Default)]
pub(super) struct Shown {
    layout: Layout,
    items: Vec<Item>,
    sizes: Rc<Vec<Size<Pixels>>>,
    pub(super) matches: usize,
    /// Hidden games the list leaves out: neither asked for nor searched.
    pub(super) left_out: usize,
    trainer_filtered: bool,
}

impl Shown {
    fn measure(&mut self, layout: Layout) {
        self.layout = layout;
        self.sizes = Rc::new(self.items.iter().map(|&item| size(px(0.), layout.height(item))).collect());
    }
}

fn items<T>(sections: &[Vec<T>], keep: impl Fn(&T) -> bool, rail: bool) -> (Vec<Item>, usize) {
    // The list measures item zero even when scrolled away. Measure the inset, never a game or its art.
    let mut items = vec![Item::Inset];
    let (mut matches, mut first) = (0, 1);
    for (section, entries) in sections.iter().enumerate() {
        let start = items.len();
        let kept = entries.iter().enumerate().filter(|(_, entry)| rail || keep(entry));
        items.extend(kept.map(|(at, _)| Item::Entry { section, at, number: first + at }));
        first += entries.len();
        let count = items.len() - start;
        if count == 0 {
            continue;
        }
        if rail && matches > 0 {
            items.insert(start, Item::Rule);
        } else if !rail && (section == HIDDEN || !sections[0].is_empty()) {
            items.insert(start, Item::Title { section, count });
        }
        matches += count;
    }
    (items, matches)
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
        (self.shown.items, self.shown.matches) = items(sections, |entry| self.search(entry).contains(query), rail);
        self.shown.trainer_filtered = self.shown.matches == 0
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
        if self.shown.matches == 0 {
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
        let list = v_virtual_list(cx.entity(), "game-rows", self.shown.sizes.clone(), move |view, range, window, cx| {
            let mut rows: Vec<_> = view.shown.items[range].iter().map(|&item| view.item(item, layout, window, cx)).collect();
            // Only mounted controls are tab stops. Reveal one more row on either side of a keyboard focus request.
            if window.last_input_was_keyboard()
                && let Some(last) = rows.pop()
            {
                let last = div().size_full().child(last).on_children_prepainted(move |_, window, _| {
                    if let Some(mut target) = window.take_autoscroll() {
                        let room = window.content_mask().bounds.size.height - target.size.height;
                        let margin = layout.row.min(room.max(px(0.)) / 2.);
                        target.origin.y -= margin;
                        target.size.height += margin * 2.;
                        window.request_autoscroll(target);
                    }
                });
                rows.push(last.into_any_element());
            }
            rows
        })
        .track_scroll(&self.scroll)
        .pb(tk.u(3.));
        area.child(list).vertical_scrollbar(&self.scroll).into_any_element()
    }

    fn item(&self, item: Item, layout: Layout, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let height = layout.height(item);
        match item {
            Item::Inset => div().w_full().h(height).into_any_element(),
            Item::Title { section, count } => {
                let name = [key::LIBRARY_FAVORITES, key::LIBRARY_GAMES, key::LIBRARY_HIDDEN][section];
                section_title(t(cx, name), count, height, cx).into_any_element()
            }
            Item::Rule => h_flex()
                .w_full()
                .h(height)
                .justify_center()
                .child(div().w(px(CELL)).border_t_1().border_color(tokens(cx).color.stroke_1))
                .into_any_element(),
            Item::Entry { section, at, number } => self.row(&self.sections[section][at], number, layout.rail, height, window, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Item::*, *};

    fn of(favorites: &[&str], games: &[&str], query: &str, rail: bool) -> (Vec<Item>, usize) {
        items(&[favorites.to_vec(), games.to_vec()], |name| name.contains(query), rail)
    }

    #[test]
    fn filtering_keeps_original_numbers_and_counts_only_matching_games() {
        assert_eq!(
            of(&[], &["ark", "cube"], "", false).0,
            [Inset, Entry { section: 1, at: 0, number: 1 }, Entry { section: 1, at: 1, number: 2 }]
        );
        let (items, matches) = of(&["zeta"], &["ark", "arc", "cube"], "ar", false);
        assert_eq!(
            items,
            [Inset, Title { section: 1, count: 2 }, Entry { section: 1, at: 0, number: 2 }, Entry { section: 1, at: 1, number: 3 }]
        );
        assert_eq!(matches, 2);
        assert_eq!(of(&["zeta"], &["ark"], "qq", false), (vec![Inset], 0));
    }

    #[test]
    fn hidden_games_come_last_under_a_title_of_their_own() {
        let sections = [vec![], vec!["ark"], vec!["cube"]];
        let (shown, matches) = items(&sections, |_| true, false);
        assert_eq!(
            shown,
            [
                Inset,
                Entry { section: 1, at: 0, number: 1 },
                Title { section: HIDDEN, count: 1 },
                Entry { section: HIDDEN, at: 0, number: 2 }
            ]
        );
        assert_eq!(matches, 2);
    }

    #[test]
    fn rail_ignores_the_query_and_only_separates_nonempty_sections() {
        let (items, matches) = of(&["zeta"], &["ark"], "qq", true);
        assert_eq!(items, [Inset, Entry { section: 0, at: 0, number: 1 }, Rule, Entry { section: 1, at: 0, number: 2 }]);
        assert_eq!(matches, 2);
        assert_eq!(of(&[], &["ark"], "", true).0, [Inset, Entry { section: 1, at: 0, number: 1 }]);
    }

    #[test]
    fn heights_include_the_inset_and_the_rail_rule() {
        for (rail, height, expected) in [(false, 52., vec![4., 26., 52., 26., 52.]), (true, 40., vec![4., 40., 13., 40.])] {
            let layout = Layout { rail, top: px(4.), row: px(height), rule: px(13.) };
            let heights: Vec<_> = of(&["one"], &["two"], "", rail).0.into_iter().map(|item| layout.height(item)).collect();
            assert_eq!(heights, expected.into_iter().map(px).collect::<Vec<_>>());
        }
    }
}
