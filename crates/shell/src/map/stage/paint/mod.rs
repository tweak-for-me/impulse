//! Painting the map: tiles, regions, labels, pins, the user's own, what the packs change while compared, the player.

mod buffer;
mod compare;
mod ground;
mod label;
mod marker;
mod marks;
mod region;
mod rise;
mod route;

use std::{ops::RangeInclusive, rc::Rc};

use client::map::{geometry::extent, heading::Bearing, player::Shape, state::Saved};
use gpui_kit::{
    App, Bounds, ContentMask, Context, DispatchPhase, Hitbox, Hsla, MouseMoveEvent, MouseUpEvent, Pixels, TransformationMatrix, Window,
    point, px, radians, rgb, size,
};
use model::{Map, Point, Tiles};

pub(super) use buffer::Snapshot;
use buffer::{Batch, Frame};
use label::{LabelStyle, text};
pub(super) use marks::drawn_at;
pub(super) use region::visible_regions;
use route::Routing;

use super::{
    PaintLook, Stage, Walk,
    camera::{Camera, Pixel},
    pins,
};
use crate::{
    Load,
    map::{
        board::{Changed, Marks, Pinned, Place},
        markers::{GROUP_RADIUS, Look, SIZE},
    },
    ui::assets::Icon,
};

const PLAYER: f32 = 34.;
pub(super) const CONE: f32 = 96.;
// The way the player last went, while they stand.
const STALE: f32 = 0.4;
// Place names come at each map's own sizes, kept readable: off the type scale.
const LABEL_SIZES: (f32, f32) = (11., 18.);

/// What a frame paints from the board, copied out of it: painting text needs the app, not a borrow of the board.
struct Shot<'a> {
    map: Rc<Map>,
    saved: Rc<Saved>,
    marks: Marks,
    selected: Option<usize>,
    mark: Option<Rc<str>>,
    look: &'a PaintLook,
    // What the packs change, while WITH PACKS.
    changed: Option<Rc<Changed>>,
    route: Option<Routing>,
}

