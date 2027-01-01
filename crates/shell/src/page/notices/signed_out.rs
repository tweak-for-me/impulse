//! The sign-in: a source with a form takes the login and password here, for another it says why there is no session
//! (its app is not installed, not signed in, or not reachable). It opens as asked; by itself only over a game a
//! launcher handed over, which waits for it.

use std::sync::Arc;

use client::Registry;
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::*,
    px,
};
use i18n::Arg;
use model::{FailureKind, Form};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, Press, Size, Variant, button, callout, dialog, text, text_field},
};

use super::SetupNotice;
use crate::{
    account::Account,
    agreements::account_sources,
    ui::{
        assets::Icon,
        dialog::{Kept, card, link, message, show},
        input::input,
        key,
        text::{self as words, failed, t, tf},
    },
};

const FORM_WIDTH: f32 = 400.;

pub struct SignedOut {
    account: Entity<Account>,
    setup_notice: Entity<SetupNotice>,
    registry: Arc<Registry>,
    /// It opens by itself for a session lost, until the user closes it.
    opens: bool,
    /// Asked for (`open`): up over the notices before it, until it closes.
    called: bool,
    dialog: Option<DialogHandle>,
    // The source's form, read as the notice opens.
    form: Option<Form>,
    login: Entity<InputState>,
    password: Entity<InputState>,
    // The user tried in this notice: a failure is the answer, not the reason it opened.
    asked: bool,
    _inputs: [Subscription; 4],
}

