//! Missing components after the agreements, or on request from sign-in and import.

use gpui_kit::{App, Context, Entity, IntoElement, Render, SharedString, Window, component::v_flex, prelude::*};
use tweak_ui::{
    Text, tokens,
    widgets::{DialogHandle, dialog, text},
};

use crate::{
    agreements::Agreements,
    setup::{Setup, rows},
    ui::{
        dialog::{Kept, headed, show},
        key,
        text::t,
    },
};

const WIDTH: f32 = 520.;

pub struct SetupNotice {
    setup: Entity<Setup>,
    agreements: Entity<Agreements>,
    /// The first run, Sources or the dialog already showed the missing parts.
    quiet: bool,
    inline: bool,
    dialog: Option<DialogHandle>,
}

impl SetupNotice {
    pub fn new(setup: Entity<Setup>, agreements: Entity<Agreements>, quiet: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_in(&setup, window, |notice, _, window, cx| notice.sync(window, cx)).detach();
        cx.observe_in(&agreements, window, |notice, _, window, cx| notice.sync(window, cx)).detach();
        cx.observe_window_activation(window, |notice, window, cx| {
            if window.is_window_active() && notice.dialog.is_open(cx) {
                notice.setup.update(cx, |setup, cx| setup.refresh(cx));
            }
        })
        .detach();
        let mut notice = Self { setup, agreements, quiet, inline: false, dialog: None };
        notice.sync(window, cx);
        notice
    }

    /// Something at or before this notice is up, or may yet come: the notices after it wait.
    pub fn ahead(&self, cx: &App) -> bool {
        self.dialog.is_open(cx) || self.agreements.read(cx).ahead(cx) || self.setup.read(cx).probing()
    }

    pub fn inline(&mut self, visible: bool) {
        self.inline = visible;
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let setup = self.setup.read(cx);
        if !self.quiet && !self.agreements.read(cx).ahead(cx) && !setup.probing() && setup.missing() {
            self.quiet = true;
            if !self.inline {
                self.present(window, cx);
            }
        }
        cx.notify();
    }

    /// Sign-in and import can still ask for a missing component explicitly.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quiet = true;
        self.setup.update(cx, |setup, cx| setup.refresh(cx));
        if !self.dialog.is_open(cx) {
            self.present(window, cx);
        }
        cx.notify();
    }

    fn present(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (view, closed) = (cx.entity(), cx.weak_entity());
        let notice = dialog(self.title(cx), move |handle, _, cx| headed(view.read(cx).title(cx), WIDTH, Some(handle), view.clone(), cx))
            .ignore_scrim()
            .on_close(move |_, cx| {
                closed.update(cx, |_, cx| cx.notify()).ok();
            });
        self.dialog = show(notice, window, cx);
    }

    fn title(&self, cx: &App) -> SharedString {
        t(cx, if self.setup.read(cx).missing() { key::SETUP_TITLE_MISSING } else { key::SETUP_TITLE })
    }
}

impl Render for SetupNotice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        v_flex().gap(tk.u(2.)).p(tk.u(5.)).child(text(Text::Body, t(cx, key::SETUP_BODY), cx).text_color(tk.color.text_3)).children(rows(
            &self.setup,
            |_| true,
            cx,
        ))
    }
}