impl Stage {
    /// `hitbox` is the map's own: cards, menus and the lightbox over it occlude it.
    pub(super) fn paint(
        &mut self,
        bounds: Bounds<Pixels>,
        hitbox: Hitbox,
        paint_look: &PaintLook,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((player, shot)) = self.shot(paint_look, cx) else { return };
        let map = shot.map.clone();
        let prefs = shot.saved.view();
        let (set, pyramid) = prefs.tile_set_of(&map);
        let pyramid = &pyramid.tiles;
        // Another tile set: its own tiles and levels.
        if set != self.set {
            (self.set, self.shown.markers) = (set, None);
            self.drop_tiles();
        }
        // The overlays were laid out for the old size: one more frame places them.
        if self.bounds != bounds {
            window.request_animation_frame();
        }
        self.bounds = bounds;
        self.tile = f64::from(pyramid.size) / f64::from(window.scale_factor());
        let Some(camera) = self.settle(&map, pyramid, player, window, cx) else { return };
        // Tiles load where a zoom ends and a followed player's last fix is: the views passed would only take loads.
        let end = self.rest(camera, player.filter(|_| self.follow).map(|player| player.at), pyramid);
        // The minimap only zooms.
        if self.live.is_none() {
            self.follow_mouse(hitbox, window, cx);
        }

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.paint_tiles(pyramid, &camera, &end, window, cx);
            let zoom = camera.zoom(self.tile);
            self.paint_regions(&map, prefs, &camera, zoom, window);
            // The minimap of a tracked pin shows it alone.
            if !(self.live.is_some() && shot.route.is_some()) {
                self.paint_places(&shot, camera, window, cx);
            }
            if let Some(route) = &shot.route {
                self.paint_route(route, &camera, paint_look, window, cx);
                self.paint_target(&shot, route, &camera, window, cx);
            }
            // Over the pins, as place names are on a map.
            if prefs.look.labels {
                self.paint_labels(&map, &camera, zoom, paint_look, window, cx);
            }
            self.paint_player(&camera, paint_look, window, cx);
        });
    }

    /// The camera of this frame: made by the first, then where what is under way takes it.
    fn settle(&mut self, map: &Map, pyramid: &Tiles, player: Option<Walk>, window: &mut Window, cx: &mut Context<Self>) -> Option<Camera> {
        let (area, spans) = (self.size(), self.spans(pyramid));
        if self.camera.is_none() {
            self.camera = Some(home(map, pyramid, area, &spans));
        }
        if let Some((to, close)) = self.brought.take() {
            self.bring(to, close, pyramid);
        }
        let live = self.live.as_ref().map(|live| live.read(cx));
        let live = live.map(|live| (live.span(pyramid.max_zoom, self.tile), live.heading_up()));
        // Within this set's levels: a view kept from another set may lie outside them.
        if let Some(camera) = &mut self.camera {
            camera.span = live.map_or(camera.span, |(span, _)| span).clamp(*spans.start(), *spans.end());
        }
        self.animate(&spans, player, live.is_some_and(|(_, heading_up)| heading_up), window, cx);
        if let Some((_, heading_up)) = live {
            self.face(heading_up);
        }
        let camera = self.camera.as_mut()?;
        if let Some(within) = pyramid.bounds {
            camera.keep_in(within, area);
        }
        Some(*camera)
    }

    /// The map's pins, the user's over them, then what the packs change and how far above or below each lies.
    fn paint_places(&mut self, shot: &Shot, camera: Camera, window: &mut Window, cx: &mut App) {
        let (map, look) = (&shot.map, shot.look);
        let mut snapshot =
            Snapshot::get(self.shown.snapshot.take(), map, &shot.marks, self.board.read(cx), look.palette, window.scale_factor());
        let markers = self.markers(map, &camera, Some(&snapshot), cx);
        let mut gpu = snapshot.prepare(self, camera, &shot.marks, cx);
        let mut frame = Frame { bounds: self.bounds, area: self.size(), camera, palette: look.palette, window, declined: false };
        self.paint_pins(shot, &markers, gpu.as_deref_mut(), &mut frame, cx);
        let moving = self.moving(&camera);
        self.paint_marks(&shot.marks, shot.mark.as_ref(), moving.as_ref(), gpu, &mut frame, cx);
        if frame.declined {
            snapshot.decline();
        }
        self.shown.snapshot = Some(snapshot);
        if let Some(changed) = &shot.changed {
            self.paint_changes(shot, changed, moving.as_ref(), &camera, window, cx);
        }
        let pins = markers.iter().filter(|marker| marker.count == 1).filter_map(|marker| Some((marker.at, map.pins[marker.pin].position?)));
        let marks = shot.marks.order(shot.mark.as_deref());
        let marks = marks.filter_map(|mark| Some((drawn_at(mark, moving.as_ref()), mark.position?)));
        self.paint_rises(map, pins.chain(marks), &camera, look, window, cx);
    }

    /// What this frame paints, copied out of the board, and where the player is; none before the map is in.
    fn shot<'a>(&mut self, look: &'a PaintLook, cx: &App) -> Option<(Option<Walk>, Shot<'a>)> {
        let board = self.board.read(cx);
        let Load::Ready(map) = &board.map else { return None };
        let player = board
            .player()
            .zip(map.frame.as_ref())
            .map(|(position, frame)| Walk { at: frame.to_map(position), bearing: board.fix().and_then(|fix| fix.bearing) });
        let (selected, mark) = match self.live {
            Some(_) => self.nearby(map, cx),
            None => (board.selected(), board.selected_mark().cloned()),
        };
        let shot = Shot {
            map: map.clone(),
            saved: board.saved.clone(),
            marks: board.marks(map),
            selected,
            mark,
            look,
            changed: board.changed.clone(),
            route: board.routed().map(|to| Routing {
                distance: board.course(&to).map(|course| course.distance),
                at: to.at,
                place: to.place,
            }),
        };
        Some((player, shot))
    }

    /// A drag and its release are heard on the window, not the element: a drag goes on outside the map.
    fn follow_mouse(&self, hitbox: Hitbox, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        window.on_mouse_event({
            let view = view.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    let over = hitbox.is_hovered(window);
                    view.update(cx, |stage, cx| stage.moved(event, over, cx));
                }
            }
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble {
                view.update(cx, |stage, cx| stage.released(event, cx));
            }
        });
    }

    /// The map's pins on the view, and their groups with a count; the hovered pin over the rest, and over all the selected
    /// one, which shows even when a filter or a group hides it.
    fn paint_pins(&mut self, shot: &Shot, markers: &[pins::Marker], batch: Option<&mut Batch>, frame: &mut Frame, cx: &mut App) {
        let lifted = pins::lifted(&shot.map.pins, markers, shot.selected, self.shown.hovered);
        if let Some(batch) = batch
            && batch.retains_pins()
            && matches!(self.shown.markers, Some((pins::Grouping::Apart, _)))
        {
            batch.draw_pins(self, &shot.map, lifted, frame, cx);
        } else {
            self.paint_groups(shot, markers, lifted, &frame.camera, frame.window, cx);
        }
        let (camera, window) = (&frame.camera, &mut *frame.window);
        for pin in lifted.into_iter().rev().flatten() {
            let tip = camera.to_view(shot.map.pins[pin].at, self.size());
            self.paint_lifted(shot, pin, tip, Look::of(pin, lifted[0], lifted[1]), window, cx);
        }
    }

    fn paint_groups(
        &mut self,
        shot: &Shot,
        markers: &[pins::Marker],
        lifted: [Option<usize>; 2],
        camera: &Camera,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (origin, area, map, look) = (self.bounds.origin, self.size(), &shot.map, shot.look);
        let mut visible = markers
            .iter()
            .filter_map(|marker| {
                let tip = camera.to_view(marker.at, area);
                (!off_stage(tip, area)).then_some((marker, tip))
            })
            .peekable();
        while visible.peek().is_some() {
            if let Some((marker, tip)) = visible.next_if(|(marker, _)| marker.count > 1) {
                let color = map.categories[map.pins[marker.pin].group.0].color;
                let count = self.shown.counts.entry(marker.count).or_insert_with(|| marker.count.to_string().into()).clone();
                label::group(place(origin, tip), count, color, marker.found, look, window, cx);
                continue;
            }
            // Don't batch across a cluster: hits rely on the same back-to-front order.
            let singles = std::iter::from_fn(|| visible.next_if(|(marker, _)| marker.count == 1));
            let mut sprites = self.sprites(look.palette, window, cx);
            window.paint_ordered_sprites(singles.filter_map(|(marker, tip)| {
                if lifted.contains(&Some(marker.pin)) {
                    return None;
                }
                sprites.pin(map, marker.pin, tip, marker.found, Look::Plain)
            }));
        }
    }

    /// The map's place names shown at `zoom`.
    fn paint_labels(&self, map: &Map, camera: &Camera, zoom: f32, look: &PaintLook, window: &mut Window, cx: &mut App) {
        let (origin, area) = (self.bounds.origin, self.size());
        for (label, line) in map.labels.iter().zip(&self.shown.labels).filter(|(label, _)| shows(label.zoom, zoom)) {
            let style =
                LabelStyle { height: px(label.size.clamp(LABEL_SIZES.0, LABEL_SIZES.1)), color: rgb(label.color).into(), shadow: true };
            text(line.clone(), place(origin, camera.to_view(label.at, area)), style, look, window, cx);
        }
    }

    /// The player's marker, and the way they head where the marker has a cone.
    fn paint_player(&self, camera: &Camera, look: &PaintLook, window: &mut Window, cx: &App) {
        let Some(Walk { at, bearing }) = self.player else { return };
        let (center, scale) = (place(self.bounds.origin, camera.to_view(at, self.size())), window.scale_factor());
        let (marker, color) = look.player;
        // On the view, the way the player heads; the icons point up.
        let heading = bearing.map(|Bearing { angle, fresh }| ((angle + camera.angle()) as f32, fresh));
        let turn = |angle: f32| turned_about(center, scale, angle);
        if let (Some(length), Some((angle, fresh))) = (marker.cone.length(), heading) {
            let color = Hsla { a: if fresh { 1. } else { STALE }, ..color };
            let cone = disc(center, CONE * marker.size.scale() * length);
            let _ = window.paint_svg(cone, Icon::Heading.path().into(), None, turn(angle), color, cx);
        }
        let (icon, angle) = match marker.shape {
            Shape::Crosshair => (Icon::Player, 0.),
            Shape::Arrow => (Icon::PlayerArrow, heading.map_or(0., |(angle, _)| angle)),
            Shape::Dot => (Icon::PlayerDot, 0.),
        };
        let _ = window.paint_svg(disc(center, PLAYER * marker.size.scale()), icon.path().into(), None, turn(angle), color, cx);
    }

    pub(super) fn markers(&mut self, map: &Map, camera: &Camera, snapshot: Option<&Snapshot>, cx: &App) -> Rc<Vec<pins::Marker>> {
        let board = self.board.read(cx);
        let view = board.saved.view();
        let clusters = view.look.clusters && (self.live.is_none() || view.look.mini_clusters);
        let deepest = view.tile_set_of(map).1.tiles.max_zoom;
        let grouping = pins::Grouping::at(camera.span, clusters, self.tile * 2f64.powi(deepest.into()));
        if let Some((held, markers)) = &self.shown.markers
            && *held == grouping
        {
            return markers.clone();
        }
        let sorted = match (snapshot.or(self.shown.snapshot.as_ref()), grouping) {
            (Some(snapshot), pins::Grouping::Apart) => snapshot.singles(map, board),
            _ => None,
        };
        let markers = Rc::new(sorted.unwrap_or_else(|| {
            let found = |index: usize| board.saved.found(&map.pins[index].id);
            let listing = board.listing(map);
            pins::markers(&map.pins, |index| listing.shows(index), found, grouping)
        }));
        self.shown.markers = Some((grouping, markers.clone()));
        markers
    }

    /// The minimap draws the Nearby toast's pin as a selected one: its index, or the user's pin's id.
    fn nearby(&mut self, map: &Map, cx: &App) -> (Option<usize>, Option<Rc<str>>) {
        let Some(live) = &self.live else { return (None, None) };
        match live.read(cx).accented(cx) {
            Some(pin @ Pinned::Map(id)) => {
                if self.shown.nearby.as_ref().is_none_or(|(held, _)| held != id) {
                    self.shown.nearby = Some((id.clone(), pin.index(map)));
                }
                (self.shown.nearby.as_ref().and_then(|(_, at)| *at), None)
            }
            Some(Pinned::Mine(id)) => (None, Some(id.clone())),
            None => (None, None),
        }
    }

    fn paint_lifted(&mut self, shot: &Shot, index: usize, tip: Pixel, look: Look, window: &mut Window, cx: &App) {
        if off_stage(tip, self.size()) {
            return;
        }
        let found = shot.saved.found(&shot.map.pins[index].id);
        let mut sprites = self.sprites(shot.look.palette, window, cx);
        window.paint_ordered_sprites(sprites.pin(&shot.map, index, tip, found, look));
    }

    /// The tracked pin as a selected one, over the rest: it shows where a filter or a group hides it too.
    fn paint_target(&mut self, shot: &Shot, route: &Routing, camera: &Camera, window: &mut Window, cx: &App) {
        let tip = camera.to_view(route.at, self.size());
        match &route.place {
            Place::Map(index) => self.paint_lifted(shot, *index, tip, Look::Selected, window, cx),
            Place::Mine(id) => {
                let Some(mark) = shot.saved.pin(id) else { return };
                let mut sprites = self.sprites(shot.look.palette, window, cx);
                window.paint_ordered_sprites(sprites.mark(&shot.marks, mark, tip, Look::Selected));
            }
        }
    }
}