impl SignedOut {
    pub fn new(
        account: Entity<Account>,
        setup_notice: Entity<SetupNotice>,
        registry: Arc<Registry>,
        opens: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&account, window, |view, _, window, cx| view.sync(window, cx)).detach();
        // The components notice comes first: this one shows when it is gone.
        cx.observe_in(&setup_notice, window, |view, _, window, cx| view.sync(window, cx)).detach();
        let (login, login_label) = input(key::SIGNED_OUT_LOGIN, window, cx);
        let (password, password_label) = input(key::SIGNED_OUT_PASSWORD, window, cx);
        password.update(cx, |state, cx| state.set_masked(true, window, cx));
        let typed = |state: &Entity<InputState>, cx: &mut Context<Self>| {
            cx.subscribe_in(state, window, |view, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => view.submit(window, cx),
                _ => {}
            })
        };
        let inputs = [typed(&login, cx), typed(&password, cx), login_label, password_label];
        let mut notice = Self {
            account,
            setup_notice,
            registry,
            opens,
            called: false,
            dialog: None,
            form: None,
            login,
            password,
            asked: false,
            _inputs: inputs,
        };
        notice.sync(window, cx);
        notice
    }

    pub fn is_open(&self, cx: &App) -> bool {
        let account = self.account.read(cx);
        account.signed_out() && (self.called || (self.opens && account.lost() && !self.setup_notice.read(cx).ahead(cx)))
    }

    /// Something at or before this notice is up: the notices after it wait.
    pub fn ahead(&self, cx: &App) -> bool {
        self.setup_notice.read(cx).ahead(cx) || self.is_open(cx)
    }

    /// A sign-in is under way: the notice may yet come.
    pub fn pending(&self, cx: &App) -> bool {
        self.opens && self.account.read(cx).trying()
    }

    /// Up while signed out.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        (self.asked, self.called) = (false, true);
        self.sync(window, cx);
    }

    /// The dialog is up while the notice is due.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (self.is_open(cx), self.dialog.is_open(cx)) {
            (true, false) => {
                self.form = self.registry.form();
                let (view, closed) = (cx.entity(), cx.weak_entity());
                let notice = dialog(self.heading(cx).0, move |handle, _, cx| {
                    let (title, width) = view.read(cx).heading(cx);
                    card(title, Some(handle), view.clone(), cx).when_some(width, |card, width| card.w(px(width)))
                })
                .ignore_scrim()
                .on_close(move |window, cx| {
                    _ = closed.update(cx, |view, cx| view.closed(window, cx));
                });
                self.dialog = show(notice, window, cx);
            }
            (false, true) => self.close(window, cx),
            _ => {}
        }
        cx.notify();
    }

    fn closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Still due: the user closed it, and an attempt of theirs ends with it; else it went as its cause did. The notice
        // waiting behind hears both.
        if self.is_open(cx) {
            self.opens = false;
            self.account.update(cx, |account, cx| account.cancel(cx));
        }
        self.called = false;
        self.password.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.set_masked(true, window, cx);
        });
        cx.notify();
    }

    fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        self.asked = true;
        self.account.update(cx, |account, cx| account.reload(cx));
    }

    fn adopt(&mut self, cx: &mut Context<Self>) {
        self.asked = true;
        self.account.update(cx, |account, cx| account.adopt(cx));
    }

    fn filled(&self, cx: &App) -> bool {
        !self.login.read(cx).value().trim().is_empty() && !self.password.read(cx).value().is_empty()
    }

    fn submit(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if !self.filled(cx) || self.account.read(cx).trying() {
            return;
        }
        let login = self.login.read(cx).value().trim().to_owned();
        let password = self.password.read(cx).value().to_string();
        self.asked = true;
        self.account.update(cx, |account, cx| account.log_in(login, password, cx));
    }

    /// The attempt under way, the confirmation it waits for, or why the last one failed.
    fn status(&self, form: bool, no_browser: bool, cx: &App) -> Option<Div> {
        let tk = tokens(cx);
        let account = self.account.read(cx);
        let (line, color) = match (account.trying(), account.failure()) {
            (true, _) if account.confirming() => (t(cx, key::SIGNED_OUT_CONFIRM), tk.color.warning.ink),
            (true, _) => (t(cx, key::SIGNED_OUT_TRYING), tk.color.text_3),
            (false, Some(_)) if no_browser => return None,
            // Before an attempt the form itself says what to do.
            (false, Some(failure)) if form && !self.asked && failure.kind == FailureKind::SignedOut => return None,
            (false, Some(failure)) => (failed(cx, key::SIGNED_OUT_WHY, failure), tk.color.warning.ink),
            (false, None) => return None,
        };
        Some(text(Text::Body, line, cx).text_color(color))
    }

    fn form_body(&self, form: &Form, names: &str, trying: bool, status: Option<Div>, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let sign_in = button("signed-out-sign-in", t(cx, key::SIGNED_OUT_SIGN_IN), Variant::Solid, Role::Accent, Size::Lg, cx)
            .w_full()
            .on_press_unless(trying || !self.filled(cx), cx.listener(|view, _, window, cx| view.submit(window, cx)));
        // Any other time the app's session was tried before the form came up.
        let adopt = (form.app && self.account.read(cx).is_out()).then(|| {
            let label = tf(cx, key::SIGNED_OUT_ADOPT, &[("sources", Arg::Str(names))]);
            button("signed-out-adopt", label, Variant::Outline, Role::Neutral, Size::Lg, cx)
                .w_full()
                .on_press_unless(trying, cx.listener(|view, _, _, cx| view.adopt(cx)))
        });
        let sign_up = h_flex()
            .justify_center()
            .gap(tk.u(1.5))
            .child(text(Text::Body, t(cx, key::SIGNED_OUT_NO_ACCOUNT), cx).text_color(tk.color.text_3))
            .child(link("signed-out-sign-up", t(cx, key::SIGNED_OUT_SIGN_UP), Role::Accent, &form.sign_up, cx));
        let notes = form.notes.iter().map(|note| text(Text::Body, words::text(cx, note), cx).text_color(tk.color.text_3));
        // Not the source's own app asks for its password: said before anything is typed.
        let unofficial = callout(Role::Warning, t(cx, key::SIGNED_OUT_UNOFFICIAL))
            .description(tf(cx, key::SIGNED_OUT_FORM_BODY, &[("sources", Arg::Str(names))]))
            .glyph(Icon::Warn.path());
        v_flex()
            .gap(tk.u(3.))
            .child(unofficial)
            .child(text_field(&self.login, "signed-out-login").disabled(trying))
            .child(text_field(&self.password, "signed-out-password").disabled(trying).reveal())
            .child(h_flex().justify_end().child(link("signed-out-reset", t(cx, key::SIGNED_OUT_RESET), Role::Neutral, &form.reset, cx)))
            .children(status)
            .child(sign_in)
            .children(adopt)
            .child(sign_up)
            .children(notes)
    }

    fn presentation(&self, cx: &App) -> (Option<&Form>, bool) {
        let no_browser = self.account.read(cx).failure().is_some_and(|failure| failure.kind == FailureKind::NoBrowser);
        (self.form.as_ref().filter(|_| !no_browser), no_browser)
    }

    fn heading(&self, cx: &App) -> (SharedString, Option<f32>) {
        match self.presentation(cx) {
            (Some(_), _) => (t(cx, key::SIGNED_OUT_FORM_TITLE), Some(FORM_WIDTH)),
            _ => (t(cx, key::SIGNED_OUT_TITLE), None),
        }
    }

    fn notice_body(&self, names: &str, no_browser: bool, trying: bool, status: Option<Div>, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let close = button("signed-out-close", t(cx, key::SIGNED_OUT_CLOSE), Variant::Outline, Role::Neutral, Size::Md, cx)
            .on_press(cx.listener(|view, _, window, cx| view.close(window, cx)));
        let mut buttons = vec![close];
        // The missing runtime is a cause of its own: the body says so and the components dialog is one press away.
        if no_browser {
            buttons.push(
                button("signed-out-get-browser", t(cx, key::SIGNED_OUT_GET_BROWSER), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(cx.listener(|view, _, window, cx| {
                        view.setup_notice.update(cx, |notice, cx| notice.open(window, cx));
                    })),
            );
        }
        buttons.push(
            button("signed-out-retry", t(cx, key::SIGNED_OUT_RETRY), Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press_unless(trying, cx.listener(|view, _, _, cx| view.retry(cx))),
        );
        let about = if no_browser { key::SIGNED_OUT_NO_BROWSER } else { key::SIGNED_OUT_BODY };
        let body = v_flex().gap(tk.u(3.)).child(tf(cx, about, &[("sources", Arg::Str(names))])).children(status);
        message(body, buttons, cx)
    }
}

impl Render for SignedOut {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = account_sources(&self.registry, cx);
        let trying = self.account.read(cx).trying();
        let (form, no_browser) = self.presentation(cx);
        let status = self.status(form.is_some(), no_browser, cx);
        match form {
            Some(form) => self.form_body(form, &names, trying, status, cx),
            None => self.notice_body(&names, no_browser, trying, status, cx),
        }
    }
}
