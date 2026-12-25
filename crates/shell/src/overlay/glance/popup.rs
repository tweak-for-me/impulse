//! A pane's window: a popup that never takes the input, and where its frames go in the game.

use std::{cell::Cell, rc::Rc};

use anyhow::Result;
use gpui_kit::{
    App, AsyncApp, Context, Entity, IntoElement, Render, Window, WindowBackgroundAppearance, WindowHandle, WindowKind, WindowOptions, div,
    prelude::*,
};
use topmost::Area;
use tweak_ui::{tokens, widgets::EdgeToasts};

use super::{Kind, Mode};
use crate::{
    map::{Maps, Minimap},
    overlay::{
        Layer,
        cards::{nearby::NearbyToast, track::TrackStrip},
    },
};

pub(super) struct Popup {
    pub window: WindowHandle<Card>,
    pub hwnd: isize,
    pub placed: Option<(Mode, Area)>,
    // A frame of the window reached the canvas: the mirror works.
    pub delivered: Rc<Cell<bool>>,
    // The screen rect the window's frames go into the game for.
    pub mirrored: Option<Area>,
}

pub(super) async fn open(
    kind: Kind,
    maps: Entity<Maps>,
    layer: Entity<Layer>,
    rail: Entity<EdgeToasts>,
    cx: &mut AsyncApp,
) -> Result<Popup> {
    let options = WindowOptions {
        titlebar: None,
        focus: false,
        show: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        // A toast's window is as tall as its tallest card, the notes' as three: around them it is clear.
        window_background: match kind {
            Kind::Minimap => WindowBackgroundAppearance::Opaque,
            Kind::Nearby | Kind::Tracking | Kind::Toasts => WindowBackgroundAppearance::Transparent,
        },
        ..Default::default()
    };
    let window = cx
        .open_window(options, move |_, cx| {
            let card = match kind {
                Kind::Minimap => Card::Minimap(cx.new(|cx| Minimap::new(maps.read(cx).live_map().clone(), cx))),
                Kind::Nearby => Card::Nearby(cx.new(|cx| NearbyToast::new(maps, layer, false, cx))),
                Kind::Tracking => Card::Tracking(cx.new(|cx| TrackStrip::new(maps, layer, false, cx))),
                Kind::Toasts => Card::Toasts(rail),
            };
            cx.new(|_| card)
        })
        .await?;
    let hwnd = window.update(cx, |_, window, _| crate::hwnd(window))?.ok_or_else(|| anyhow::anyhow!("the HUD has no window handle"))?;
    Ok(Popup { window, hwnd, placed: None, delivered: Rc::default(), mirrored: None })
}

pub(super) enum Card {
    Minimap(Entity<Minimap>),
    Nearby(Entity<NearbyToast>),
    Tracking(Entity<TrackStrip>),
    Toasts(Entity<EdgeToasts>),
}

impl Card {
    /// The minimap lets go of its tiles.
    pub fn hide(&self, window: &mut Window, cx: &mut App) {
        if let Card::Minimap(minimap) = self {
            minimap.update(cx, |minimap, cx| minimap.hide(window, cx));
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

/// Where a layer of size `rect` goes in the game's client area: the screen `rect`'s place relative to the client area's
/// origin, shifted to fit inside it (at the origin when the area is smaller).
pub(super) fn fit(rect: Area, area: Area) -> (i32, i32) {
    ((rect.left - area.left).min(area.width - rect.width).max(0), (rect.top - area.top).min(area.height - rect.height).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(left: i32, top: i32, width: i32, height: i32) -> Area {
        Area { left, top, width, height }
    }

    #[test]
    fn a_layer_keeps_its_place_relative_to_the_client_area() {
        assert_eq!(fit(area(1500, 700, 300, 300), area(100, 50, 1920, 1080)), (1400, 650));
    }

    #[test]
    fn a_layer_is_shifted_back_inside_the_client_area() {
        assert_eq!(fit(area(1900, 900, 300, 300), area(0, 0, 1280, 720)), (980, 420));
        assert_eq!(fit(area(-40, -20, 300, 300), area(0, 0, 1280, 720)), (0, 0));
    }

    #[test]
    fn a_layer_larger_than_the_client_area_sits_at_its_origin() {
        assert_eq!(fit(area(500, 500, 300, 300), area(0, 0, 200, 200)), (0, 0));
    }
}
