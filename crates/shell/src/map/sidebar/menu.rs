//! The sidebar's right-click menu: what the row under the press offers, each a command of the board or a dialog. A row
//! names itself (`MenuTarget`) as the press passes it on the way to the sidebar's menu; on no row, the tree's commands.

use std::rc::Rc;

use client::{
    Load,
    map::state::{Hide, Link, Tally, View, pack_of},
};
use gpui_kit::{App, Context, Div, MouseDownEvent, Stateful, WeakEntity, Window, prelude::*};
use i18n::Key;
use model::Map;
use tweak_ui::widgets::{ContextMenu, Item};

use super::{
    Results, Sidebar,
    parts::{bulk, places_text},
    tree::{FoldKey, fold},
};
use crate::{
    map::{
        board::{Board, Place, Target},
        groups::{CategoryEditor, GroupEditor},
    },
    ui::{dialog::ask, key, text::t},
};

/// What a right press was on.
#[derive(Clone)]
pub(super) enum MenuTarget {
    /// A category by its fold key.
    Category(FoldKey),
    Group(Link),
    Place(Place),
    /// A map's pin in HIDDEN PINS.
    Hidden(usize),
    Pack(String),
}

/// The items of `view`'s menu.
struct MenuItems {
    view: WeakEntity<Sidebar>,
    items: Vec<Item>,
}

impl MenuItems {
    /// `item`, whose pick is `act`, told the map shown.
    fn push(&mut self, item: Item, act: impl Fn(&mut Sidebar, Target, &mut Window, &mut Context<Sidebar>) + 'static) {
        self.items.push(item.on_pick_in(&self.view, move |sidebar, window, cx| {
            if let Some(target) = sidebar.board.read(cx).map_target() {
                act(sidebar, target, window, cx);
            }
        }));
    }

    /// `item`, whose pick is a command of the board.
    fn board(&mut self, item: Item, act: impl Fn(&mut Board, &mut Context<Board>) + 'static) {
        self.push(item, move |sidebar, _, _, cx| sidebar.board.update(cx, &act));
    }

    /// `item`, whose pick asks `words` (a title, a question) of `name`, then deletes it by `act`.
    fn delete(
        &mut self,
        item: Item,
        (title, question): (Key, Key),
        name: String,
        act: impl Fn(&mut Board, &Target, &mut Context<Board>) + 'static,
    ) {
        let act = Rc::new(act);
        self.push(item.danger(), move |sidebar, target, window, cx| {
            let (board, act) = (sidebar.board.downgrade(), act.clone());
            let delete = move |_: &mut Window, cx: &mut App| _ = board.update(cx, |board, cx| act(board, &target, cx));
            ask((title, question, key::MAP_DELETE), &name, delete, window, cx);
        });
    }

    /// MARK ALL AS FOUND and CLEAR FOUND, each while it would change `tally`: of a category, or of one of its groups.
    fn found(&mut self, tally: Tally, category: usize, group: Option<usize>, cx: &App) {
        for on in [true, false] {
            let (label, enabled) = bulk(tally, on);
            if enabled {
                let within = Some((category, group));
                self.push(item(label, cx), move |sidebar, _, window, cx| sidebar.confirm_found(within, on, window, cx));
            }
        }
    }

    /// SHOW ALL and HIDE ALL (a group's SHOW and HIDE ON MAP), each while it would change `ids`, then SHOW ONLY THIS.
    fn show(&mut self, ids: Rc<[Link]>, view: &View, cx: &App) {
        let (shown, one) = (ids.iter().filter(|id| !view.hides(id)).count(), ids.len() == 1);
        let mut set = |label, show: bool| {
            let ids = ids.clone();
            self.board(item(label, cx), move |board, cx| board.filter(|view| ids.iter().for_each(|id| view.hide(id, !show)), cx));
        };
        if shown < ids.len() {
            set(if one { key::MAP_GROUP_SHOW } else { key::MAP_SHOW_ALL }, true);
        }
        if shown > 0 {
            set(if one { key::MAP_GROUP_HIDE } else { key::MAP_HIDE_ALL }, false);
        }
        if !ids.is_empty() {
            self.board(item(key::MAP_VIEW_SHOW_ONLY, cx), move |board, cx| {
                board.views(|saved, layers| saved.view_mut().show_only(&ids, layers), cx);
            });
        }
    }
}

