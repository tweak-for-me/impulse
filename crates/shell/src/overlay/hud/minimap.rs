//! The minimap dock: what it says with no live map, and its settings: whether it turns with the player, whether it
//! marks the Nearby pin, and its keys.

use client::bindings::Global;
use gpui_kit::{App, Context, Div, Entity, div, prelude::*};
use tweak_ui::tokens;

use crate::{
    hotkeys::{GlobalCap, Hotkeys},
    map::LiveMap,
    overlay::docks::{Tweaks, key_row, switch_row},
    ui::{key, notice_card, text::t},
};

pub(super) fn no_live_map(cx: &App) -> Div {
    let tk = tokens(cx);
    let card = notice_card(t(cx, key::OVERLAY_MINIMAP_TAG), t(cx, key::OVERLAY_NO_LIVE_MAP), t(cx, key::OVERLAY_NO_LIVE_MAP_HINT), cx);
    // A dock can be small.
    div().p(tk.u(4.)).child(card.gap(tk.u(3.)).px(tk.u(5.)).py(tk.u(8.)))
}

pub(super) fn tweaks(hotkeys: &Entity<Hotkeys>, live: Entity<LiveMap>, cx: &mut App) -> Tweaks {
    let caps = [Global::Minimap, Global::ZoomIn, Global::ZoomOut].map(|global| GlobalCap::make(global, true, hotkeys, cx));
    Tweaks::new(move |cx| {
        let (turns, accents) = (live.read(cx).heading_up(), live.read(cx).accents_nearby());
        let mut rows = vec![
            switch_row("minimap-heading-up", key::OVERLAY_HEADING_UP, turns, set(&live, LiveMap::set_heading_up), cx),
            switch_row("minimap-nearby", key::OVERLAY_MINIMAP_NEARBY, accents, set(&live, LiveMap::set_accents_nearby), cx),
        ];
        rows.extend(caps.iter().map(|cap| key_row(cap, cx)));
        rows
    })
}

/// A switch of the live map's.
fn set(live: &Entity<LiveMap>, set: fn(&mut LiveMap, bool, &mut Context<LiveMap>)) -> impl Fn(bool, &mut App) + 'static {
    let live = live.clone();
    move |on, cx| live.update(cx, |live, cx| set(live, on, cx))
}