/// A selected marker reaches above its tip, and a cluster straddles it.
pub(super) fn off_stage((x, y): Pixel, area: Pixel) -> bool {
    x < -SIZE.0 || y < -GROUP_RADIUS || x > area.0 + SIZE.0 || y > area.1 + SIZE.1 * Look::Selected.scale()
}

/// What the tiles cover, else the pins, whole with room around them; the middle of the plane for a map without either.
fn home(map: &Map, pyramid: &Tiles, area: Pixel, spans: &RangeInclusive<f64>) -> Camera {
    match pyramid.bounds.map(|[low, high]| (low, high)).or_else(|| extent(map.pins.iter().map(|pin| pin.at))) {
        Some((low, high)) => Camera::fit(low, high, (area.0 * 0.9, area.1 * 0.9), spans),
        None => Camera::new(Point { x: 0.5, y: 0.5 }, spans.start() * 2., 0.),
    }
}

/// A clockwise turn by `angle` about `center`, in device pixels, as GPUI takes a sprite's.
pub(super) fn turned_about(center: gpui_kit::Point<Pixels>, scale: f32, angle: f32) -> TransformationMatrix {
    TransformationMatrix::unit().translate(center.scale(scale)).rotate(radians(angle)).translate(center.scale(-scale))
}

/// A view pixel as a window point, the stage at `origin`.
fn place(origin: gpui_kit::Point<Pixels>, (x, y): Pixel) -> gpui_kit::Point<Pixels> {
    origin + point(px(x as f32), px(y as f32))
}

/// A square of `side` about `center`.
fn disc(center: gpui_kit::Point<Pixels>, side: f32) -> Bounds<Pixels> {
    Bounds::new(center - point(px(side / 2.), px(side / 2.)), size(px(side), px(side)))
}

/// Whether what shows between the zooms `low` and `high` shows at `zoom`.
fn shows((low, high): (f32, f32), zoom: f32) -> bool {
    (low..=high).contains(&zoom)
}