fn item(label: Key, cx: &App) -> Item {
    Item::new(t(cx, label))
}

impl Sidebar {
    /// A row's right press: what the menu it opens is for.
    pub(super) fn on_right(row: MenuTarget, cx: &Context<Self>) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |sidebar, _, _, _| sidebar.menu_for = Some(row.clone()))
    }

    /// `body`, with the menu of the row a right press was on.
    pub(super) fn with_menu(&self, body: Stateful<Div>, cx: &Context<Self>) -> ContextMenu {
        let (offered, opened) = (cx.entity(), cx.weak_entity());
        ContextMenu::new(t(cx, key::MAP_ACTIONS), body, move |cx: &App| offered.read(cx).offer(offered.downgrade(), cx)).open(
            self.menu_open,
            move |open, _, cx| {
                _ = opened.update(cx, |sidebar, cx| {
                    sidebar.menu_open = open;
                    if !open {
                        sidebar.menu_for = None;
                    }
                    cx.notify();
                });
            },
        )
    }

    fn offer(&self, view: WeakEntity<Self>, cx: &App) -> Vec<Item> {
        let mut offer = MenuItems { view, items: Vec::new() };
        let board = self.board.read(cx);
        let (Some(results), Load::Ready(map)) = (&self.results, &board.map) else { return offer.items };
        match &self.menu_for {
            Some(MenuTarget::Category(key)) => offer_category(key, board, results, &mut offer, cx),
            Some(MenuTarget::Group(id)) => offer_group(id, board, results, &mut offer, cx),
            Some(MenuTarget::Place(place)) => offer_place(place, map, board, &mut offer, cx),
            Some(MenuTarget::Hidden(index)) => offer_hidden(*index, map, board, &mut offer, cx),
            Some(MenuTarget::Pack(id)) => offer_pack(id, board, &mut offer, cx),
            None => {}
        }
        // On no row, or one gone since the press.
        if offer.items.is_empty() {
            offer.push(item(key::MAP_CATEGORY_NEW, cx), Self::new_category);
            if !self.listing(board) {
                offer.push(item(key::MAP_FOLD_ALL, cx), |sidebar, _, _, cx| sidebar.fold_all(true, cx));
                offer.push(item(key::MAP_UNFOLD_ALL, cx), |sidebar, _, _, cx| sidebar.fold_all(false, cx));
            }
        }
        offer.items
    }

    fn new_category(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let editor = cx.new(|cx| CategoryEditor::new(self.board.clone(), target, window, cx));
        editor.update(cx, |editor, cx| editor.open(window, cx));
    }

    fn edit_category(&mut self, id: &str, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let Some(category) = self.board.read(cx).saved.categories().find(|category| &*category.id == id).cloned() else { return };
        let editor = cx.new(|cx| CategoryEditor::edit(self.board.clone(), target, category, window, cx));
        editor.update(cx, |editor, cx| editor.open(window, cx));
    }

    fn new_group(&mut self, category: Link, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let editor = cx.new(|cx| GroupEditor::new(self.board.clone(), target, Some(category), window, cx));
        editor.update(cx, |editor, cx| editor.open(window, cx));
    }

    fn edit_group(&mut self, id: &str, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let Some(group) = self.board.read(cx).saved.groups().find(|group| &*group.id == id).cloned() else { return };
        let editor = cx.new(|cx| GroupEditor::edit(self.board.clone(), target, group, window, cx));
        editor.update(cx, |editor, cx| editor.open(window, cx));
    }

    fn ask_remove_pack(&mut self, id: &str, name: &str, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let (sidebar, id) = (cx.weak_entity(), id.to_owned());
        let remove = move |window: &mut Window, cx: &mut App| {
            _ = sidebar.update(cx, |sidebar, cx| sidebar.drop_pack(&target, &id, window, cx));
        };
        ask((key::MAP_PACK_REMOVE, key::MAP_PACK_REMOVE_ASK, key::MAP_PACK_REMOVE_YES), name, remove, window, cx);
    }

    pub(super) fn confirm_found(&self, within: Option<(usize, Option<usize>)>, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let (Some(target), Some(results)) = (board.map_target(), &self.results) else { return };
        let changes = results.changes(board, within, on);
        if changes.is_empty() {
            return;
        }
        let name = places_text(changes.len(), cx);
        let (sidebar, snapshot) = (cx.weak_entity(), Rc::downgrade(results));
        let confirm = move |_: &mut Window, cx: &mut App| {
            // A refreshed copy of the same map may reuse indices for other places.
            let Some(snapshot) = snapshot.upgrade() else { return };
            _ = sidebar.update(cx, |sidebar, cx| {
                if sidebar.results.as_ref().is_some_and(|current| Rc::ptr_eq(current, &snapshot)) {
                    sidebar.board.update(cx, |board, cx| {
                        if board.holds_map(&target) {
                            board.set_found(&changes, on, cx);
                        }
                    });
                }
            });
        };
        let (label, _) = bulk(results.progress, on);
        let words = if on { key::MAP_BULK_MARK } else { key::MAP_BULK_CLEAR };
        ask((label, words, label), &name, confirm, window, cx);
    }

    /// FOLD ALL or UNFOLD ALL: every section and category.
    fn fold_all(&mut self, fold_all: bool, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let categories = &board.layers.categories;
        self.folded =
            if fold_all { (0..categories.len()).map(|index| fold(index, &categories[index].id)).collect() } else { Default::default() };
        self.packs_open =
            if fold_all { Default::default() } else { board.saved.packs().iter().map(|pack| pack.about.id.clone()).collect() };
        (self.marks_open, self.regions_open, self.hidden_open) = (!fold_all, !fold_all, !fold_all);
        cx.notify();
    }
}

