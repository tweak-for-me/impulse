//! The cap of one of the app's own hotkeys, in Settings, a HUD dock and the map's `⋯`: its key, PRESS KEYS while it is
//! being bound; a press binds it, a right press opens its menu.

use client::bindings::{Global, Target};
use gpui_kit::{App, AppContext as _, Context, Entity, IntoElement, Render, SharedString, Window, component::h_flex, prelude::*, px};
use i18n::Key as Message;
use model::Key;
use tweak_ui::{
    tokens,
    widgets::{Press, WithTip, keycap_button, tip},
};

use super::{Hotkeys, menu::keys_menu};
use crate::{
    settings::Setting,
    ui::{assets::Icon, key, redraw_on, text::t},
};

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
        let target = Target::Global(self.global);
        let hotkeys = self.hotkeys.read(cx);
        let held = hotkeys.held(&target);
        let clash = hotkeys.clash(&target).filter(|_| held.is_none()).map(|clash| clash.tip.clone());
        let text: SharedString = match held {
            Some(held) => held.map_or_else(|| t(cx, key::HOTKEYS_PRESS_KEYS), |chord| chord.to_string().into()),
            None => key_text(hotkeys.global(self.global)),
        };
        let tk = tokens(cx);
        let id = self.global.name();
        let cap = keycap_button(id, text, t(cx, caption(self.global)), cx)
            // A long preview while binding truncates instead of covering the label.
            .max_w(px(220.))
            .when(!self.small, |cap| cap.px(tk.u(2.5)).py(tk.u(1.25)))
            .when(clash.is_some(), |cap| cap.border_color(tk.color.warning.edge).no_hover())
            .when(held.is_some(), |cap| {
                cap.border_color(tk.color.accent.base)
                    .text_color(tk.color.accent.ink)
                    .on_mouse_down_out(cx.listener(|cap, _, _, cx| cap.hotkeys.update(cx, |hotkeys, cx| hotkeys.cancel(cx))))
            })
            .pinned(
                held.is_some()
                    .then(|| tip(t(cx, if self.global.required() { key::HOTKEYS_BIND_HINT_REQUIRED } else { key::HOTKEYS_BIND_HINT }))),
            )
            .on_press(cx.listener(move |cap, _, window, cx| {
                let target = Target::Global(cap.global);
                cap.hotkeys.update(cx, |hotkeys, cx| hotkeys.capture(target, window, cx));
            }));
        let menu = keys_menu(&self.hotkeys, &target, h_flex().id(("face", self.global as usize)).child(cap), cx);
        match clash {
            Some(said) => menu.tip(tip(said)).into_any_element(),
            None => menu.into_any_element(),
        }
    }
}

/// What `global` does, as its cap is named.
pub fn caption(global: Global) -> Message {
    match global {
        Global::Overlay => key::OVERLAY_HOTKEY,
        Global::Minimap => key::OVERLAY_MINIMAP_HOTKEY,
        Global::ZoomIn => key::OVERLAY_ZOOM_IN_HOTKEY,
        Global::ZoomOut => key::OVERLAY_ZOOM_OUT_HOTKEY,
        Global::Pins => key::WORLD_SHOW,
        Global::PinHere => key::MAP_PIN_HERE,
        Global::PinShot => key::MAP_PIN_SHOT,
        Global::PinThere => key::MAP_PIN_THERE,
        Global::PinPut => key::MAP_PIN_PUT,
        Global::PinFound => key::WORLD_FOUND,
        Global::PinTrack => key::WORLD_TRACK,
        Global::PinTravel => key::MAP_TELEPORT,
        Global::PinEdit => key::WORLD_EDIT,
        Global::PinShow => key::MAP_SHOW_ON_MAP,
        Global::PinWheel => key::WORLD_WHEEL,
        Global::PinLeft => key::WORLD_LEFT,
        Global::PinRight => key::WORLD_RIGHT,
        Global::PinUp => key::WORLD_UP,
        Global::PinDown => key::WORLD_DOWN,
        Global::PinFar => key::WORLD_FAR,
        Global::PinNear => key::WORLD_NEAR,
        Global::PinFast => key::WORLD_FAST,
        Global::PinSave => key::WORLD_SAVE,
        Global::PinCancel => key::CANCEL,
        Global::PinDelete => key::MAP_DELETE,
        Global::MarkNearby => key::OVERLAY_MARK_NEARBY_HOTKEY,
        Global::ShowNearby => key::OVERLAY_SHOW_NEARBY_HOTKEY,
        Global::TeleportNearby => key::OVERLAY_TELEPORT_NEARBY_HOTKEY,
        Global::TeleportBack => key::OVERLAY_TELEPORT_BACK_HOTKEY,
        Global::TrackNext => key::OVERLAY_TRACK_NEXT_HOTKEY,
    }
}

