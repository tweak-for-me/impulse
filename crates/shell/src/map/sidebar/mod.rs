//! Left of the map: the search, the view, the places tabs and the found progress over either the tree (the user's pins,
//! the hidden ones, regions, the categories and their groups) or a list: an open group's places, or what the search
//! finds. A view of its own: what moves on the map does not rebuild it.

mod head;
mod hidden;
mod list;
mod marks;
mod menu;
mod packs;
mod parts;
mod results;
mod tree;

use std::{collections::HashSet, rc::Rc, sync::Arc};

use gpui_kit::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, RenderImage, Subscription, Window,
    component::{
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::*,
};
use tweak_ui::{
    tokens,
    widgets::{Edge, anchor, bar},
};

use super::{
    Maps,
    board::{Board, BoardEvent},
    markers::Images,
    screen::MapScreen,
    views::ViewPicker,
};
use crate::{
    Load,
    ui::{
        Look, anchor,
        art::drop_images,
        key,
        select::Picker,
        text::{Texts, t},
    },
};
use results::Results;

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
    results: Option<Rc<Results>>,
    flat: bool,
    manage: bool,
    shown: usize,
    // The player moved: a list by distance is ordered again.
    resort: bool,
    images: Images,
    // Images to drop from the atlas when the sidebar is next drawn.
    stale: Vec<Arc<RenderImage>>,
}

impl Sidebar {
    pub fn new(maps: Entity<Maps>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let board = maps.read(cx).board().clone();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t(cx, key::MAP_SEARCH)));
        cx.subscribe(&search, Self::search_event).detach();
        let relabel = cx.observe_global_in::<Texts>(window, |sidebar, window, cx| {
            sidebar.reword();
            sidebar.relabel(window, cx);
        });
        cx.observe_in(&board, window, Self::board_changed).detach();
        cx.observe_global::<Look>(|sidebar, _| sidebar.stale.extend(sidebar.images.clear())).detach();
        cx.subscribe_in(&board, window, Self::board_event).detach();
        let focus = cx.focus_handle();
        let views = cx.new(|cx| ViewPicker::new(board.clone(), focus.clone(), cx));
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
            results: None,
            flat: false,
            manage: false,
            shown: list::SHOWN,
            resort: false,
            images: Images::default(),
            stale: Vec::new(),
        }
    }

    fn search_event(&mut self, search: Entity<InputState>, event: &InputEvent, cx: &mut Context<Self>) {
        if matches!(event, InputEvent::Change) {
            let query = search.read(cx).value().clone();
            self.manage = false;
            self.board.update(cx, |board, cx| board.set_query(&query, cx));
        }
    }

    fn board_changed(&mut self, board: Entity<Board>, window: &mut Window, cx: &mut Context<Self>) {
        if board.read(cx).scope().is_some() != self.labeled {
            self.relabel(window, cx);
        }
        cx.notify();
    }

    fn board_event(&mut self, board: &Entity<Board>, event: &BoardEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            BoardEvent::Installed { first, .. } => {
                self.stale.extend(self.images.clear());
                // A menu's row holds the old copy's indexes.
                if self.menu_open {
                    window.focus(&self.focus, cx);
                }
                self.invalidate();
                (self.menu_for, self.menu_open) = (None, false);
                if *first {
                    self.manage = false;
                    self.flat = false;
                    self.folded.clear();
                }
            }
            // Distances are the player's: a list shows them, and Nearest orders by them.
            BoardEvent::Moved { fix } if self.listing(board.read(cx)) => {
                self.resort |= *fix && MapScreen::get(cx).nearest;
                cx.notify();
            }
            BoardEvent::Selected => {
                if let Some(listed) = &mut self.listed {
                    listed.selection_changed();
                }
                if let Some(results) = &self.results {
                    results.current.set(None);
                }
            }
            BoardEvent::Relisted if !board.read(cx).searching() => self.listed = None,
            event if event.changes_places() => self.invalidate(),
            _ => {}
        }
    }

    pub fn focus_search(&self, window: &mut Window, cx: &mut App) {
        self.search.update(cx, |search, cx| search.focus(window, cx));
    }

    pub fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
    }

    fn invalidate(&mut self) {
        self.listed = None;
        self.results = None;
    }

    pub fn close_popover(&self, window: &mut Window, cx: &mut App) {
        self.views.update(cx, |views, cx| views.close_popover(window, cx));
    }

    pub fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_popover(window, cx);
        self.invalidate();
        self.stale.extend(self.images.clear());
        drop_images(self.stale.drain(..), window);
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

    fn listing(&self, board: &Board) -> bool {
        self.flat || board.scope().is_some()
    }

    /// Group `at`'s list, `None` the tree.
    fn open_group(&mut self, at: Option<(usize, usize)>, window: &mut Window, cx: &mut Context<Self>) {
        // The pressed cell, chip or back button is gone with the old list: the map's keys must still reach the map.
        if self.has_focus(window, cx) && !self.search.focus_handle(cx).is_focused(window) {
            window.focus(&self.focus, cx);
        }
        self.board.update(cx, |board, cx| board.set_scope(at, cx));
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| {
            search.set_value("", window, cx);
            search.focus(window, cx);
        });
        self.board.update(cx, |board, cx| board.set_query("", cx));
    }

    fn relabel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.labeled = self.board.read(cx).scope().is_some();
        let placeholder = t(cx, if self.labeled { key::MAP_SEARCH_IN } else { key::MAP_SEARCH });
        self.search.update(cx, |search, cx| search.set_placeholder(placeholder, window, cx));
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        drop_images(self.stale.drain(..), window);
        let tk = tokens(cx);
        let board = self.board.clone();
        let board = board.read(cx);
        let (head, body) = match &board.map {
            Load::Ready(map) => {
                let results = self.results.get_or_insert_with(|| Rc::new(Results::new(map, board))).clone();
                let head = self.head(map, board, &results, cx);
                let body =
                    if self.listing(board) { self.list(map, board, &results, window, cx) } else { self.tree(map, board, &results, cx) };
                (head, body)
            }
            _ => (Vec::new(), Vec::new()),
        };
        // The rows keep their heights in one column that never shrinks: the scroll takes what is left.
        let scroll =
            v_flex().id("map-sidebar").flex_1().min_h_0().overflow_y_scroll().child(v_flex().flex_none().pb(tk.u(2.5)).children(body));
        let scroll = match &board.map {
            Load::Ready(_) => anchor(anchor::MAP_TREE, self.with_menu(scroll, cx)).into_any_element(),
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