fn offer_category(key: &FoldKey, board: &Board, results: &Results, offer: &mut MenuItems, cx: &App) {
    let categories = &board.layers.categories;
    let Some(index) = (0..categories.len()).find(|&index| fold(index, &categories[index].id) == *key) else { return };
    let category = &categories[index];
    if category.takes_groups() {
        let id = category.id.clone();
        offer.push(item(key::MAP_GROUP_NEW_HERE, cx), move |sidebar, target, window, cx| sidebar.new_group(id.clone(), target, window, cx));
    }
    offer.show(category.groups.iter().map(|group| group.id.clone()).collect(), board.saved.view(), cx);
    offer.found(results.categories[index].count, index, None, cx);
    if let Some(id) = category.id.mine().map(Rc::<str>::from) {
        let own = id.clone();
        let edit = item(key::MAP_CATEGORY_EDIT, cx).rule();
        offer.push(edit, move |sidebar, target, window, cx| sidebar.edit_category(&own, target, window, cx));
        let words = (key::MAP_CATEGORY_DELETE_TITLE, key::MAP_CATEGORY_DELETE_ASK);
        let delete = item(key::MAP_CATEGORY_DELETE, cx);
        offer.delete(delete, words, category.name.clone(), move |board, target, cx| board.delete_category(target, &id, cx));
    }
}

fn offer_group(id: &Link, board: &Board, results: &Results, offer: &mut MenuItems, cx: &App) {
    let Some(at) = board.layers.at(id) else { return };
    offer.show(Rc::from([id.clone()]), board.saved.view(), cx);
    offer.found(results.groups[at.0][at.1], at.0, Some(at.1), cx);
    if let Some(id) = id.mine().map(Rc::<str>::from) {
        let own = id.clone();
        let edit = item(key::MAP_GROUP_EDIT, cx).rule();
        offer.push(edit, move |sidebar, target, window, cx| sidebar.edit_group(&own, target, window, cx));
        let (words, name) = ((key::MAP_GROUP_DELETE_TITLE, key::MAP_GROUP_DELETE_ASK), board.layers.group(at).name.clone());
        offer.delete(item(key::MAP_GROUP_DELETE, cx), words, name, move |board, target, cx| board.delete_group(target, &id, cx));
    }
}

