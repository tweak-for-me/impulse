//! The map itself: tiles, regions, labels, pins and the player, moved and zoomed, with what floats over it.
//! A view of its own, so what moves each frame (a glide, the player, a drag) repaints the map alone.

mod camera;
mod download;
mod input;
mod motion;
mod overlays;
mod paint;
mod pins;
mod player;
mod spot;
mod tie;
mod tiles;

use std::{ops::RangeInclusive, path::PathBuf, rc::Rc, sync::Arc, time::Instant};

use client::map::{geometry::extent, player::Marker as PlayerLook};
use gpui_kit::{
    AnyElement, AnyView, App, Bounds, Context, Entity, FocusHandle, Font, FontWeight, HitboxBehavior, Hsla, IntoElement, Pixels, Render,
    RenderImage, SharedString, Task, Window, canvas, div, prelude::*, rgb,
};
use model::{Map, Point};
use rustc_hash::FxHashMap as HashMap;
use tweak_ui::{Text, tokens};

use super::{
    board::{Board, BoardEvent, KeptCamera},
    keys::STAGE,
    live::LiveMap,
    markers::{self, Images, MarkerPalette},
    more::More,
    player::PlayerMarker,
    tie::{Tie, TieEvent},
};
use crate::{
    Load,
    ui::{
        Look,
        art::drop_images,
        key, notice_card, redraw_on,
        text::{failed, t},
    },
};
use camera::{Camera, Glide, Pixel};
pub(super) use download::DownloadView;
use input::Drag;
use motion::Walk;
use overlays::Menu;
use paint::Snapshot;
use tiles::Tiles;

/// What was worked out from the shown map's pins or points at them: forgotten with the map.
#[derive(Default)]
struct Shown {
    markers: Option<(pins::Grouping, Rc<Vec<pins::Marker>>)>,
    snapshot: Option<Snapshot>,
    // Made once, not per frame: each label's line, each region ring's extent (a frame skips those off the view), group
    // counts, rises.
    labels: Vec<SharedString>,
    regions: Vec<Vec<Option<(Point, Point)>>>,
    counts: HashMap<usize, SharedString>,
    rises: HashMap<i64, SharedString>,
    hovered: Option<usize>,
    // The hovered pin once the cursor has rested on it, and what its note starts with.
    chip: Option<(usize, SharedString)>,
    hovered_region: Option<usize>,
    hovered_mark: Option<Rc<str>>,
    // The cursor is on what the user moves to say where they stand.
    hovers_told: bool,
    // Where a right click opened its menu.
    target: Option<spot::Target>,
    // The minimap's Nearby pin and its index, found once per pin.
    nearby: Option<(Rc<str>, Option<usize>)>,
    // The route's distance as worded, made when the whole number changes.
    route: Option<(i64, SharedString)>,
}

impl Shown {
    fn of(map: &Map) -> Self {
        Self {
            labels: map.labels.iter().map(|label| label.text.replace('\n', " ").into()).collect(),
            regions: map.regions.iter().map(|region| region.outlines.iter().map(|ring| extent(ring.iter().copied())).collect()).collect(),
            ..Self::default()
        }
    }
}

/// Theme values taken once outside the stage's paint closure.
#[derive(Clone)]
pub(super) struct PaintLook {
    pub accent: Hsla,
    pub shadow: Hsla,
    pub count_size: Pixels,
    /// The player's marker and its color.
    pub player: (PlayerLook, Hsla),
    pub font: Font,
    pub palette: MarkerPalette,
}

impl PaintLook {
    fn of(cx: &App) -> Self {
        let tk = tokens(cx);
        Self {
            accent: tk.color.accent.base,
            shadow: Hsla { a: 0.9, ..if tk.dark { tk.stage.base } else { tk.color.text_1 } },
            count_size: tk.text(tk.character.of_text(Text::Meta).size),
            player: (PlayerMarker::get(cx), PlayerMarker::ink(cx)),
            font: Font { weight: FontWeight::BOLD, ..tk.ui_font() },
            palette: MarkerPalette::of(cx),
        }
    }
}

