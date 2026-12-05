//! The components dialog: what the sources need on this PC (`Setup`'s parts), each with its download or update. It
//! opens unasked once a part is found missing, behind the disclaimer; the user's close keeps it shut until `open`.

use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{Part, Ref};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, Press, Size, Variant, button, dialog, progress, text},
};

use super::disclaimer::Disclaimer;
use crate::{
    setup::{Check, Getting, Setup},
    ui::{
        dialog::{Kept, card, link, show},
        key,
        text::{self as words, failed, t, tf},
    },
};

const WIDTH: f32 = 520.;

pub struct SetupNotice {
    setup: Entity<Setup>,
    disclaimer: Entity<Disclaimer>,
    /// The notice is due: its dialog is up, or is about to be.
    shown: bool,
    /// The user closed it: it stays closed until `open`.
    dismissed: bool,
    /// How many dialogs were opened: a close tells which one it ends.
    opened: u32,
    dialog: Option<DialogHandle>,
}

impl SetupNotice {
    pub fn new(setup: Entity<Setup>, disclaimer: Entity<Disclaimer>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_in(&setup, window, |notice, _, window, cx| notice.sync(window, cx)).detach();
        // The disclaimer comes first: this one shows when it is accepted.
        cx.observe_in(&disclaimer, window, |notice, _, window, cx| notice.sync(window, cx)).detach();
        // Back from installing a part by hand: it shows found without a restart.
        cx.observe_window_activation(window, |notice, window, cx| {
            if notice.shown && window.is_window_active() {
                notice.setup.update(cx, |setup, cx| setup.read(cx));
            }
        })
        .detach();
        let mut notice = Self { setup, disclaimer, shown: false, dismissed: false, opened: 0, dialog: None };
        notice.sync(window, cx);
        notice
    }

    /// Something at or before this notice is up, or may yet come: the notices after it wait.
    pub fn ahead(&self, cx: &App) -> bool {
        self.shown || self.disclaimer.read(cx).is_open(cx) || self.setup.read(cx).probing()
    }

