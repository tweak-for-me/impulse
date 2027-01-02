//! App shortcut caps in Settings, HUD docks and the map.

use client::bindings::{Global, Target};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, IntoElement, Render, SharedString, Window, component::h_flex, prelude::*,
    px,
};
use model::Key;
use tweak_ui::{
    tokens,
    widgets::{Press, WithTip, keycap_button, tip},
};

use super::{Hotkeys, caption, menu::keys_menu};
use crate::ui::{key, redraw_on, text::t};

pub struct GlobalCap {
    hotkeys: Entity<Hotkeys>,
    global: Global,
    small: bool,
}

impl GlobalCap {
    /// `small`: the kit's own size, as a menu's keycaps; else a Settings row's.
    pub fn make(global: Global, small: bool, hotkeys: &Entity<Hotkeys>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            redraw_on(&[hotkeys], cx);
            Self { hotkeys: hotkeys.clone(), global, small }
        })
    }

    pub fn global(&self) -> Global {
        self.global
    }
}

impl Render for GlobalCap {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = key_text(self.hotkeys.read(cx).global(self.global));
        app_cap(&self.hotkeys, Target::Global(self.global), t(cx, caption(self.global)), text, self.small, cx)
    }
}

pub(super) fn app_cap(
    keys: &Entity<Hotkeys>,
    target: Target,
    label: SharedString,
    text: SharedString,
    small: bool,
    cx: &App,
) -> AnyElement {
    let (id, area, required): (ElementId, ElementId, _) = match &target {
        Target::Global(global) => (global.name().into(), ("face", *global as usize).into(), global.required()),
        Target::Extra(id) => (SharedString::from(id.clone()).into(), "extra-face".into(), false),
        _ => unreachable!("not an app shortcut"),
    };
    let hotkeys = keys.read(cx);
    let held = hotkeys.held(&target);
    let clash = hotkeys.clash(&target).filter(|_| held.is_none()).map(|clash| clash.tip.clone());
    let text = match held {
        Some(held) => held.map_or_else(|| t(cx, key::HOTKEYS_PRESS_KEYS), |chord| chord.to_string().into()),
        None => text,
    };
    let tk = tokens(cx);
    let (cancel, bind, pressed) = (keys.clone(), keys.clone(), target.clone());
    let cap = keycap_button(id, text, label, cx)
        .max_w(px(220.))
        .when(!small, |cap| cap.px(tk.u(2.5)).py(tk.u(1.25)))
        .when(clash.is_some(), |cap| cap.border_color(tk.color.warning.edge).no_hover())
        .when(held.is_some(), |cap| {
            cap.border_color(tk.color.accent.base)
                .text_color(tk.color.accent.ink)
                .on_mouse_down_out(move |_, _, cx| cancel.update(cx, |hotkeys, cx| hotkeys.cancel(cx)))
        })
        .pinned(held.is_some().then(|| tip(t(cx, if required { key::HOTKEYS_BIND_HINT_REQUIRED } else { key::HOTKEYS_BIND_HINT }))))
        .on_press(move |_, window, cx| bind.update(cx, |hotkeys, cx| hotkeys.capture(pressed.clone(), window, cx)));
    let menu = keys_menu(keys, &target, h_flex().id(area).child(cap), cx);
    match clash {
        Some(said) => menu.tip(tip(said)).into_any_element(),
        None => menu.into_any_element(),
    }
}

/// A key as a cap prints it; a dash for none.
pub fn key_text(key: Option<Key>) -> SharedString {
    key.map_or_else(|| "-".into(), |key| key.chord().to_string().into())
}
