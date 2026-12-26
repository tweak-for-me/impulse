//! A toast that stays: the in-game overlay was downloaded or updated by itself. An antivirus may ask about its DLL.

use gpui_kit::{Context, Entity, Window};
use tweak_ui::{Role, widgets::toast};

use super::SignedOut;
use crate::{
    overlay::{Dll, DllEvent},
    ui::{key, say, text::t},
};

pub struct OverlayToast {
    signed_out: Entity<SignedOut>,
    /// To be told once the notices before it are gone; `first`: downloaded, not updated.
    due: Option<bool>,
}

impl OverlayToast {
    pub fn new(dll: &Entity<Dll>, signed_out: Entity<SignedOut>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.subscribe_in(dll, window, |view, _, event: &DllEvent, window, cx| {
            if let DllEvent::Came { first } = event {
                view.due = Some(*first);
                view.sync(window, cx);
            }
        })
        .detach();
        cx.observe_in(&signed_out, window, |view, _, window, cx| view.sync(window, cx)).detach();
        Self { signed_out, due: None }
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.signed_out.read(cx).ahead(cx) {
            return;
        }
        let Some(first) = self.due.take() else { return };
        let title = if first { key::OVERLAY_DLL_DOWNLOADED } else { key::OVERLAY_DLL_UPDATED };
        say(toast(t(cx, title)).description(t(cx, key::OVERLAY_DLL_NOTE)).role(Role::Info).sticky(), window, cx);
    }
}