/// The short name and glyph of a `Global::FOCUS` action.
pub fn pin_action(global: Global) -> (Message, Icon) {
    match global {
        Global::PinFound => (key::MAP_FOUND, Icon::Check),
        Global::PinTrack => (caption(global), Icon::Navigation),
        Global::PinTravel => (caption(global), Icon::Zap),
        Global::PinEdit => (caption(global), Icon::Move),
        Global::PinShow => (key::MAP_ON_MAP, Icon::Map),
        _ => unreachable!("not a pin action"),
    }
}

/// What `global`'s key does, as its Settings row says.
pub fn hint(global: Global) -> Message {
    match global {
        Global::Overlay => key::OVERLAY_HOTKEY_HINT,
        Global::Minimap => key::OVERLAY_MINIMAP_HOTKEY_HINT,
        Global::ZoomIn => key::OVERLAY_ZOOM_IN_HOTKEY_HINT,
        Global::ZoomOut => key::OVERLAY_ZOOM_OUT_HOTKEY_HINT,
        Global::Pins => key::WORLD_SHOW_HELP,
        Global::PinHere => key::HOTKEYS_PIN_HERE_HINT,
        Global::PinShot => key::HOTKEYS_PIN_SHOT_HINT,
        Global::PinThere => key::HOTKEYS_PIN_THERE_HINT,
        Global::PinPut => key::HOTKEYS_PIN_PUT_HINT,
        Global::PinFound => key::WORLD_FOUND_HELP,
        Global::PinTrack => key::WORLD_TRACK_HELP,
        Global::PinTravel => key::WORLD_TRAVEL_HELP,
        Global::PinEdit => key::WORLD_EDIT_HELP,
        Global::PinShow => key::WORLD_ON_MAP_HELP,
        Global::PinWheel => key::WORLD_WHEEL_HELP,
        Global::PinLeft | Global::PinRight => key::WORLD_SIDE_HELP,
        Global::PinUp | Global::PinDown => key::WORLD_HEIGHT_HELP,
        Global::PinFar | Global::PinNear => key::WORLD_DEPTH_HELP,
        Global::PinFast => key::WORLD_FAST_HELP,
        Global::PinSave => key::WORLD_SAVE_HELP,
        Global::PinCancel => key::WORLD_CANCEL_HELP,
        Global::PinDelete => key::WORLD_DELETE_HELP,
        Global::MarkNearby => key::OVERLAY_MARK_NEARBY_HOTKEY_HINT,
        Global::ShowNearby => key::OVERLAY_SHOW_NEARBY_HOTKEY_HINT,
        Global::TeleportNearby => key::OVERLAY_TELEPORT_NEARBY_HOTKEY_HINT,
        Global::TeleportBack => key::OVERLAY_TELEPORT_BACK_HOTKEY_HINT,
        Global::TrackNext => key::OVERLAY_TRACK_NEXT_HOTKEY_HINT,
    }
}

/// `global`'s row as Settings' search knows it.
pub fn setting(global: Global) -> Setting {
    Setting::new(caption(global), hint(global))
}

/// A key as a cap prints it; a dash for none.
pub fn key_text(key: Option<Key>) -> SharedString {
    key.map_or_else(|| "-".into(), |key| key.chord().to_string().into())
}
