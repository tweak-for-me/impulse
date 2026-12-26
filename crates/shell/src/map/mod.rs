//! The open game's map: a toolbar over the sidebar, the stage and the card. Each is a view of its own
//! that observes the shared board, so what moves on the map repaints the map alone.

mod board;
mod card;
mod groups;
mod keys;
mod live;
mod maps;
mod markers;
mod minimap;
mod more;
mod packs;
mod panel;
mod pictures;
mod player;
mod screen;
mod sidebar;
mod stage;
mod titles;
mod toolbar;
mod views;
mod words;

use std::rc::Rc;

use client::{map::state::Imported, media::Media, storage::Paths};
use gpui_kit::{
    AnyView, App, Bounds, Context, Entity, EventEmitter, FocusHandle, IntoElement, Pixels, Render, StyleRefinement, Window,
    WindowVisibility,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use model::Ref;
use tweak_ui::{
    Role,
    widgets::{note, toast},
};

use crate::{
    Load,
    library::{Library, LibraryEvent},
    ui::{
        assets::Icon,
        key, say,
        text::{failed, t, tf},
    },
};
use board::{Board, BoardEvent};
pub use board::{MapChange, Spot};
use card::Card;
pub use keys::bind_keys;
use keys::{CONTEXT, CloseMap, FindPlace, NextMedia, PreviousMedia, ToggleSidebar};
pub use live::{Face, LiveMap, Nearby, Picture, Tracking, Walked};
pub use maps::{Maps, MapsEvent, Went};
pub use minimap::Minimap;
use more::More;
use packs::CompareBar;
pub use panel::{map_panel, paneled};
pub use pictures::{KeptPictures, faint, fill, picture};
use screen::MapScreen;
use sidebar::Sidebar;
use stage::Stage;
pub use titles::TitlePicker;
use views::Reminder;
pub use words::reading;
use words::{axis, decimal, group, kind, named_regions, plain, position_text, whole};

const CARD_WIDTH: f32 = 340.;
// Between the map's edges and what floats over it.
const MARGIN: f32 = 12.;
// The stage's buttons at the bottom right. The card ends above their tallest stack: follow, the zoom pair, layers and
// `⋯`, three plates.
const BUTTON: f32 = 34.;
const CONTROLS: f32 = BUTTON * 5. + 16.;

#[derive(Clone)]
pub enum MapEvent {
    Close,
    /// A map is up in the modal.
    Up,
    Tour,
    Download(Option<Rc<str>>),
}

impl EventEmitter<MapEvent> for MapView {}

/// The window's parts of `Maps`.
pub struct MapView {
    maps: Entity<Maps>,
    library: Entity<Library>,
    board: Entity<Board>,
    stage: Entity<Stage>,
    download: Entity<stage::DownloadView>,
    sidebar: Entity<Sidebar>,
    card: Entity<Card>,
    reminder: Entity<Reminder>,
    compare: Entity<CompareBar>,
    more: Entity<More>,
    linker: Entity<TitlePicker>,
    sidebar_open: bool,
    // What was pressed to open it.
    from: Option<Bounds<Pixels>>,
    // In a dock, whose frame closes it.
    docked: bool,
    // The window can be seen: not minimized, hidden or cloaked.
    visible: bool,
    // The map `MapEvent::Up` was told for.
    up: Option<Ref>,
    focus: FocusHandle,
}

impl MapView {
    /// `pin_caps`: PIN HERE's and WITH A SHOT's hotkey caps, for `⋯`; `beside`: what stands by the stage's readout.
    pub fn new(
        maps: Entity<Maps>,
        library: &Entity<Library>,
        paths: &Paths,
        pin_caps: [AnyView; 2],
        beside: AnyView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let board = maps.read(cx).board().clone();
        cx.subscribe_in(library, window, Self::library_event).detach();
        cx.observe_in(&maps, window, Self::maps_changed).detach();
        cx.subscribe_in(&maps, window, Self::maps_event).detach();
        cx.observe(&board, |view, _, cx| {
            view.tell_up(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&board, window, Self::board_event).detach();
        cx.observe_window_visibility(window, Self::visibility_changed).detach();
        let focus = cx.focus_handle();
        let more = cx.new(|cx| More::new(maps.clone(), pin_caps, focus.clone(), window, cx));
        cx.subscribe(&more, |_, _, event: &MapEvent, cx| cx.emit(event.clone())).detach();
        let stage = cx.new(|cx| Stage::new(board.clone(), Media::Tiles.dir(paths), more.clone(), beside, cx));
        cx.subscribe(&stage, |_, _, event: &MapEvent, cx| cx.emit(event.clone())).detach();
        let download = cx.new(|cx| stage::DownloadView::new(stage.clone(), cx));
        let sidebar = cx.new(|cx| Sidebar::new(maps.clone(), window, cx));
        let card = cx
            .new(|cx| Card::new(board.clone(), maps.read(cx).pictures().clone(), Media::Videos.dir(paths), paths.map_media(), window, cx));
        let reminder = cx.new(|cx| Reminder::new(board.clone(), focus.clone(), cx));
        let compare = cx.new(|cx| CompareBar::new(board.clone(), focus.clone(), cx));
        let linker = cx.new(|cx| TitlePicker::new(maps.clone(), library.clone(), cx));
        // The camera lives with the stage.
        let camera = stage.downgrade();
        maps.update(cx, |maps, _| maps.set_camera(move |cx| camera.upgrade().and_then(|stage| stage.read(cx).view())));
        // Quitting skips drops; the last window's close drops the view before the app quits.
        cx.on_app_quit(|view, cx| {
            view.store(cx);
            async {}
        })
        .detach();
        cx.on_release(|view, cx| view.store(cx)).detach();
        let library = library.clone();
        Self {
            maps,
            library,
            board,
            stage,
            download,
            sidebar,
            card,
            reminder,
            compare,
            more,
            linker,
            sidebar_open: !MapScreen::get(cx).sidebar_hidden,
            from: None,
            docked: false,
            visible: true,
            up: None,
            focus,
        }
    }

    /// The open map is the open game's.
    fn library_event(&mut self, _: &Entity<Library>, event: &LibraryEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event, LibraryEvent::Opened) {
            self.hide(window, cx);
        }
    }

    fn maps_changed(&mut self, maps: Entity<Maps>, window: &mut Window, cx: &mut Context<Self>) {
        // A map whose offer was withdrawn while open closes; a dock's is the overlay's to close.
        if !self.docked && !maps.read(cx).mapped() {
            self.hide(window, cx);
        }
        cx.notify();
    }

    /// Says what the map did where no view shows it.
    fn board_event(&mut self, _: &Entity<Board>, event: &BoardEvent, window: &mut Window, cx: &mut Context<Self>) {
        let note = match event {
            BoardEvent::Teleported { to, .. } => {
                toast(t(cx, key::MAP_TELEPORTED)).icon(Icon::Navigation.path()).description(position_text(*to, whole, cx))
            }
            BoardEvent::MarkDeleted => toast(t(cx, key::MAP_PIN_DELETED)).icon(Icon::Trash.path()),
            _ => return,
        };
        say(note, window, cx);
    }

    fn visibility_changed(&mut self, visibility: WindowVisibility, window: &mut Window, cx: &mut Context<Self>) {
        self.visible = visibility == WindowVisibility::Visible;
        if !self.visible {
            // No frame ends its way back.
            self.release(window, cx);
        }
        self.tell_seen(cx);
    }

    fn maps_event(&mut self, _: &Entity<Maps>, event: &MapsEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            MapsEvent::Retile => self.stage.update(cx, |stage, cx| stage.retile(cx)),
            MapsEvent::Imported(result) => {
                let note = match result {
                    Ok(Imported { found, added, updated }) => {
                        let count = |n: &usize| Arg::Num(*n as f64);
                        let counts = [("found", count(found)), ("added", count(added)), ("updated", count(updated))];
                        toast(t(cx, key::MAP_IMPORTED)).description(tf(cx, key::MAP_IMPORT_COUNTS, &counts)).role(Role::Success)
                    }
                    Err(failure) => note(failed(cx, key::MAP_IMPORT_FAILED, failure)).role(Role::Danger),
                };
                say(note, window, cx);
            }
            MapsEvent::PinWithShot | MapsEvent::Teleported { .. } | MapsEvent::Found(_) | MapsEvent::Pinned { .. } | MapsEvent::Edited => {}
        }
    }

    /// Where the map's tour starts: the stage's menu closed, the sidebar shown.
    pub fn make_room(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stage.update(cx, |stage, cx| stage.close_top(window, cx));
        self.sidebar_open = true;
        cx.notify();
    }

    /// `MapEvent::Up` once per map up in the modal.
    fn tell_up(&mut self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let shown = !self.docked && self.maps.read(cx).is_open(cx) && matches!(board.map, Load::Ready(_));
        let up = board.id().filter(|_| shown).cloned();
        if up.is_some() && up != self.up {
            cx.emit(MapEvent::Up);
        }
        self.up = up;
    }

    /// Whether `⋯` offers PIN HERE on the map shown.
    pub fn offers_pin_here(&self, cx: &App) -> bool {
        more::abilities(self.board.read(cx)).0
    }

    /// The LINK A MAP dialog; whoever draws the page draws it while it is open.
    pub fn linker(&self) -> &Entity<TitlePicker> {
        &self.linker
    }

    pub fn set_docked(&mut self, docked: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.docked = docked;
        if docked {
            // The modal is drawn no more, wherever it was on its way back.
            self.release(window, cx);
        }
        self.more.update(cx, |more, cx| more.set_docked(docked, cx));
        self.stage.update(cx, |stage, cx| stage.set_docked(docked, cx));
        self.tell_seen(cx);
        cx.notify();
    }

    /// Inside the game the window is hidden too, but its dock is drawn there.
    fn tell_seen(&self, cx: &mut Context<Self>) {
        let seen = self.visible || self.docked;
        self.board.update(cx, |board, cx| board.set_seen(seen, cx));
    }

    pub fn media_evicted(&self, cx: &mut Context<Self>) {
        self.download.update(cx, |download, cx| download.media_evicted(cx));
    }

    pub fn pin_media(&self, region: Option<&str>, limit: Option<u64>, cx: &mut Context<Self>) {
        self.download.update(cx, |download, cx| download.open(region, limit, cx));
    }

    pub fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A search or a tour opens it for one visit only.
        if !self.maps.read(cx).is_open(cx) {
            self.sidebar_open = !MapScreen::get(cx).sidebar_hidden;
        }
        self.from = window.clicked_on();
        self.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
        self.maps.update(cx, |maps, cx| maps.open(cx));
        self.tell_up(cx);
    }

    fn store(&self, cx: &mut App) {
        self.maps.update(cx, |maps, cx| {
            if maps.is_open(cx) {
                maps.store(cx);
            }
        });
    }

    pub fn opened_from(&self) -> Option<Bounds<Pixels>> {
        self.from
    }

    /// Closes it. The modal still draws it on its way back, then has it `release`.
    pub fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.maps.read(cx).is_open(cx) {
            return;
        }
        self.up = None;
        // First: what the card's fields hold goes to the map while it still shows.
        self.card.update(cx, |card, cx| card.close(window, cx));
        self.stage.update(cx, |stage, cx| stage.close(cx));
        self.maps.update(cx, |maps, cx| maps.close(cx));
        self.download.update(cx, |download, cx| download.clear(cx));
        self.sidebar.update(cx, |sidebar, cx| sidebar.close_popover(window, cx));
        if self.docked || !self.visible {
            self.release(window, cx);
        }
    }

    /// Lets go of what only a map on show needs.
    pub fn release(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.maps.read(cx).is_open(cx) {
            return;
        }
        self.card.update(cx, |card, cx| card.release(window, cx));
        self.stage.update(cx, |stage, _| stage.hide(window));
        self.sidebar.update(cx, |sidebar, cx| sidebar.hide(window, cx));
    }

    /// Escape: the innermost open thing closes first, then COMPARE ON MAP, the map last.
    fn back(&mut self, _: &CloseMap, window: &mut Window, cx: &mut Context<Self>) {
        let closed =
            self.card.update(cx, |card, cx| card.close_top(window, cx)) || self.stage.update(cx, |stage, cx| stage.close_top(window, cx));
        if closed {
            return;
        }
        // A card's field may have held the focus: the next Escape must still reach the map.
        if self.board.update(cx, |board, cx| board.deselect(cx)) {
            self.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
        } else if !self.sidebar.update(cx, |sidebar, cx| sidebar.back(window, cx)) {
            if self.board.read(cx).compare().is_some() {
                self.board.update(cx, |board, cx| board.set_compare(None, cx));
            } else {
                cx.emit(MapEvent::Close);
            }
        }
    }

    fn toggle_sidebar(&mut self, _: &ToggleSidebar, window: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open ^= true;
        let hidden = !self.sidebar_open;
        MapScreen::edit(|screen| screen.sidebar_hidden = hidden, cx);
        // A focused search leaving the tree would take the map's keys with it.
        if !self.sidebar_open && self.sidebar.read(cx).has_focus(window, cx) {
            self.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
        }
        if !self.sidebar_open {
            self.sidebar.update(cx, |sidebar, cx| sidebar.hide(window, cx));
        }
        cx.notify();
    }

    fn find_place(&mut self, _: &FindPlace, window: &mut Window, cx: &mut Context<Self>) {
        if !self.sidebar_open {
            self.sidebar_open = true;
            cx.notify();
        }
        self.sidebar.update(cx, |sidebar, cx| sidebar.focus_search(window, cx));
    }
}

impl Render for MapView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar =
            self.sidebar_open.then(|| self.sidebar.clone().cached(StyleRefinement::default().w(px(sidebar::WIDTH)).h_full().flex_none()));
        let inset = StyleRefinement::default().absolute().top(px(MARGIN)).bottom(px(MARGIN)).left_0().right(px(MARGIN));
        let map = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.stage.clone().cached(StyleRefinement::default().size_full()))
            .child(self.download.clone().cached(inset))
            .child(self.reminder.clone().cached(StyleRefinement::default().absolute().top(px(MARGIN)).left(px(MARGIN))))
            .child(self.compare.clone().cached(StyleRefinement::default().absolute().top(px(MARGIN)).left_0().right_0()))
            .child(self.card.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()));
        // No fill: the modal's or the dock's pop is the surface.
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::back))
            .on_action(cx.listener(Self::find_place))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(|view, _: &PreviousMedia, _, cx| view.card.update(cx, |card, cx| card.turn(false, cx))))
            .on_action(cx.listener(|view, _: &NextMedia, _, cx| view.card.update(cx, |card, cx| card.turn(true, cx))))
            .child(self.toolbar(cx))
            .child(h_flex().flex_1().min_h_0().items_start().children(sidebar).child(map))
    }
}
