//! The docks: their ids, the toolbar's order and where each opens first.

use gpui_kit::{Bounds, Pixels, Size, point, px, size};
use i18n::Key;
use tweak_ui::widgets::EDGE_AREA;

use super::{
    cards::{nearby, track},
    docks::{self, Spec},
};
use crate::ui::{assets::Icon, key};

pub(super) const MODS: &str = "mods";
pub(super) const MAP: &str = "map";
pub(super) const SESSION: &str = "session";
pub(super) const MINIMAP: &str = "minimap";
pub(super) const NEARBY: &str = "nearby";
pub(super) const TOASTS: &str = "toasts";
pub(super) const TRACKING: &str = "tracking";
// The top bar's height, where the docks start; the screen edge's margin; the first columns' widths.
pub(super) const TOP: f32 = 88.;
pub(super) const EDGE: f32 = 24.;
pub(super) const GAP: f32 = 16.;
const LIST: f32 = 560.;
const SIDE: f32 = 320.;

/// A dock hidden until toggled, moved by its header only, keeping its first size, not on an edge.
const fn dock(id: &'static str, title: Key, icon: Icon, first: fn(Size<Pixels>) -> Bounds<Pixels>) -> Spec {
    Spec { id, title, icon, first, smallest: None, full: None, shown: false, body_moves: false, fits: false, edge: false }
}

pub(super) static MODS_DOCK: Spec =
    Spec { smallest: Some(size(px(420.), px(240.))), shown: true, ..dock(MODS, key::OVERLAY_DOCK_MODS, Icon::Mods, list_first) };

// Wide enough for the map's `⋯` beside its buttons.
pub(super) static MAP_DOCK: Spec = Spec {
    smallest: Some(size(px(420.), px(280.))),
    full: Some(full),
    shown: true,
    ..dock(MAP, key::OVERLAY_DOCK_MAP, Icon::Map, map_first)
};

pub(super) static SESSION_DOCK: Spec = Spec { shown: true, ..dock(SESSION, key::OVERLAY_DOCK_SESSION, Icon::Clock, side_first) };

// The four below also show over the game while Impulse is behind it.
pub(super) static MINIMAP_DOCK: Spec = Spec {
    smallest: Some(size(px(200.), px(200.))),
    body_moves: true,
    ..dock(MINIMAP, key::OVERLAY_DOCK_MINIMAP, Icon::Player, minimap_first)
};

// While a pin is near. As tall as the toast, which says more or less.
pub(super) static NEARBY_DOCK: Spec =
    Spec { body_moves: true, fits: true, ..dock(NEARBY, key::OVERLAY_DOCK_NEARBY, Icon::Pin, nearby_first) };

// While a note shows: where the notes slide in. Moved up and down by its body.
pub(super) static TOASTS_DOCK: Spec =
    Spec { body_moves: true, edge: true, ..dock(TOASTS, key::OVERLAY_DOCK_TOASTS, Icon::Bell, toasts_first) };

// While a pin is tracked. As tall as its strip.
pub(super) static TRACKING_DOCK: Spec =
    Spec { body_moves: true, fits: true, ..dock(TRACKING, key::OVERLAY_DOCK_TRACKING, Icon::Navigation, tracking_first) };

/// The toolbar's order.
pub(super) static DOCKS: [&Spec; 7] = [&MODS_DOCK, &MAP_DOCK, &SESSION_DOCK, &MINIMAP_DOCK, &NEARBY_DOCK, &TRACKING_DOCK, &TOASTS_DOCK];

fn list_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    Bounds::new(point(px(EDGE), px(TOP)), size(px(LIST), screen.height - px(TOP + EDGE)))
}

fn map_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    let left = px(EDGE + LIST + GAP);
    Bounds::new(point(left, px(TOP)), size(screen.width - left - px(SIDE + GAP + EDGE), screen.height - px(TOP + EDGE)))
}

/// Under the top bar, within the screen's margin.
fn full(screen: Size<Pixels>) -> Bounds<Pixels> {
    Bounds::new(point(px(EDGE), px(TOP)), size(screen.width - px(2. * EDGE), screen.height - px(TOP + EDGE)))
}

fn side_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    Bounds::new(point(screen.width - px(SIDE + EDGE), px(TOP)), size(px(SIDE), px(250.)))
}

fn minimap_first(_: Size<Pixels>) -> Bounds<Pixels> {
    Bounds::new(point(px(EDGE), px(TOP)), size(px(SIDE), px(SIDE)))
}

/// Under the session, on the right.
fn tracking_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    let session = side_first(screen);
    Bounds::new(point(session.origin.x, session.bottom() + px(GAP)), size(session.size.width, docks::tall(track::TALLEST)))
}

fn nearby_first(_: Size<Pixels>) -> Bounds<Pixels> {
    Bounds::new(point(px(EDGE), px(TOP + SIDE + GAP)), size(px(SIDE), docks::tall(nearby::TALLEST)))
}

/// The notes' box, its border around: on the right, under the top bar.
fn toasts_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    let width = EDGE_AREA.width + px(2.);
    Bounds::new(point(screen.width - width, px(TOP)), size(width, docks::tall(f32::from(EDGE_AREA.height))))
}
