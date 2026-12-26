//! The update dialog: the notes of an offer, of the build just installed, or the whole changelog. Like the
//! sign-in notice it waits for the notices that come first (`SignedOut::ahead` holds those before it) and opens as
//! they are gone.

use gpui_kit::{
    App, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, Press, Size, Variant, button, dialog, markdown, scroll_area, text},
};

use super::SignedOut;
use crate::{
    ui::{
        dialog::{Kept, headed, show},
        key, open_web,
        text::{t, tf},
    },
    update::{Mode, Present, Status, Updates},
};

/// The dialog came up, asked or not: whatever it would cover steps aside.
pub struct Opened;

/// No startup notice is up or waiting: the disclaimer, the components', the sign-in's and the update's are gone.
pub struct Settled;

pub struct UpdateNotice {
    updates: Entity<Updates>,
    signed_out: Entity<SignedOut>,
    /// What shows, or waits behind a notice that comes first.
    mode: Option<Mode>,
    /// What the card draws: it keeps its mode through its exit, when `mode` has moved on.
    drawn: Mode,
    /// How many dialogs were opened: a close tells which one it ends.
    opened: u32,
    dialog: Option<DialogHandle>,
}

impl EventEmitter<Opened> for UpdateNotice {}
impl EventEmitter<Settled> for UpdateNotice {}

impl UpdateNotice {
    pub fn new(updates: Entity<Updates>, signed_out: Entity<SignedOut>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.subscribe_in(&updates, window, |notice, _, Present(mode), window, cx| notice.offer(*mode, window, cx)).detach();
        cx.observe_in(&updates, window, |notice, _, window, cx| notice.sync(window, cx)).detach();
        // The notices before it: this one shows when they are gone.
        cx.observe_in(&signed_out, window, |notice, _, window, cx| notice.sync(window, cx)).detach();
        let mut notice = Self { updates, signed_out, mode: None, drawn: Mode::Changelog, opened: 0, dialog: None };
        notice.sync(window, cx);
        notice
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.mode.is_some() && !self.blocked(cx)
    }

    fn blocked(&self, cx: &App) -> bool {
        self.signed_out.read(cx).ahead(cx)
    }

    /// Opens what is due unasked, once nothing comes before it.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mode.is_none() && !self.blocked(cx) {
            if self.updates.read(cx).is_news() {
                return self.offer(Mode::New, window, cx);
            }
            // The sign-in's notice may yet come.
            if !self.signed_out.read(cx).pending(cx) {
                cx.emit(Settled);
            }
        }
        self.follow(window, cx);
    }

    fn offer(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        (self.mode, self.drawn) = (Some(mode), mode);
        if mode == Mode::New {
            self.updates.update(cx, |updates, _| updates.seen());
        }
        self.follow(window, cx);
    }

    /// The dialog is up while the notice is open.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has = self.dialog.is_open(cx);
        match (self.is_open(cx), has) {
            (true, false) => {
                self.opened += 1;
                let (view, closed, number) = (cx.entity(), cx.weak_entity(), self.opened);
                let notes = dialog(self.title(cx), move |handle, _, cx| {
                    let title = view.read(cx).title(cx);
                    headed(title, 640., Some(handle), view.clone(), cx)
                })
                .on_close(move |window, cx| {
                    closed.update(cx, |view, cx| view.ended(number, window, cx)).ok();
                });
                self.dialog = show(notes, window, cx);
                cx.emit(Opened);
            }
            (false, true) => {
                self.dialog.close(window, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    /// A close from a button: what was due behind it comes next.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = None;
        self.dialog.close(window, cx);
        self.sync(window, cx);
    }

    /// Dialog `number` closed. By Escape or the ×, while it was due, that is a close as a button's.
    fn ended(&mut self, number: u32, window: &mut Window, cx: &mut Context<Self>) {
        if number == self.opened && self.is_open(cx) {
            self.mode = None;
            self.sync(window, cx);
        }
    }

    fn title(&self, cx: &App) -> SharedString {
        match self.drawn {
            Mode::Available => t(cx, key::UPDATE_TITLE_AVAILABLE),
            Mode::New => tf(cx, key::UPDATE_TITLE_NEW, &[("version", Arg::Str(&self.updates.read(cx).version().to_string()))]),
            Mode::Changelog => t(cx, key::UPDATE_CHANGELOG),
        }
    }
}

impl Render for UpdateNotice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let mode = self.drawn;
        let updates = self.updates.read(cx);
        let (status, notes, current) = (updates.status(), updates.notes(mode), updates.version().to_string());
        let route = updates.latest().filter(|_| mode == Mode::Available).map(|latest| {
            tf(cx, key::UPDATE_FROM_TO, &[("current", Arg::Str(&current)), ("latest", Arg::Str(&latest.version.to_string()))])
        });
        let notes = match notes.is_empty() {
            true => text(Text::Meta, t(cx, key::UPDATE_NO_NOTES), cx).text_color(tk.color.text_4).into_any_element(),
            false => {
                markdown(("update-notes", mode as usize), notes, cx).on_link_click(|url, _, _, cx| open_web(url, cx)).into_any_element()
            }
        };
        let trouble = match status {
            Status::Ready(_) => updates.held(cx),
            Status::InstallFailed(_) => Some(key::UPDATE_INSTALL_FAILED),
            _ => None,
        }
        .filter(|_| mode == Mode::Available);
        v_flex()
            .flex_1()
            .min_h_0()
            .when_some(route, |body, route| {
                body.child(text(Text::Meta, route, cx).text_color(tk.color.accent.ink).px(tk.u(5.)).pt(tk.u(3.5)))
            })
            .child(scroll_area("update-notes").flex_1().max_h(px(420.)).child(div().px(tk.u(5.)).py(tk.u(3.5)).child(notes)))
            .when_some(trouble, |body, trouble| {
                body.child(text(Text::Meta, t(cx, trouble), cx).text_color(tk.color.warning.ink).px(tk.u(5.)).pb(tk.u(2.5)))
            })
            .child(h_flex().justify_end().gap(tk.u(2.5)).p(tk.u(5.)).pt(tk.u(1.5)).children(self.buttons(mode, &status, cx)))
    }
}

impl UpdateNotice {
    /// The later or close button, and while an offer is on the way or fetched, its progress or the restart.
    fn buttons(&self, mode: Mode, status: &Status, cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        let close = |label| {
            button("update-close", t(cx, label), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(cx.listener(|notice, _, window, cx| notice.close(window, cx)))
        };
        if mode != Mode::Available {
            return vec![close(key::UPDATE_CLOSE)];
        }
        let mut buttons = vec![close(key::UPDATE_LATER)];
        match status {
            Status::Downloading(_) => buttons.push(
                button("update-wait", t(cx, key::UPDATE_CHIP_DOWNLOADING), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press_unless(true, |_, _, _| {}),
            ),
            Status::Ready(_) if self.updates.read(cx).can_restart(cx) => buttons.push(
                button("update-restart", t(cx, key::UPDATE_RESTART), Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press(cx.listener(|notice, _, _, cx| notice.updates.update(cx, |updates, cx| updates.restart(cx)))),
            ),
            Status::InstallFailed(_) => buttons.push(
                button("update-again", t(cx, key::UPDATE_CHECK), Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press(cx.listener(|notice, _, _, cx| notice.updates.update(cx, |updates, cx| updates.check(cx)))),
            ),
            _ => {}
        }
        buttons
    }
}
