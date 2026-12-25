//! The tracking strip: the pin the player follows, how far and on which side, with its NEXT UNFOUND key and STOP. In the
//! TRACKING dock (the dock's frame is its face) they are clicks; over the game its window takes no input, so only the key
//! shows. As tall as what it says: its window and its dock leave the rest of their place clear.

use client::bindings::Global;
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, Render, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, clipped, dot, plate, pressable, text},
};

use crate::{
    map::{Maps, Tracking, Walked, reading},
    overlay::{Layer, caps::key_hint},
    ui::{key, redraw_on, text::t},
};

const NEXT: &str = "track-next";
/// Taller than a strip that says all.
pub(in crate::overlay) const TALLEST: f32 = 128.;

pub(in crate::overlay) struct TrackStrip {
    maps: Entity<Maps>,
    layer: Entity<Layer>,
    // In the HUD's dock: its hints take a click, and with nothing tracked a sample shows.
    docked: bool,
}

impl TrackStrip {
    pub fn new(maps: Entity<Maps>, layer: Entity<Layer>, docked: bool, cx: &mut Context<Self>) -> Self {
        let live = maps.read(cx).live_map().clone();
        redraw_on(&[&live, &layer], cx);
        cx.subscribe(&live, |_, _, _: &Walked, cx| cx.notify()).detach();
        Self { maps, layer, docked }
    }

    /// NEXT UNFOUND with its key at the end, a click in the dock.
    fn next(&self, cx: &Context<Self>) -> Option<AnyElement> {
        key_hint(&self.layer, Global::TrackNext, NEXT, key::MAP_ROUTE_NEXT, (self.docked, true), cx)
    }

    fn stop(&self, cx: &Context<Self>) -> AnyElement {
        let (label, maps) = (t(cx, key::MAP_ROUTE_STOP), self.maps.clone());
        pressable("track-stop", label.clone(), Variant::Link, Role::Neutral, Size::Sm, cx)
            .occlude()
            .w_full()
            .child(clipped("track-stop-label", Text::Label, label).min_w_0())
            .on_press(move |_, _, cx| maps.update(cx, |maps, cx| maps.stop_tracking(cx)))
            .into_any_element()
    }
}

impl Render for TrackStrip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tracking = self.maps.read(cx).live_map().read(cx).tracking(cx);
        let tk = tokens(cx);
        // Its window has no root to give it the text's color.
        let card = if self.docked { div() } else { plate(cx) };
        let card = card.w_full().flex().flex_col().gap(tk.u(1.5)).p(tk.u(3.)).text_color(tk.color.text_1);
        match tracking {
            Some(Tracking { name, course }) => {
                let words = course.map_or_else(|| t(cx, key::MAP_ROUTE_WAITING), |course| reading(&course, cx));
                let head = h_flex()
                    .min_w_0()
                    .items_center()
                    .gap(tk.u(2.))
                    .child(dot(tk.color.accent.base, 8., cx))
                    .child(clipped("track-name", Text::Name, name).flex_1().min_w_0());
                let hints = v_flex().gap(tk.u(1.5)).children(self.next(cx)).children(self.docked.then(|| self.stop(cx)));
                card.child(head).child(text(Text::Meta, words, cx).text_color(tk.color.text_2)).child(hints)
            }
            None if self.docked => card
                .child(text(Text::Hint, t(cx, key::OVERLAY_TRACKING_SAMPLE), cx).text_color(tk.color.text_3))
                .child(v_flex().gap(tk.u(1.5)).children(self.next(cx))),
            None => div(),
        }
    }
}
