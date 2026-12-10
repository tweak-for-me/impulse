//! Left of the map: the search, the view, the places tabs and the found progress over either the tree (the user's pins,
//! the hidden ones, regions, the categories and their groups) or a list: an open group's places, or what the search
//! finds. A view of its own: what moves on the map does not rebuild it.

mod head;
mod hidden;
mod list;
mod marks;
mod menu;
mod packs;
mod tree;

use std::{collections::HashSet, sync::Arc};

use client::map::state::{GroupDiff, Hide, Pack, Tally};
use gpui_kit::{
    App, ClickEvent, Context, Div, ElementId, Entity, FocusHandle, Focusable, IntoElement, Render, RenderImage, Role as Aria, SharedString,
    Stateful, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use model::Map;
use tweak_ui::{
    Text, tokens,
    widgets::{Check, Checkbox, Edge, Press, anchor, bar, clipped, control, icon, list_row, text},
};

use super::{
    Maps,
    board::{Board, BoardEvent},
    markers::Images,
    views::ViewPicker,
};
use crate::{
    Load,
    ui::{
        Look, anchor,
        assets::Icon,
        key,
        select::Picker,
        text::{Texts, t},
    },
};

pub const WIDTH: f32 = 320.;
const ICON: f32 = 16.;

pub struct Sidebar {
    board: Entity<Board>,
    search: Entity<InputState>,
    // The search's placeholder, in the user's language and for a group while one is open (`labeled`).
    _relabel: Subscription,
    labeled: bool,
    // Kept inside the sidebar when a press takes away the control it was on.
    focus: FocusHandle,
    folded: HashSet<tree::FoldKey>,
    regions_open: bool,
    marks_open: bool,
    hidden_open: bool,
    // Packs folded open, and the one whose REMOVE PACK was pressed once, by id.
    packs_open: HashSet<String>,
    removing: Option<String>,
    // The right-click menu: open, and the row it is for.
    menu_open: bool,
    menu_for: Option<menu::MenuTarget>,
    views: Entity<ViewPicker>,
    // The list's places, made again when what shows changes, and how many of them are drawn.
    listed: Option<list::Listed>,
    shown: usize,
    // The list is ordered by distance from the player, and ordered again as the player moves.
    nearest: bool,
    resort: bool,
    images: Images,
    // Images to drop from the atlas when the sidebar is next drawn.
    stale: Vec<Arc<RenderImage>>,
}

impl Sidebar {
    pub fn new(maps: Entity<Maps>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let board = maps.read(cx).board().clone();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t(cx, key::MAP_SEARCH)));
        cx.subscribe(&search, |sidebar, search, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let query = search.read(cx).value().trim().to_lowercase();
                sidebar.board.update(cx, |board, cx| board.set_query(query, cx));
            }
        })
        .detach();
        let relabel = cx.observe_global_in::<Texts>(window, |sidebar, window, cx| {
            sidebar.reword();
            sidebar.relabel(window, cx);
        });
        cx.observe_in(&board, window, |sidebar, board, window, cx| {
            if board.read(cx).scope().is_some() != sidebar.labeled {
                sidebar.relabel(window, cx);
            }
            cx.notify();
        })
        .detach();
        cx.observe_global::<Look>(|sidebar, _| sidebar.stale.extend(sidebar.images.clear())).detach();
        cx.subscribe_in(&board, window, |sidebar, _, event: &BoardEvent, window, cx| match event {
            BoardEvent::Installed { first, .. } => {
                sidebar.stale.extend(sidebar.images.clear());
                // A menu's row holds the old copy's indexes.
                if sidebar.menu_open {
                    window.focus(&sidebar.focus, cx);
                }
                (sidebar.listed, sidebar.menu_for, sidebar.menu_open) = (None, None, false);
                if *first {
                    sidebar.folded.clear();
                }
            }
            // Distances are the player's: a list shows them, and Nearest orders by them.
            BoardEvent::Moved { fix } => {
                let board = sidebar.board.read(cx);
                if board.scope().is_some() || board.searching() {
                    sidebar.resort |= *fix && sidebar.nearest;
                    cx.notify();
                }
            }
            // A pin given a position may now pass TELEPORTABLE ONLY.
            BoardEvent::Filtered | BoardEvent::MarkDeleted | BoardEvent::MarkMoved | BoardEvent::Relisted => sidebar.listed = None,
            _ => {}
        })
        .detach();
        let focus = cx.focus_handle();
        let views = cx.new(|_| ViewPicker::new(board.clone(), focus.clone()));
        Self {
            board,
            search,
            _relabel: relabel,
            labeled: false,
            focus,
            folded: HashSet::new(),
            regions_open: false,
            marks_open: true,
            hidden_open: false,
            packs_open: HashSet::new(),
            removing: None,
            menu_open: false,
            menu_for: None,
            views,
            listed: None,
            shown: list::SHOWN,
            nearest: false,
            resort: false,
            images: Images::default(),
            stale: Vec::new(),
        }
    }

    pub fn focus_search(&self, window: &mut Window, cx: &mut App) {
        self.search.update(cx, |search, cx| search.focus(window, cx));
    }

    pub fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
    }

    pub fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.views.update(cx, |views, cx| views.close_popover(window, cx));
        self.listed = None;
        self.stale.extend(self.images.clear());
        for image in self.stale.drain(..) {
            let _ = window.drop_image(image);
        }
    }

    /// Escape's step here: out of a group's list, else out of a search; false when neither is open.
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.board.read(cx).scope().is_some() {
            self.open_group(None, window, cx);
        } else if !self.search.read(cx).value().is_empty() {
            self.clear_search(window, cx);
        } else {
            return false;
        }
        true
    }

    /// Group `at`'s list, `None` the tree; the search starts over.
    fn open_group(&mut self, at: Option<(usize, usize)>, window: &mut Window, cx: &mut Context<Self>) {
        // The pressed cell, chip or back button is gone with the old list: the map's keys must still reach the map.
        if self.has_focus(window, cx) && !self.search.focus_handle(cx).is_focused(window) {
            window.focus(&self.focus, cx);
        }
        self.search.update(cx, |search, cx| search.set_value("", window, cx));
        self.board.update(cx, |board, cx| board.set_scope(at, cx));
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| {
            search.set_value("", window, cx);
            search.focus(window, cx);
        });
        self.board.update(cx, |board, cx| board.set_query(String::new(), cx));
    }

    fn relabel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.labeled = self.board.read(cx).scope().is_some();
        let placeholder = t(cx, if self.labeled { key::MAP_SEARCH_IN } else { key::MAP_SEARCH });
        self.search.update(cx, |search, cx| search.set_placeholder(placeholder, window, cx));
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for image in self.stale.drain(..) {
            let _ = window.drop_image(image);
        }
        let tk = tokens(cx);
        let board = self.board.clone();
        let board = board.read(cx);
        let (head, body) = match &board.map {
            Load::Ready(map) if listing(board) => (self.head(map, board, cx), self.list(map, board, window, cx)),
            Load::Ready(map) => (self.head(map, board, cx), self.tree(map, board, window, cx)),
            _ => (Vec::new(), Vec::new()),
        };
        // The rows keep their heights in one column that never shrinks: the scroll takes what is left.
        let scroll =
            v_flex().id("map-sidebar").flex_1().min_h_0().overflow_y_scroll().child(v_flex().flex_none().pb(tk.u(2.5)).children(body));
        let scroll = match &board.map {
            Load::Ready(map) => anchor(anchor::MAP_TREE, self.with_menu(scroll, map, board, cx)).into_any_element(),
            _ => scroll.into_any_element(),
        };
        bar(Edge::Right, cx)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .child(self.search_row(board, cx))
            .children(head)
            .child(scroll)
    }
}

