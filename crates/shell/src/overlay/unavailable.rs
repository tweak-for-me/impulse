//! Under Wine, the in-game overlay that cannot come for this game: the remote panel instead, or OFF for it.

use gpui_kit::{App, Context, Entity, IntoElement, Render, Window};
use tweak_ui::{
    Role,
    widgets::{DialogHandle, Press, Size, Variant, button},
};

use super::InGame;
use crate::ui::{
    dialog::{Kept, message, show, titled},
    key,
    text::{failed, t},
};

pub(super) struct Unavailable {
    in_game: Entity<InGame>,
    dialog: Option<DialogHandle>,
}

impl Unavailable {
    pub fn new(in_game: Entity<InGame>) -> Self {
        Self { in_game, dialog: None }
    }

    pub fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dialog.is_open(cx) {
            self.dialog = show(titled(key::OVERLAY_UNAVAILABLE, None, cx.entity(), cx), window, cx);
        }
    }

    fn hide(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }
}

impl Render for Unavailable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = [
            button("overlay-off", t(cx, key::OVERLAY_UNAVAILABLE_OFF), Variant::Outline, Role::Neutral, Size::Md, cx).on_press(
                cx.listener(|view, _, window, cx| {
                    view.in_game.update(cx, |in_game, cx| in_game.turn_off(cx));
                    view.hide(window, cx);
                }),
            ),
            button("overlay-unavailable-ok", t(cx, key::OVERLAY_UNAVAILABLE_OK), Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press(cx.listener(|view, _, window, cx| view.hide(window, cx))),
        ];
        let body = match self.in_game.read(cx).dll().read(cx).failure() {
            Some(failure) => failed(cx, key::OVERLAY_DLL_FAILED, failure),
            None => t(cx, key::OVERLAY_UNAVAILABLE_BODY),
        };
        message(body, buttons, cx)
    }
}