pub struct Stage {
    board: Entity<Board>,
    tile_dir: PathBuf,
    // Counts the tile sets shown: a tile loaded for an earlier one is dropped.
    epoch: usize,
    // The index of the map's tile set drawn last.
    set: usize,
    tiles: Tiles,
    images: Images,
    // Images to drop from the atlas when the map is next drawn.
    stale: Vec<Arc<RenderImage>>,
    // `None` until the map is first painted: the view's size decides it.
    camera: Option<Camera>,
    glide: Option<Glide>,
    // The angle a key or the compass turns the map to.
    turn: Option<f64>,
    // A pin brought before the camera was made, and whether close.
    brought: Option<(Point, bool)>,
    // When the last frame that moved something was painted.
    clock: Option<Instant>,
    // As last painted: the map's place in the window and a tile's side in its pixels.
    bounds: Bounds<Pixels>,
    tile: f64,
    shown: Shown,
    // A region ring's corners on the view and the tiles to load (backdrop or not, distance, tile), kept so a frame
    // allocates none.
    corners: Vec<gpui_kit::Point<Pixels>>,
    wanted: Vec<(bool, u32, tiles::Key)>,
    drag: Option<Drag>,
    menu: Menu,
    // The `⋯` menu's body; the minimap has none.
    more: Option<Entity<More>>,
    // What the user ties the map by; the minimap has none.
    tie: Option<Entity<Tie>>,
    // What stands beside the readout, given from above (the sync's state); the minimap has none.
    beside: Option<AnyView>,
    // The game's camera's state, first beside the readout; given from above too.
    sign: Option<AnyView>,
    // In the HUD's dock, where `beside` leads nowhere.
    docked: bool,
    // THIS SPOT offers no other download meanwhile; the download's view tells it.
    transferring: bool,
    // Where THIS SPOT was last, for its way back.
    spot_at: Bounds<Pixels>,
    follow: bool,
    // The player as drawn, easing toward the board's fixes.
    player: Option<Walk>,
    // The fix it eases toward.
    goal: Option<Walk>,
    // A minimap: it only follows the player at the live map's zoom, which the wheel changes.
    live: Option<Entity<LiveMap>>,
    focus: FocusHandle,
    _chip: Task<()>,
    // To the walk's next frame, when it is some way off.
    _step: Task<()>,
}

impl Stage {
    pub fn new(
        board: Entity<Board>,
        tile_dir: PathBuf,
        more: Entity<More>,
        tie: Entity<Tie>,
        beside: AnyView,
        cx: &mut Context<Self>,
    ) -> Self {
        let stage = cx.weak_entity();
        more.update(cx, |more, _| more.set_stage(stage));
        cx.subscribe(&tie, |stage, _, event: &TieEvent, cx| match event {
            TieEvent::Lifted(cursor) => stage.lift(*cursor, cx),
            TieEvent::Marked => stage.keep_told(cx),
        })
        .detach();
        Self { more: Some(more), tie: Some(tie), beside: Some(beside), ..Self::with(board, tile_dir, None, cx) }
    }

    pub fn mini(live: Entity<LiveMap>, cx: &mut Context<Self>) -> Self {
        let nearby = live.read(cx).nearby().clone();
        redraw_on(&[&live, &nearby], cx);
        let (board, tile_dir) = (live.read(cx).board.clone(), live.read(cx).tile_dir.clone());
        Self { tiles: Tiles::small(), follow: true, ..Self::with(board, tile_dir, Some(live), cx) }
    }

    fn with(board: Entity<Board>, tile_dir: PathBuf, live: Option<Entity<LiveMap>>, cx: &mut Context<Self>) -> Self {
        cx.observe(&board, Self::board_changed).detach();
        cx.subscribe(&board, |stage, _, event: &super::MapChange, _| {
            // Recoloring or changing an icon need not affect sidebar membership.
            if matches!(event, super::MapChange::Content) {
                stage.places_changed();
            }
        })
        .detach();
        cx.subscribe(&board, Self::board_event).detach();
        // Markers are drawn in the accent.
        cx.observe_global::<Look>(|stage, _| stage.stale.extend(stage.images.clear())).detach();
        cx.observe_global::<PlayerMarker>(|_, cx| cx.notify()).detach();
        // A minimap made for a map already up missed its `Installed`.
        let shown = match &board.read(cx).map {
            Load::Ready(map) => Shown::of(map),
            _ => Shown::default(),
        };
        Self {
            board,
            tile_dir,
            epoch: 0,
            set: 0,
            tiles: Tiles::default(),
            images: Images::default(),
            stale: Vec::new(),
            camera: None,
            glide: None,
            turn: None,
            brought: None,
            clock: None,
            bounds: Bounds::default(),
            tile: 256.,
            shown,
            corners: Vec::new(),
            wanted: Vec::new(),
            drag: None,
            menu: Menu::Closed,
            more: None,
            tie: None,
            beside: None,
            sign: None,
            docked: false,
            transferring: false,
            spot_at: Bounds::default(),
            follow: false,
            player: None,
            goal: None,
            live,
            focus: cx.focus_handle(),
            _chip: Task::ready(()),
            _step: Task::ready(()),
        }
    }

