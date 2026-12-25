//! What a pane shows, and where it goes in the game's frame.

use gpui_kit::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*};
use overlay_window::Area;
use tweak_ui::{tokens, widgets::EdgeToasts};

use super::Kind;
use crate::{
    map::{Maps, Minimap},
    overlay::{
        Layer,
        cards::{nearby::NearbyToast, track::TrackStrip},
    },
};

pub(super) enum Card {
    Minimap(Entity<Minimap>),
    Nearby(Entity<NearbyToast>),
    Tracking(Entity<TrackStrip>),
    Toasts(Entity<EdgeToasts>),
}

impl Card {
    pub(super) fn new(kind: Kind, maps: Entity<Maps>, layer: Entity<Layer>, rail: Entity<EdgeToasts>, cx: &mut App) -> Self {
        match kind {
            Kind::Minimap => Card::Minimap(cx.new(|cx| Minimap::new(maps.read(cx).live_map().clone(), cx))),
            Kind::Nearby => Card::Nearby(cx.new(|cx| NearbyToast::new(maps, layer, false, cx))),
            Kind::Tracking => Card::Tracking(cx.new(|cx| TrackStrip::new(maps, layer, false, cx))),
            Kind::Toasts => Card::Toasts(rail),
        }
    }

    pub fn hide(&self, window: &mut Window, cx: &mut App) {
        match self {
            Card::Minimap(map) => map.update(cx, |map, cx| map.hide(window, cx)),
            Card::Nearby(toast) => toast.update(cx, |toast, cx| toast.hide(window, cx)),
            Card::Toasts(_) | Card::Tracking(_) => {}
        }
    }
}

impl Render for Card {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self {
            Card::Minimap(minimap) => div().size_full().border_1().border_color(tokens(cx).color.stroke_2).child(minimap.clone()),
            Card::Nearby(toast) => div().size_full().child(toast.clone()),
            Card::Tracking(strip) => div().size_full().child(strip.clone()),
            Card::Toasts(rail) => div().size_full().child(rail.clone()),
        }
    }
}

/// `card`, shifted to fit inside the game's frame (at its origin when the frame is smaller).
pub(super) fn fit(card: Area, (width, height): (u32, u32)) -> Area {
    let within = |at: i32, size: u32, room: u32| at.min(room as i32 - size as i32).max(0);
    Area { left: within(card.left, card.width, width), top: within(card.top, card.height, height), ..card }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(left: i32, top: i32, width: u32, height: u32) -> Area {
        Area { left, top, width, height }
    }

    #[test]
    fn a_card_is_shifted_back_inside_the_frame() {
        assert_eq!(fit(area(900, 400, 300, 300), (1280, 720)), area(900, 400, 300, 300));
        assert_eq!(fit(area(1900, 900, 300, 300), (1280, 720)), area(980, 420, 300, 300));
        assert_eq!(fit(area(-40, -20, 300, 300), (1280, 720)), area(0, 0, 300, 300));
    }

    #[test]
    fn a_card_larger_than_the_frame_sits_at_its_origin() {
        assert_eq!(fit(area(500, 500, 300, 300), (200, 200)), area(0, 0, 300, 300));
    }
}
