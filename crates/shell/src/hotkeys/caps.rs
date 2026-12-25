//! The hotkey caps of a cheat: one per slot, one per value key; a click binds it, a right click opens its menu.

use client::{
    bindings::{Flags, Target, ValueKey, cap},
    profile::Collection,
    trainer::Sheet,
};
use gpui_kit::{App, Div, ElementId, Entity, SharedString, component::h_flex, prelude::*};
use i18n::Key;
use model::Ref;
use tweak_ui::{
    Role, tokens,
    widgets::{Press, WithTip, keycap_button, tip},
};

use super::{Hotkeys, menu::keys_menu};
use crate::ui::{key, text::t};

pub fn slot(hotkeys: &Entity<Hotkeys>, sheet: &Sheet, (index, slot): (usize, usize), label: &SharedString, cx: &App) -> Div {
    let cheat = &sheet.cheats()[index];
    let target = slot_target(sheet, (index, slot));
    let unbound = sheet.hotkeys[index][slot].is_none();
    let face =
        Face { ids: (("cap", index * 2 + slot).into(), ("slot", index * 2 + slot).into()), label, unbound, hint: key::HOTKEYS_BIND_HINT };
    key_cap(hotkeys, target, face, |keys| cap(cheat.kind, slot, keys), cx)
}

pub fn slot_target(sheet: &Sheet, (index, slot): (usize, usize)) -> Target {
    Target::Cheat { trainer: sheet.trainer.clone(), cheat: sheet.cheats()[index].id.clone(), slot }
}

/// The cap of `key`, the value key `target`, labelled `label`.
pub fn value_cap(hotkeys: &Entity<Hotkeys>, target: Target, key: &ValueKey, label: &SharedString, cx: &App) -> Div {
    // By its id: an index would name another key once one before it is removed.
    let ids = (("value-cap", key.id).into(), ("value-slot", key.id).into());
    let face = Face { ids, label, unbound: key.chord.is_none(), hint: key::HOTKEYS_BIND_HINT_VALUE };
    key_cap(hotkeys, target, face, str::to_owned, cx)
}

/// The cap of a collection's hotkey; it says what it is while it has none.
pub fn collection_cap(hotkeys: &Entity<Hotkeys>, trainer: &Ref, collection: &Collection, cx: &App) -> Div {
    let (id, chord) = (collection.id, collection.chord());
    let label = chord.map_or_else(|| t(cx, key::HOTKEYS_MENU), |chord| chord.to_string().into());
    let ids = (("collection-cap", id).into(), ("collection-slot", id).into());
    let face = Face { ids, label: &label, unbound: chord.is_none(), hint: key::HOTKEYS_BIND_HINT_VALUE };
    key_cap(hotkeys, Target::Collection { trainer: trainer.clone(), id }, face, str::to_owned, cx)
}

/// What a key says of itself where it is only read: the keys it clashes with, else its block or hold.
pub fn remark(hotkeys: &Hotkeys, target: &Target, cx: &App) -> Option<(Role, SharedString)> {
    if let Some(clash) = hotkeys.clash(target) {
        return Some((Role::Warning, clash.read.clone()));
    }
    flagged(hotkeys.flags(target)).map(|said| (Role::Info, t(cx, said)))
}

fn flagged(flags: Flags) -> Option<Key> {
    match (flags.block, flags.hold) {
        (true, true) => Some(key::HOTKEYS_BLOCKED_HELD_TIP),
        (true, false) => Some(key::HOTKEYS_BLOCKED_TIP),
        (false, true) => Some(key::HOTKEYS_HELD_TIP),
        (false, false) => None,
    }
}

/// A cap's ids (its own and its menu area's), its label, whether it has no keys and its hint while it waits for keys.
struct Face<'a> {
    ids: (ElementId, ElementId),
    label: &'a SharedString,
    unbound: bool,
    hint: Key,
}

fn key_cap(
    hotkeys: &Entity<Hotkeys>,
    target: Target,
    Face { ids: (id, area), label, unbound, hint }: Face,
    held_text: impl FnOnce(&str) -> String,
    cx: &App,
) -> Div {
    let tk = tokens(cx);
    let bound = hotkeys.read(cx);
    let held = bound.held(&target);
    let clash = bound.clash(&target).filter(|_| held.is_none()).map(|clash| clash.tip.clone());
    let quiet = clash.is_none() && held.is_none();
    let said = flagged(bound.flags(&target)).filter(|_| quiet);
    let text: SharedString = match held {
        Some(held) => held_text(&held.map_or_else(|| t(cx, key::HOTKEYS_PRESS_KEYS).to_string(), |chord| chord.to_string())).into(),
        None => label.clone(),
    };
    let unbound = held.is_none() && unbound;
    let (cancel, bind) = (hotkeys.clone(), hotkeys.clone());
    let pressed = target.clone();
    let cap = keycap_button(id, text.clone(), text, cx)
        // A lone dash needs room around it to read as a cap.
        .when(unbound, |cap| cap.text_color(tk.color.text_4).px(tk.u(2.5)))
        .when(clash.is_some(), |cap| cap.border_color(tk.color.warning.edge).no_hover())
        .when(said.is_some(), |cap| cap.border_color(tk.color.info.edge).no_hover())
        .when(held.is_some(), |cap| {
            cap.border_color(tk.color.accent.edge)
                .text_color(tk.color.accent.ink)
                .on_mouse_down_out(move |_, _, cx| cancel.update(cx, |hotkeys, cx| hotkeys.cancel(cx)))
        })
        .pinned(held.is_some().then(|| tip(t(cx, hint))))
        .on_press(move |_, window, cx| bind.update(cx, |hotkeys, cx| hotkeys.capture(pressed.clone(), window, cx)));
    let area = h_flex().id(area).min_w_0().child(cap);
    let menu = keys_menu(hotkeys, &target, area, cx);
    let said = clash.or_else(|| said.map(|said| t(cx, said)));
    match said {
        Some(said) => h_flex().min_w_0().child(menu.tip(tip(said))),
        None => h_flex().min_w_0().child(menu),
    }
}
