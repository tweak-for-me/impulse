//! Painting the map: tiles, regions, labels, pins, the user's own, what the packs change while compared, the player.

use std::{ops::RangeInclusive, rc::Rc};

use client::map::{
    heading::Bearing,
    player::Shape,
    state::{Face, Saved, View},
};
use gpui_kit::{
    App, BorderStyle, Bounds, ContentMask, Context, DispatchPhase, Hitbox, Hsla, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels,
    TransformationMatrix, Window, point, px, quad, radians, rgb, size,
};
use map_scene::{
    camera::{Camera, Pixel, extent},
    pins::{self, GROUP_RADIUS, off_stage},
};
use model::{Map, Point, Tiles};

use super::{
    PaintLook, Stage, Walk,
    label::{LabelStyle, text},
    marks::drawn_at,
    route::Routing,
};
use crate::{
    Load,
    map::{
        board::{Changed, Marks, Pinned, Place},
        markers::{FOUND_OPACITY, Look, Marker, ink},
    },
    ui::assets::Icon,
};

const PLAYER: f32 = 34.;
const CONE: f32 = 96.;
// The way the player last went, while they stand.
const STALE: f32 = 0.4;
// Opacity of a region's fill while hovered, and of its outline at rest.
const REGION_FILL: f32 = 0.16;
const REGION_LINE: f32 = 0.7;
// A group of pins: the ring's width and opacity.
const RING: (f32, f32) = (1.5, 0.7);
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
        let area = self.size();
        let spans = self.spans(pyramid);
        if self.camera.is_none() {
            self.camera = Some(home(&map, pyramid, area, &spans));
        }
        if let Some((to, close)) = self.brought.take() {
            self.bring(to, close, pyramid);
        }
        let (mini, heading_up) = self
            .live
            .as_ref()
            .map(|live| live.read(cx))
            .map_or((None, None), |live| (Some(live.span(pyramid.max_zoom, self.tile)), Some(live.heading_up())));
        // Within this set's levels: a view kept from another set may lie outside them.
        if let Some(camera) = &mut self.camera {
            camera.span = mini.unwrap_or(camera.span).clamp(*spans.start(), *spans.end());
        }
        self.animate(&spans, player, window);
        if let Some(heading_up) = heading_up {
            self.face(heading_up);
        }
        if let (Some(within), Some(camera)) = (pyramid.bounds, &mut self.camera) {
            camera.keep_in(within, area);
        }
        let Some(camera) = self.camera else { return };
        // Tiles load where a zoom ends and a followed player's last fix is: the views passed would only take loads.
        let end = self.rest(camera, player.filter(|_| self.follow).map(|player| player.at), pyramid);
        // The minimap only zooms.
        if mini.is_none() {
            self.follow_mouse(hitbox, window, cx);
        }

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.paint_tiles(pyramid, &camera, &end, window, cx);
            let zoom = (camera.span / self.tile).log2() as f32;
            if prefs.look.regions {
                self.paint_regions(&map, prefs, &camera, zoom, window);
            }
            // The minimap of a tracked pin shows it alone.
            if !(self.live.is_some() && shot.route.is_some()) {
                let markers = self.markers(&map, &camera, cx);
                self.paint_pins(&shot, &markers, &camera, window, cx);
                let (open, moving) = (shot.mark.as_deref(), self.moving(&camera));
                self.paint_marks(&shot.marks, open, moving.as_ref(), &camera, paint_look.palette, window, cx);
                if let Some(changed) = &shot.changed {
                    self.paint_changes(&map, changed, &shot.marks, (open, moving.as_ref()), &camera, paint_look, window, cx);
                }
                let pins = markers
                    .iter()
                    .filter(|marker| marker.count == 1)
                    .filter_map(|marker| Some((marker.at, map.pins[marker.pin].position?)));
                let marks = shot.marks.order(open).filter_map(|mark| Some((drawn_at(mark, moving.as_ref()), mark.position?)));
                self.paint_rises(&map, pins.chain(marks), &camera, paint_look, window, cx);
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

    /// What this frame paints, copied out of the board, and where the player is; none before the map is in.
    fn shot<'a>(&mut self, look: &'a PaintLook, cx: &App) -> Option<(Option<Walk>, Shot<'a>)> {
        let board = self.board.read(cx);
        let Load::Ready(map) = &board.map else { return None };
        let player =
            board.player.zip(map.frame.as_ref()).map(|(position, frame)| Walk { at: frame.to_map(position), bearing: board.bearing });
        let (selected, mark) = match self.live {
            Some(_) => self.nearby(map, cx),
            None => (board.selected, board.mark.clone()),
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

    /// The regions shown at `zoom` and not hidden: outlined, the hovered one filled too.
    fn paint_regions(&mut self, map: &Map, view: &View, camera: &Camera, zoom: f32, window: &mut Window) {
        let (origin, area) = (self.bounds.origin, self.size());
        let regions = map.regions.iter().zip(&self.shown.regions).enumerate();
        let shown = |region: &model::Region| shows(region.zoom, zoom) && !view.filters.hidden_regions.contains(&region.id);
        for (index, (region, extents)) in regions.filter(|(_, (region, _))| shown(region)) {
            // A miter (lyon's limit is 4) reaches up to twice the stroke's width past a corner.
            let (hovered, pad) = (self.shown.hovered_region == Some(index), f64::from(region.thickness) * 2.);
            // An outline is tessellated anew each frame: none for a ring off the view.
            for (ring, extent) in region.outlines.iter().zip(extents) {
                let Some((low, high)) = *extent else { continue };
                let ((left, top), (right, bottom)) = camera.view_box(low, high, area);
                if right < -pad || bottom < -pad || left > area.0 + pad || top > area.1 + pad {
                    continue;
                }
                self.corners.clear();
                self.corners.extend(ring.iter().map(|at| place(origin, camera.to_view(*at, area))));
                if hovered && let Some(fill) = path(&self.corners, PathBuilder::fill()) {
                    window.paint_path(fill, Hsla { a: REGION_FILL, ..rgb(region.color).into() });
                }
                if let Some(outline) = path(&self.corners, PathBuilder::stroke(px(region.thickness))) {
                    window.paint_path(outline, Hsla { a: if hovered { 1. } else { REGION_LINE }, ..rgb(region.color).into() });
                }
            }
        }
    }

    /// The map's pins on the view, and their groups with a count; the hovered pin over the rest, and over all the selected
    /// one, which shows even when a filter or a group hides it.
    fn paint_pins(&mut self, shot: &Shot, markers: &[pins::Marker], camera: &Camera, window: &mut Window, cx: &mut App) {
        let (origin, area, map, look) = (self.bounds.origin, self.size(), &shot.map, shot.look);
        let off = |tip| off_stage(tip, area);
        for marker in markers {
            let (x, y) = camera.to_view(marker.at, area);
            if off((x, y)) {
                continue;
            }
            if marker.count > 1 {
                let color = map.categories[map.pins[marker.pin].group.0].color;
                let (center, side) = (place(origin, (x, y)), GROUP_RADIUS as f32 * 2.);
                let alpha = if marker.found { FOUND_OPACITY } else { 1. };
                let (fill, mark_ink): (Hsla, Hsla) = (rgb(color).into(), rgb(ink(color, look.palette)).into());
                let (fill, ring, mark_ink) = (fill.opacity(alpha), Hsla { a: RING.1 * alpha, ..mark_ink }, mark_ink.opacity(alpha));
                window.paint_quad(quad(disc(center, side), px(side / 2.), fill, px(RING.0), ring, BorderStyle::default()));
                let count = self.shown.counts.entry(marker.count).or_insert_with(|| marker.count.to_string().into()).clone();
                text(count, center, LabelStyle { height: look.count_size, color: mark_ink, shadow: false }, look, window, cx);
            } else if self.look(marker.pin, shot.selected) == Look::Plain {
                self.paint_marker(shot, marker.pin, (x, y), window, cx);
            }
        }
        // The hovered pin over the rest, again by iterating: nothing is collected per frame.
        for marker in markers.iter().filter(|marker| marker.count == 1) {
            let at = camera.to_view(marker.at, area);
            if !off(at) && self.look(marker.pin, shot.selected) == Look::Hovered {
                self.paint_marker(shot, marker.pin, at, window, cx);
            }
        }
        // The selected pin shows even when a filter or a group hides it, and over the rest.
        if let Some(pin) = shot.selected {
            let tip = camera.to_view(map.pins[pin].at, area);
            self.paint_marker(shot, pin, tip, window, cx);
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

    pub(super) fn markers(&mut self, map: &Map, camera: &Camera, cx: &App) -> Rc<Vec<pins::Marker>> {
        let step = pins::step_of(camera.span);
        if let Some((_, markers)) = self.shown.markers.as_ref().filter(|(held, _)| *held == step) {
            return markers.clone();
        }
        let board = self.board.read(cx);
        let span = pins::step_span(step);
        let deepest = board.saved.view().tile_set_of(map).1.tiles.max_zoom;
        let close = span >= self.tile * 2f64.powi(deepest.into()) * 0.9;
        let view = board.saved.view();
        let clusters = view.look.clusters && (self.live.is_none() || view.look.mini_clusters);
        let found = |index: usize| board.saved.found(&map.pins[index].id);
        let markers =
            Rc::new(pins::markers(map.pins.iter().map(|pin| pin.at), |index| board.shows(map, index), found, span, close || !clusters));
        self.shown.markers = Some((step, markers.clone()));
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

    fn paint_marker(&mut self, shot: &Shot, index: usize, tip: Pixel, window: &mut Window, cx: &App) {
        let look = self.look(index, shot.selected);
        self.paint_marker_as(shot, index, tip, look, window, cx);
    }

    fn paint_marker_as(&mut self, shot: &Shot, index: usize, tip: Pixel, look: Look, window: &mut Window, cx: &App) {
        let pin = &shot.map.pins[index];
        let found = shot.saved.found(&pin.id);
        let fill = shot.map.categories[pin.group.0].color;
        let marker = Marker { fill, look, found, level: pin.level };
        self.paint_grouped(marker, Some(&Face::Map(pin.group)), tip, shot.look.palette, window, cx);
    }

    /// The tracked pin as a selected one, over the rest: it shows where a filter or a group hides it too.
    fn paint_target(&mut self, shot: &Shot, route: &Routing, camera: &Camera, window: &mut Window, cx: &App) {
        let tip = camera.to_view(route.at, self.size());
        match &route.place {
            Place::Map(index) => self.paint_marker_as(shot, *index, tip, Look::Selected, window, cx),
            Place::Mine(id) => {
                let Some(mark) = shot.saved.pin(id) else { return };
                let (marks, found) = (&shot.marks, shot.saved.found_mine(mark));
                let marker = Marker { fill: marks.layers.color_of(mark), look: Look::Selected, found, level: None };
                self.paint_grouped(marker, marks.layers.face_of(mark), tip, shot.look.palette, window, cx);
            }
        }
    }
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

fn path(corners: &[gpui_kit::Point<Pixels>], mut builder: PathBuilder) -> Option<gpui_kit::Path> {
    let (first, rest) = corners.split_first()?;
    builder.move_to(*first);
    rest.iter().for_each(|corner| builder.line_to(*corner));
    builder.close();
    builder.build().ok()
}