fn offer_place(place: &Place, map: &Map, board: &Board, offer: &mut MenuItems, cx: &App) {
    let Some(pin) = board.locate(place) else { return };
    let (found, to) = (place.clone(), place.clone());
    let mark = item(if pin.found { key::MAP_MARK_UNFOUND } else { key::MAP_MARK_FOUND }, cx);
    offer.board(mark, move |board, cx| board.toggle_found(&found, cx));
    if board.teleports(map) {
        let teleport = item(key::MAP_TELEPORT, cx).disabled(!board.can_teleport_to(place));
        offer.board(teleport, move |board, cx| board.teleport_to(&to, cx));
    }
    match place {
        &Place::Map(index) if board.layers.hider(index) == Hide::Packs => {
            offer.board(item(key::MAP_PIN_SHOW_ANYWAY, cx).rule(), move |board, cx| board.show_anyway(index, cx));
        }
        &Place::Map(index) => {
            offer.board(item(key::MAP_PIN_HIDE, cx).rule(), move |board, cx| board.toggle_hidden(index, cx));
            offer.board(item(key::MAP_PIN_OVERRIDE, cx), move |board, cx| board.override_pin(index, cx));
        }
        Place::Mine(id) if pack_of(id).is_some() => {
            let id = id.clone();
            offer.board(item(key::MAP_PIN_COPY, cx).rule(), move |board, cx| board.adopt_mark(&id, cx));
        }
        Place::Mine(id) => {
            let name = Some(pin.name.trim()).filter(|name| !name.is_empty());
            let name = name.map_or_else(|| t(cx, key::MAP_MY_PIN).to_string(), str::to_owned);
            let (id, words) = (id.clone(), (key::MAP_DELETE_PIN, key::MAP_PIN_DELETE_ASK));
            offer.delete(item(key::MAP_PIN_DELETE, cx).rule(), words, name, move |board, _, cx| board.delete_mark(&id, cx));
        }
    }
}

/// SHOW ANYWAY while a pack hides it too (it shows it whoever hides it), else SHOW THIS PIN.
fn offer_hidden(index: usize, map: &Map, board: &Board, offer: &mut MenuItems, cx: &App) {
    if board.saved.pack_hides(&map.pins[index].id) {
        offer.board(item(key::MAP_PIN_SHOW_ANYWAY, cx), move |board, cx| board.show_anyway(index, cx));
    } else if board.layers.hides(index) {
        offer.board(item(key::MAP_PIN_UNHIDE, cx), move |board, cx| board.toggle_hidden(index, cx));
    }
}

fn offer_pack(id: &str, board: &Board, offer: &mut MenuItems, cx: &App) {
    let Some(pack) = board.saved.pack(id) else { return };
    let (toggled, shown, removed, name) = (id.to_owned(), id.to_owned(), id.to_owned(), pack.about.name.clone());
    let toggle = item(if board.saved.pack_on(id) { key::MAP_PACK_TURN_OFF } else { key::MAP_PACK_TURN_ON }, cx);
    offer.board(toggle, move |board, cx| board.toggle_pack(&toggled, cx));
    offer.push(item(key::MAP_PACK_DETAILS, cx), move |sidebar, _, window, cx| sidebar.show_details(&shown, window, cx));
    if board.can_compare(id) {
        offer.board(item(key::MAP_PACK_COMPARE, cx), Board::start_compare);
    }
    let remove = item(key::MAP_PACK_REMOVE_MENU, cx).danger().rule();
    offer.push(remove, move |sidebar, target, window, cx| sidebar.ask_remove_pack(&removed, &name, target, window, cx));
}
