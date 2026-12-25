//! The APP tab: the language, the window, what a capture takes, the proxy.

use client::profile::OverlayMode;
use gpui_kit::{Context, IntoElement, div, prelude::*};
use tweak_ui::widgets::switch;

use super::{Prefs, Setting, SettingsView, language::LANGUAGE, proxy::PROXY, setting};
use crate::ui::{key, text::t};

const CLOSE_TO_TRAY: Setting = Setting::new(key::CLOSE_TO_TRAY, key::CLOSE_TO_TRAY_HINT);
const ASK_UNCONFIRMED: Setting = Setting::new(key::RUN_UNCONFIRMED_ASK, key::RUN_UNCONFIRMED_ASK_HINT);
/// Found by its name alone: its hint depends on where the overlay is drawn.
const HIDE_FROM_CAPTURE: Setting = Setting::bare(key::HIDE_FROM_CAPTURE);

impl SettingsView {
    pub(super) fn app_listed() -> Vec<Setting> {
        vec![LANGUAGE, CLOSE_TO_TRAY, ASK_UNCONFIRMED, HIDE_FROM_CAPTURE, PROXY]
    }

    pub(super) fn app(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let language = self.language_row(cx);
        let prefs = self.settings.read(cx).prefs();
        let (close_to_tray, hidden, ask_unconfirmed) = (!prefs.quit_on_close, prefs.hide_from_capture, !prefs.skip_unconfirmed_warning);
        let in_game = prefs.overlay().here() == OverlayMode::InGame;
        let toggle = |id: &'static str, entry: Setting, on: bool, set: fn(&mut Prefs, bool)| {
            setting(&entry, cx).child(
                switch(id, t(cx, entry.title), on, cx)
                    .on_press(cx.listener(move |view, _, _, cx| view.edit_prefs(|prefs| set(prefs, !on), cx))),
            )
        };
        // The in-game overlay is drawn in the game's own picture, which a capture takes whole.
        let capture =
            Setting { hint: Some(if in_game { key::HIDE_FROM_CAPTURE_INSIDE } else { key::HIDE_FROM_CAPTURE_HINT }), ..HIDE_FROM_CAPTURE };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(language)
            .child(toggle("close-to-tray", CLOSE_TO_TRAY, close_to_tray, |p, on| p.quit_on_close = !on))
            // On until ALWAYS PLAY was pressed in the question itself.
            .child(toggle("unconfirmed-ask", ASK_UNCONFIRMED, ask_unconfirmed, |p, on| p.skip_unconfirmed_warning = !on))
            .child(toggle("hide-from-capture", capture, hidden, |p, on| p.hide_from_capture = on))
            .child(self.proxy_row(cx).border_b_0())
    }
}