    pub(super) fn set_sign(&mut self, sign: AnyView, cx: &mut Context<Self>) {
        self.sign = Some(sign);
        cx.notify();
    }

    fn board_changed(&mut self, board: Entity<Board>, cx: &mut Context<Self>) {
        if !matches!(board.read(cx).map, Load::Ready(_)) {
            self.shown.markers = None;
            self.shown.snapshot = None;
        } else if let Some(snapshot) = &mut self.shown.snapshot {
            // The board forwards icon completions, unlike camera and player motion.
            snapshot.wake_icons();
        }
        self.followed(board.read(cx));
        cx.notify();
    }

    fn board_event(&mut self, board: Entity<Board>, event: &BoardEvent, cx: &mut Context<Self>) {
        if event.changes_places() {
            self.places_changed();
        }
        match event {
            BoardEvent::Installed { first, retiled } => self.installed(*first, *retiled, board.read(cx)),
            BoardEvent::Moved { .. } | BoardEvent::Turned => {
                self.followed(board.read(cx));
                cx.notify();
            }
            BoardEvent::Filtered => {
                self.shown.markers = None;
                self.hover(None, cx);
            }
            BoardEvent::Selected => {
                (self.shown.target, self.shown.hovered_mark) = (None, None);
                let board = board.read(cx);
                if let (Load::Ready(map), Some(pin)) = (&board.map, board.card.as_ref().and_then(|place| board.locate(place))) {
                    self.clear_card(pin.at, &board.saved.view().tile_set_of(map).1.tiles);
                }
            }
            BoardEvent::Bring { to, close } => {
                let board = board.read(cx);
                if let Load::Ready(map) = &board.map {
                    self.bring(*to, *close, &board.saved.view().tile_set_of(map).1.tiles);
                }
            }
            BoardEvent::MarkAdded
            | BoardEvent::MarkMoved
            | BoardEvent::Teleported { .. }
            | BoardEvent::Found(_)
            | BoardEvent::MarkDeleted
            | BoardEvent::Track(_)
            | BoardEvent::TrackNext
            | BoardEvent::Relisted
            | BoardEvent::Begun { .. }
            | BoardEvent::Sighted
            | BoardEvent::Stood { .. }
            | BoardEvent::Edited => {}
        }
    }

    /// The next frame makes the pins' snapshot again.
    fn places_changed(&mut self) {
        if let Some(snapshot) = &mut self.shown.snapshot {
            snapshot.invalidate();
        }
    }

    pub fn set_docked(&mut self, docked: bool, cx: &mut Context<Self>) {
        self.docked = docked;
        cx.notify();
    }

