//! The status bar's mark that an update waits for a restart, and the question a click asks.

use gpui_kit::{App, Entity, IntoElement, Window, prelude::*};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Shade, Size, Variant, button, dialog, text},
};

use super::{Mode, Status, Updates};
use crate::ui::{
    dialog::{card, message, show},
    key, status_button,
    text::{t, tf},
};

/// `None` until a release is fetched, or could not be: before that there is nothing to do about it.
pub fn chip(updates: &Entity<Updates>, cx: &App) -> Option<impl IntoElement> {
    let (version, restarts) = match updates.read(cx).status() {
        // Under Wine there is nothing to ask: its notes say when it installs.
        Status::Ready(version) => (version.to_string(), !client::wine()),
        Status::InstallFailed(version) => (version.to_string(), false),
        _ => return None,
    };
    let label = tf(cx, key::UPDATE_CHIP_AVAILABLE, &[("version", Arg::Str(&version))]);
    let tk = tokens(cx);
    let updates = updates.clone();
    Some(
        status_button("update-chip", label.clone(), cx)
            .gap(tk.u(2.))
            .on_press(move |_, window, cx| match restarts {
                true => ask(updates.clone(), &version, window, cx),
                false => updates.update(cx, |updates, cx| updates.present(Mode::Available, cx)),
            })
            .child(Shade::Solid(tk.color.accent.base).square(7.))
            .child(text(Text::Meta, label, cx).text_color(tk.color.accent.ink)),
    )
}

/// Restart now, or leave it to the quit; a live trainer leaves only the quit.
fn ask(updates: Entity<Updates>, version: &str, window: &mut Window, cx: &mut App) {
    let title = tf(cx, key::UPDATE_ASK_TITLE, &[("version", Arg::Str(version))]);
    let asked = dialog(title.clone(), move |handle, _, cx| {
        let state = updates.read(cx);
        let (words, can_restart) = (t(cx, state.caution(cx).unwrap_or(key::UPDATE_ASK)), state.can_restart(cx));
        let (later, updates) = (handle.clone(), updates.clone());
        let buttons = [
            button("update-later", t(cx, key::UPDATE_LATER), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(move |_, window, cx| later.close(window, cx)),
            button("update-restart", t(cx, key::UPDATE_RESTART), Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press_unless(!can_restart, move |_, _, cx| updates.update(cx, |updates, cx| updates.restart(cx))),
        ];
        card(title.clone(), Some(handle), message(words, buttons, cx), cx)
    });
    show(asked, window, cx);
}