/// The sidebar lists places (an open group's, a search's) in place of its tree.
fn listing(board: &Board) -> bool {
    board.scope().is_some() || board.searching()
}

fn tally(Tally { found, total }: Tally) -> String {
    if found > 0 { format!("{found}/{total}") } else { total.to_string() }
}

/// A header's or a row's count.
fn note(words: String, cx: &App) -> Div {
    text(Text::Meta, words, cx).text_color(tokens(cx).color.text_3)
}

/// What the packs on change, as chips: their pins added, the map's they hide.
fn changed(GroupDiff { added, hidden }: GroupDiff, cx: &App) -> Div {
    let tk = tokens(cx);
    let chip = |words: String, color| text(Text::Meta, words, cx).text_color(color);
    h_flex()
        .flex_none()
        .gap(tk.u(1.))
        .when(added > 0, |chips| chips.child(chip(format!("+{added}"), tk.color.accent.ink)))
        .when(hidden > 0, |chips| chips.child(chip(format!("\u{2212}{hidden}"), tk.color.text_3)))
}

/// The pack on that hides the map's pin `index`, when one does.
fn hiding_pack<'a>(board: &'a Board, map: &Map, index: usize) -> Option<&'a Pack> {
    (board.layers.hider(index) == Hide::Packs).then(|| board.saved.hidden_by(&map.pins[index].id).next()).flatten()
}

/// The dot of what holds or is My map's pins.
fn mine_dot(cx: &App) -> Div {
    div().size(px(5.)).flex_none().rounded_full().bg(tokens(cx).color.accent.ink)
}

/// A box over `shown` of `all`.
fn tri(shown: usize, all: usize) -> Check {
    match shown {
        0 => Check::Off,
        shown if shown == all => Check::On,
        _ => Check::Mixed,
    }
}

/// A foldable section's header: an optional box first, then an optional badge, the title, a note and the chevron.
#[expect(clippy::too_many_arguments, reason = "a header's parts and its press")]
pub(super) fn section(
    id: impl Into<ElementId>,
    open: bool,
    badge: Option<Div>,
    title: impl Into<SharedString>,
    note: Div,
    check: Option<Checkbox>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let tk = tokens(cx);
    let (id, title): (ElementId, _) = (id.into(), title.into());
    let fold = div()
        .id(id.clone())
        .flex()
        .items_center()
        .flex_1()
        .min_w_0()
        .h_full()
        .gap(tk.u(2.))
        .children(badge)
        .child(clipped((id.clone(), "title"), Text::Name, title.clone()).flex_1().min_w_0().text_color(tk.color.text_1))
        .child(note)
        .child(icon(
            if open { Icon::ChevronDown } else { Icon::ChevronRight }.path(),
            11.,
            if open { tk.color.accent.ink } else { tk.color.text_3 },
        ));
    let fold = control(fold, Aria::Button, title, cx).aria_expanded(open).on_press(on_toggle);
    // The row lights as a whole; its box and its fold stay two controls side by side.
    list_row((id, "row"), false, cx).h(px(40.)).px(tk.u(3.5)).gap(tk.u(2.5)).children(check).child(fold)
}

#[cfg(test)]
mod tests {
    use tweak_ui::widgets::Check;

    #[test]
    fn a_box_over_some_of_its_items_is_mixed() {
        assert_eq!(super::tri(0, 3), Check::Off);
        assert_eq!(super::tri(2, 3), Check::Mixed);
        assert_eq!(super::tri(3, 3), Check::On);
    }
}
