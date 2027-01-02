//! The app's keys as the overlay shows them: PIN HERE's caps for the map's `⋯`, the overlay's key for the hero, and a
//! `key_hint`: what a key does, its key.

use client::bindings::Global;
use gpui_kit::{AnyElement, AnyView, App, ElementId, Entity, IntoElement, SharedString, component::h_flex, prelude::*};
use i18n::Key as Message;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, clipped, keycap, pressable},
};

use super::Layer;
use crate::{
    hotkeys::{GlobalCap, Hotkeys, key_text},
    ui::text::t,
};

/// PIN HERE's and PIN HERE WITH A SHOT's caps, for the map's `⋯`.
pub fn pin_caps(hotkeys: &Entity<Hotkeys>, cx: &mut App) -> [AnyView; 2] {
    [Global::PinHere, Global::PinShot].map(|global| GlobalCap::make(global, true, hotkeys, cx).into())
}

/// The overlay's hotkey as the hero shows it.
pub fn overlay_hotkey(layer: &Layer) -> SharedString {
    key_text(layer.hotkey())
}

/// `global`'s key beside what it does, plain. Over the game only a bound key says anything; in a dock the hint is a
/// click, a sample's (not `live`) excepted.
pub(super) fn key_hint(
    layer: &Entity<Layer>,
    global: Global,
    id: &'static str,
    label: Message,
    (docked, live): (bool, bool),
    cx: &App,
) -> Option<AnyElement> {
    let keys = layer.read(cx).key(global).map(|keys| key_text(Some(keys)));
    if keys.is_none() && !docked {
        return None;
    }
    let label = t(cx, label);
    // What it does at the start, its key at the end.
    let row = h_flex()
        .w_full()
        .min_w_0()
        .items_center()
        .justify_between()
        .gap(tokens(cx).u(2.))
        .child(clipped((ElementId::from(id), "label"), Text::Label, label.clone()).min_w_0())
        .children(keys.map(|keys| keycap((ElementId::from(id), "key"), keys, cx)));
    if !(docked && live) {
        return Some(row.text_color(tokens(cx).color.text_2).into_any_element());
    }
    let layer = layer.clone();
    // A link has no face, so the hint stays in line with the text. Occluding, its press never also drags the dock.
    let click = pressable(id, label, Variant::Link, Role::Neutral, Size::Md, cx)
        .occlude()
        .w_full()
        .child(row)
        .on_press(move |_, _, cx| layer.read(cx).press(global));
    Some(click.into_any_element())
}
