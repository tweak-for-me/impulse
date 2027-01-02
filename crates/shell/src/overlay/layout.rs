//! The docks: their ids, the toolbar's order and where each opens first.

use gpui_kit::{Bounds, Pixels, SharedString, Size, point, px, size};
use i18n::Key;
use tweak_ui::widgets::EDGE_AREA;

use super::{
    cards::{keys, nearby, track},
    docks::{self, Behaviour, Spec, Title},
};
use crate::ui::{Credit, assets::Icon, key};

pub const MODS: &str = "mods";
pub(super) const MAP: &str = "map";
pub(super) const SESSION: &str = "session";
pub(super) const MINIMAP: &str = "minimap";
pub(super) const NEARBY: &str = "nearby";
pub(super) const TOASTS: &str = "toasts";
pub(super) const TRACKING: &str = "tracking";
pub(super) const KEYS: &str = "keys";
// The top bar's height, where the docks start; the screen edge's margin; the first columns' widths.
pub(super) const TOP: f32 = 88.;
pub(super) const EDGE: f32 = 24.;
pub(super) const GAP: f32 = 16.;
const LIST: f32 = 560.;
const SIDE: f32 = 320.;
const BAR: f32 = 760.;

/// Hidden until toggled, moved by its header only, keeping its first size, not on an edge.
const PLAIN: Behaviour = Behaviour { smallest: None, full: None, shown: false, body_moves: false, fits: false, edge: false, bare: false };

const fn dock(id: &'static str, title: Key, icon: Icon, first: fn(Size<Pixels>) -> Bounds<Pixels>, behaviour: Behaviour) -> Spec {
    Spec { id: SharedString::new_static(id), title: Title::Ours(title), icon, credit: None, first, behaviour }
}

pub(super) static MODS_DOCK: Spec = dock(
    MODS,
    key::OVERLAY_DOCK_MODS,
    Icon::Mods,
    list_first,
    Behaviour { smallest: Some(size(px(420.), px(240.))), shown: true, ..PLAIN },
);

// Wide enough for the map's `⋯` beside its buttons.
pub(super) static MAP_DOCK: Spec = dock(
    MAP,
    key::OVERLAY_DOCK_MAP,
    Icon::Map,
    map_first,
    Behaviour { smallest: Some(size(px(420.), px(280.))), full: Some(full), shown: true, ..PLAIN },
);

pub(super) static SESSION_DOCK: Spec =
    dock(SESSION, key::OVERLAY_DOCK_SESSION, Icon::Clock, side_first, Behaviour { shown: true, ..PLAIN });

// Those below also show over the game while Impulse is behind it.
pub(super) static MINIMAP_DOCK: Spec = dock(
    MINIMAP,
    key::OVERLAY_DOCK_MINIMAP,
    Icon::Player,
    minimap_first,
    Behaviour { smallest: Some(size(px(200.), px(200.))), body_moves: true, ..PLAIN },
);

// While a pin is near. As tall as the toast, which says more or less.
pub(super) static NEARBY_DOCK: Spec =
    dock(NEARBY, key::OVERLAY_DOCK_NEARBY, Icon::Pin, nearby_first, Behaviour { body_moves: true, fits: true, ..PLAIN });

// While a note shows: where the notes slide in. Moved up and down by its body.
pub(super) static TOASTS_DOCK: Spec =
    dock(TOASTS, key::OVERLAY_DOCK_TOASTS, Icon::Bell, toasts_first, Behaviour { body_moves: true, edge: true, ..PLAIN });

// While a pin is tracked. As tall as its strip.
pub(super) static TRACKING_DOCK: Spec =
    dock(TRACKING, key::OVERLAY_DOCK_TRACKING, Icon::Navigation, tracking_first, Behaviour { body_moves: true, fits: true, ..PLAIN });

// While a pin is aimed at or moved.
pub(super) static KEYS_DOCK: Spec = dock(
    KEYS,
    key::WORLD_SHORTCUTS,
    Icon::Keyboard,
    keys_first,
    Behaviour { shown: true, body_moves: true, fits: true, bare: true, ..PLAIN },
);

/// A plugin's dock, by its qualified id. Shown till the user hides it: they installed it for this.
pub(super) fn plugin_dock(id: SharedString, title: SharedString, credit: Credit) -> Spec {
    let behaviour = Behaviour { shown: true, smallest: Some(size(px(280.), px(160.))), ..PLAIN };
    Spec { id, title: Title::Said(title), icon: Icon::Code, credit: Some(credit), first: plugin_first, behaviour }
}

/// The toolbar's order.
pub(super) static DOCKS: [&Spec; 8] =
    [&MODS_DOCK, &MAP_DOCK, &SESSION_DOCK, &MINIMAP_DOCK, &NEARBY_DOCK, &TRACKING_DOCK, &TOASTS_DOCK, &KEYS_DOCK];

fn plugin_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    let side = side_first(screen);
    Bounds::new(point(side.origin.x, side.bottom() + px(GAP)), side.size)
}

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

/// Low in the middle.
fn keys_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    let size = size(px(BAR).min(screen.width - px(2. * EDGE)), docks::tall(keys::TALLEST));
    Bounds::new(point((screen.width - size.width) / 2., screen.height - size.height - px(EDGE)), size)
}

/// The notes' box, its border around: on the right, under the top bar.
fn toasts_first(screen: Size<Pixels>) -> Bounds<Pixels> {
    let width = EDGE_AREA.width + px(2.);
    Bounds::new(point(screen.width - width, px(TOP)), size(width, docks::tall(f32::from(EDGE_AREA.height))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_docks_keep_their_order_and_ways() {
        let least = |w, h| Some(size(px(w), px(h)));
        let ways = DOCKS.map(|spec| {
            let Behaviour { smallest, full, shown, body_moves, fits, edge, bare } = spec.behaviour;
            (spec.id.as_str(), smallest, [full.is_some(), shown, body_moves, fits, edge, bare])
        });
        let expected = [
            (MODS, least(420., 240.), [false, true, false, false, false, false]),
            (MAP, least(420., 280.), [true, true, false, false, false, false]),
            (SESSION, None, [false, true, false, false, false, false]),
            (MINIMAP, least(200., 200.), [false, false, true, false, false, false]),
            (NEARBY, None, [false, false, true, true, false, false]),
            (TRACKING, None, [false, false, true, true, false, false]),
            (TOASTS, None, [false, false, true, false, true, false]),
            (KEYS, None, [false, true, true, true, false, true]),
        ];
        assert_eq!(ways, expected);
    }
}