    /// Up again after the user closed it.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        (self.shown, self.dismissed) = (true, false);
        // A folder the user picked since may have brought a part.
        self.setup.update(cx, |setup, cx| setup.read(cx));
        self.sync(window, cx);
    }

    /// Opens unasked once the parts are read and one is missing; the dialog follows `shown`.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.shown && !self.dismissed && !self.disclaimer.read(cx).is_open(cx) {
            let setup = self.setup.read(cx);
            self.shown = !setup.probing() && setup.missing();
        }
        let has = self.dialog.is_open(cx);
        match (self.shown, has) {
            (true, false) => {
                self.opened += 1;
                let (view, closed, number) = (cx.entity(), cx.weak_entity(), self.opened);
                let notice = dialog(self.title(cx), move |handle, _, cx| {
                    let title = view.read(cx).title(cx);
                    card(title, WIDTH, Some(handle), view.clone(), cx)
                })
                .ignore_scrim()
                .on_close(move |window, cx| {
                    closed.update(cx, |view, cx| view.ended(number, window, cx)).ok();
                });
                self.dialog = show(notice, window, cx);
            }
            (false, true) => self.shut(window, cx),
            _ => {}
        }
        cx.notify();
    }

    fn shut(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    /// Dialog `number` closed. By Escape or the ×, while it was due, that is the user's close.
    fn ended(&mut self, number: u32, window: &mut Window, cx: &mut Context<Self>) {
        if number == self.opened && self.shown {
            (self.shown, self.dismissed) = (false, true);
            self.sync(window, cx);
        }
    }

    fn title(&self, cx: &App) -> SharedString {
        t(cx, if self.setup.read(cx).missing() { key::SETUP_TITLE_MISSING } else { key::SETUP_TITLE })
    }

    /// A button that runs `run` on `part`.
    fn act(
        &self,
        id: (&'static str, usize),
        label: SharedString,
        solid: bool,
        part: &Ref,
        run: fn(&mut Setup, &Ref, &mut Context<Setup>),
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let part = part.clone();
        let (variant, role) = if solid { (Variant::Solid, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
        button(id, label, variant, role, Size::Sm, cx)
            .on_press(cx.listener(move |view, _, _, cx| view.setup.update(cx, |setup, cx| run(setup, &part, cx))))
    }

    fn row(&self, at: usize, part: &Part, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let setup = self.setup.read(cx);
        let (getting, failure) = (setup.getting(&part.id), setup.failure(&part.id));
        let state = match &part.found {
            Some(found) => text(Text::Meta, words::text(cx, found), cx).text_color(tk.color.text_3),
            None => text(Text::Meta, t(cx, key::SETUP_MISSING), cx).text_color(tk.color.warning.ink),
        };
        let label = match (&part.found, &part.newer) {
            (None, _) if part.get => Some(t(cx, key::SETUP_DOWNLOAD)),
            (Some(_), Some(newer)) if part.get => {
                let version = words::text(cx, newer);
                Some(tf(cx, key::SETUP_UPDATE, &[("version", Arg::Str(&version))]))
            }
            _ => None,
        };
        let action = label
            .filter(|_| getting.is_none() && failure.is_none())
            .map(|label| self.act(("setup-get", at), label, true, &part.id, Setup::get, cx));
        let names = v_flex()
            .flex_1()
            .min_w_0()
            .child(text(Text::Name, words::text(cx, &part.name), cx).text_color(tk.color.text_1))
            .child(text(Text::Hint, words::text(cx, &part.about), cx).text_color(tk.color.text_3));
        let head = h_flex().items_center().gap(tk.u(3.)).child(names).child(state).children(action);
        let under = match (getting, failure) {
            (Some(getting), _) => Some(self.progress_line(at, part, getting, cx)),
            (None, Some(failure)) => Some(
                h_flex()
                    .items_center()
                    .gap(tk.u(3.))
                    .child(text(Text::Meta, failed(cx, key::SETUP_WHY, failure), cx).text_color(tk.color.warning.ink).flex_1().min_w_0())
                    .child(self.act(("setup-retry", at), t(cx, key::SETUP_RETRY), false, &part.id, Setup::get, cx)),
            ),
            (None, None) => None,
        };
        // On a line of its own: a long text would not fit beside the button.
        let elsewhere = part
            .elsewhere
            .as_ref()
            .filter(|_| part.found.is_none() && getting.is_none())
            .map(|page| h_flex().child(link(("setup-elsewhere", at), words::text(cx, &page.text), Role::Accent, &page.url, cx)));
        v_flex().gap(tk.u(2.)).py(tk.u(2.5)).child(head).children(elsewhere).children(under)
    }

    /// The bar waits while the size is unknown and while installing; only a download not yet installing can be cancelled.
    fn progress_line(&self, at: usize, part: &Part, getting: Getting, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let done = Arg::Num(getting.done_mb() as f64);
        let caption = match (getting.installing, getting.total_mb()) {
            (true, _) => t(cx, key::SETUP_INSTALLING),
            (false, Some(total)) => tf(cx, key::SETUP_PROGRESS, &[("done", done), ("total", Arg::Num(total as f64))]),
            (false, None) => tf(cx, key::SETUP_PROGRESS_OPEN, &[("done", done)]),
        };
        let bar = progress(("setup-progress", at), words::text(cx, &part.name), getting.fraction().unwrap_or_default());
        let bar = if getting.installing || getting.fraction().is_none() { bar.indeterminate() } else { bar };
        let cancel =
            (!getting.installing).then(|| self.act(("setup-cancel", at), t(cx, key::SETUP_CANCEL), false, &part.id, Setup::cancel, cx));
        h_flex()
            .items_center()
            .gap(tk.u(3.))
            .child(bar.flex_1().min_w_0())
            .child(text(Text::Meta, caption, cx).text_color(tk.color.text_3))
            .children(cancel)
    }

    /// CHECK FOR UPDATES and its answer, none while a part is missing: only what is there updates. The × closes.
    fn footer(&self, cx: &Context<Self>) -> Option<Div> {
        let tk = tokens(cx);
        let setup = self.setup.read(cx);
        if setup.missing() {
            return None;
        }
        let check = setup.checked();
        let running = matches!(check, Check::Running);
        let note = match check {
            Check::Failed(failure) => Some((failed(cx, key::SETUP_WHY, failure), tk.color.warning.ink)),
            Check::Done if !setup.newer() => Some((t(cx, key::SETUP_CURRENT), tk.color.text_3)),
            _ => None,
        };
        let label = if running { key::SETUP_CHECKING } else { key::SETUP_CHECK };
        let check = button("setup-check", t(cx, label), Variant::Outline, Role::Neutral, Size::Md, cx)
            .on_press_unless(running, cx.listener(|view, _, _, cx| view.setup.update(cx, |setup, cx| setup.check(cx))));
        let note = note.map(|(line, color)| text(Text::Meta, line, cx).text_color(color).flex_1().min_w_0());
        Some(h_flex().items_center().gap(tk.u(3.)).pt(tk.u(2.)).child(check).children(note))
    }
}

impl Render for SetupNotice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let setup = self.setup.read(cx);
        let rows: Vec<Div> = setup.parts().iter().enumerate().map(|(at, part)| self.row(at, part, cx)).collect();
        v_flex()
            .gap(tk.u(2.))
            .p(tk.u(5.))
            .child(text(Text::Body, t(cx, key::SETUP_BODY), cx).text_color(tk.color.text_3))
            .children(rows)
            .children(self.footer(cx))
    }
}