    pub fn has_focus(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    pub fn take_focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    /// The camera, to keep with the map's state.
    pub fn view(&self) -> Option<KeptCamera> {
        // A turn on its way is kept as it ends.
        let angle = |camera: &Camera| self.turn.unwrap_or(camera.angle());
        self.camera.map(|camera| KeptCamera { x: camera.center.x, y: camera.center.y, span: camera.span, angle: angle(&camera) })
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.shown.target = None;
        (self.drag, self.menu) = (None, Menu::Closed);
        cx.notify();
    }

    /// Lets go of what only an open map needs.
    pub fn hide(&mut self, window: &mut Window) {
        self.shown.target = None;
        self.shown.hovered_region = None;
        self.shown.snapshot = None;
        (self.shown.markers, self.player) = (None, None);
        self.drop_tiles();
        self.stale.extend(self.images.clear());
        drop_images(self.stale.drain(..), window);
    }

    /// A fresher copy of the same map keeps its tiles; its icons may have changed.
    fn installed(&mut self, first: bool, retiled: bool, board: &Board) {
        let Load::Ready(map) = &board.map else { return };
        if retiled {
            self.drop_tiles();
        }
        self.stale.extend(self.images.clear());
        // A gesture begun on another map ends with it.
        (self.shown, self.glide, self.brought, self.clock, self.drag) = (Shown::of(map), None, None, None, None);
        if first {
            if self.menu == Menu::Layers {
                self.menu = Menu::Closed;
            }
            // The minimap's turn is the player's, never the big map's.
            let view = board.saved.view();
            let angle = if self.live.is_some() { 0. } else { view.angle };
            (self.camera, self.turn) = (view.camera.map(|(x, y, span)| Camera::new(Point { x, y }, span, angle)), None);
        }
    }

    /// Asks for every tile again, those it gave up on included.
    pub fn retile(&mut self, cx: &mut Context<Self>) {
        self.drop_tiles();
        cx.notify();
    }

    // Loads on their way report to an epoch that is gone.
    fn drop_tiles(&mut self) {
        self.epoch += 1;
        self.stale.extend(self.tiles.clear());
    }

    // A run that ended leaves nothing to follow; the next frame moves the view with the player.
    fn followed(&mut self, board: &Board) {
        self.follow = self.live.is_some() || self.follow && board.player().is_some();
    }

    fn center_on_player(&mut self) {
        if let (Some(camera), Some(player)) = (&mut self.camera, self.player) {
            camera.center = player.at;
        }
    }

    fn map(&self, cx: &App) -> Option<Rc<Map>> {
        self.board.read(cx).map.ready().cloned()
    }

    fn size(&self) -> Pixel {
        (self.bounds.size.width.into(), self.bounds.size.height.into())
    }

    fn pixel(&self, position: gpui_kit::Point<Pixels>) -> Pixel {
        ((position.x - self.bounds.origin.x).into(), (position.y - self.bounds.origin.y).into())
    }

    /// From half the smallest level, or as far out as the bounds need to fit the view (smallest level's tiles drawn
    /// at an eighth at least, so a deep set still draws few), to twice the largest.
    fn spans(&self, tiles: &model::Tiles) -> RangeInclusive<f64> {
        let level = |zoom: u8| self.tile * 2f64.powi(zoom.into());
        let (width, height) = self.size();
        let whole = tiles.bounds.map_or(f64::MAX, |[low, high]| (width / (high.x - low.x)).min(height / (high.y - low.y)) * 0.9);
        let lowest = level(tiles.min_zoom);
        (lowest / 2.).min(whole.max(lowest / 8.))..=level(tiles.max_zoom) * 2.
    }

    /// In the map's place while there is none; the corner stays, for REFRESH.
    fn waiting(&self, [tag, heading, body]: [SharedString; 3], board: &Board, cx: &Context<Self>) -> AnyElement {
        div()
            .relative()
            .size_full()
            .p(tokens(cx).u(6.))
            // Keeps the focus in the map, so Escape still closes it.
            .track_focus(&self.focus)
            .child(notice_card(tag, heading, body, cx))
            .children(self.corner(None, board, cx))
            .into_any_element()
    }
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        drop_images(self.tiles.begin_frame().into_iter().chain(self.stale.drain(..)), window);
        let board = self.board.clone();
        let board = board.read(cx);
        let map = match &board.map {
            Load::Ready(map) => map.clone(),
            Load::Pending => {
                let words = [key::MAP_LOADING_TAG, key::MAP_LOADING, key::MAP_LOADING_BODY].map(|key| t(cx, key));
                return self.waiting(words, board, cx);
            }
            Load::Failed(failure) => {
                let words = [t(cx, key::MAP_FAILED_TAG), t(cx, key::MAP_FAILED), failed(cx, key::MAP_FAILED_BODY, failure)];
                return self.waiting(words, board, cx);
            }
        };
        let (view, look) = (cx.entity(), PaintLook::of(cx));
        let stage = div().id("map-stage").relative().size_full().overflow_hidden().bg(rgb(map.background));
        let canvas = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| view.update(cx, |stage, cx| stage.paint(bounds, hitbox, &look, window, cx)),
        )
        .size_full();
        if self.live.is_some() {
            return stage.on_scroll(cx.listener(Self::mini_wheel)).child(canvas).into_any_element();
        }
        // The stage's keys (`-`, the arrows) reach the map itself only, never the corner's fields.
        let layer = div().id("map-canvas").relative().size_full().track_focus(&self.focus).key_context(STAGE);
        let layer =
            self.bind_keys(layer, cx).child(canvas).children(self.chip(&map, board, window, cx)).children(self.spot(&map, board, cx));
        stage
            .child(layer)
            .child(self.readout(board, cx))
            .children(self.strip(board, cx))
            .children(self.corner(Some(&map), board, cx))
            .into_any_element()
    }
}
