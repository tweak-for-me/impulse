//! How the pin in your sights tells its actions, and which of them.

use client::{
    bindings::Global,
    map::world::{Help, Settings},
};
use gpui_kit::{App, Div, SharedString, component::h_flex, prelude::*};
use i18n::Key as Name;
use model::Key;
use tweak_ui::{
    tokens,
    widgets::{Press, Side, Size, WithTip, segmented, tip, toggle_chip},
};

use super::{Pins, row, section};
use crate::{
    hotkeys::{caption, hint, key_text, pin_action},
    ui::{key, text::t},
};

const HELP: [(Help, Name); 3] = [(Help::Off, key::OFF), (Help::Bar, key::WORLD_KEYS_BAR), (Help::Wheel, key::WORLD_KEYS_WHEEL)];

impl Pins {
    /// The wheel opens only `inside` the game: over it the bar comes in its place.
    pub(super) fn keys(&self, now: Settings, inside: bool, cx: &App) -> Div {
        let title = t(cx, key::WORLD_SHORTCUTS);
        let offered = if inside { &HELP[..] } else { &HELP[..2] };
        let labels = offered.iter().map(|&(_, label)| t(cx, label));
        let at = offered.iter().position(|&(help, _)| help == now.help).unwrap_or(1);
        let set = self.change(|world, at: usize| world.help = HELP[at].0);
        let help = segmented("world-help", title, labels, at, move |at, _, cx| set(at, cx)).size(Size::Sm);
        let rows = section(key::WORLD_SHORTCUTS, help, cx);
        let way = match offered[at].0 {
            Help::Off => return rows,
            Help::Bar => self.switch(key::WORLD_HOLD_MODIFIERS, None, now.hold, |world, on| world.hold = on, cx),
            Help::Wheel => row(caption(Global::PinWheel), Some(hint(Global::PinWheel)), self.wheel.clone(), cx),
        };
        rows.child(way).child(self.actions(now, cx))
    }

    fn actions(&self, now: Settings, cx: &App) -> Div {
        let tk = tokens(cx);
        let hotkeys = self.hotkeys.read(cx);
        h_flex().flex_wrap().gap(tk.u(2.)).pt(tk.u(1.)).children(Global::FOCUS.map(|action| {
            let (label, glyph) = pin_action(action);
            let bound = hotkeys.global(action);
            let on = now.shows_action(action);
            let set = self.change(move |world, on| {
                if let Some(visible) = world.action_visibility_mut(action) {
                    *visible = on;
                }
            });
            let whole = bound.map_or_else(|| t(cx, key::HOTKEYS_NONE), |key| key_text(Some(key)));
            toggle_chip(action.name(), t(cx, label), glyph.path(), shortcut(action, bound), on, cx)
                .on_press(move |_, _, cx| set(!on, cx))
                .tip(tip(whole).side(Side::Left))
        }))
    }
}

/// The default modifiers go without saying: the tip has the whole key.
fn shortcut(action: Global, key: Option<Key>) -> SharedString {
    key_text(key.map(|key| {
        let (modifiers, bare) = key.parts();
        if action.default_key().is_some_and(|own| own.parts().0 == modifiers) { bare } else { key }
    }))
}

#[test]
fn shortcuts_keep_custom_modifiers_and_unbound_actions() {
    let action = Global::PinFound;
    assert_eq!(shortcut(action, action.default_key()).as_ref(), "G");
    let custom = model::Chord::from_vks(&[0x11, 0x51, 5]).and_then(Key::from_chord);
    assert_eq!(shortcut(action, custom).as_ref(), "CTRL+Q+MB4");
    assert_eq!(shortcut(action, None).as_ref(), "-");
}
