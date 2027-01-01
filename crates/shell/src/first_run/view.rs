//! The first run's frame: the steps, the step's title and body, Back or Exit and the next step's button.

use std::sync::Arc;

use client::{Registry, profile::OverlayMode};
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{CheckTile, Press, Size, Variant, button, check_tile, scroll_area, steps, text},
};

use super::{FirstRun, Step, agree::Shown};
use crate::{
    account::Account,
    engines::Engines,
    settings::{Folders, Settings},
    setup::Setup,
    ui::{
        Run, key, redraw_on,
        text::{self as words, t},
    },
};

/// The column the steps keep to, as wide as the mock's.
const WIDTH: f32 = 820.;

pub struct FirstRunView {
    pub(super) first_run: Entity<FirstRun>,
    pub(super) settings: Entity<Settings>,
    pub(super) registry: Arc<Registry>,
    pub(super) engines: Entity<Engines>,
    pub(super) setup: Entity<Setup>,
    pub(super) folders: Entity<Folders>,
    pub(super) account: Entity<Account>,
    pub(super) sign_in: Run,
    /// The Agree step as it was entered.
    pub(super) shown: Option<Shown>,
}

pub struct Parts {
    pub settings: Entity<Settings>,
    pub registry: Arc<Registry>,
    pub engines: Entity<Engines>,
    pub setup: Entity<Setup>,
    pub folders: Entity<Folders>,
    pub account: Entity<Account>,
    pub sign_in: Run,
}

impl FirstRunView {
    pub fn new(first_run: Entity<FirstRun>, parts: Parts, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Parts { settings, registry, engines, setup, folders, account, sign_in } = parts;
        cx.observe(&first_run, |view, _, cx| view.stepped(cx)).detach();
        redraw_on(&[&engines, &setup, &folders, &account, &settings], cx);
        // Back from installing a part by hand: Set up shows it found.
        cx.observe_window_activation(window, |view, window, cx| {
            let first_run = view.first_run.read(cx);
            if first_run.is_up() && first_run.step() == Step::SetUp && window.is_window_active() {
                view.setup.update(cx, |setup, cx| setup.read(cx));
            }
        })
        .detach();
        let mut view = Self { first_run, settings, registry, engines, setup, folders, account, sign_in, shown: None };
        view.stepped(cx);
        view
    }

    /// Agree is taken as it is entered, and dropped as it is left: back on it, it is taken again.
    fn stepped(&mut self, cx: &mut Context<Self>) {
        match self.first_run.read(cx).step() {
            Step::Agree if self.shown.is_none() => self.shown = Some(Shown::take(self.settings.read(cx), &self.registry)),
            Step::Agree => {}
            _ => self.shown = None,
        }
        cx.notify();
    }

    fn engines_step(&self, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let picked = self.first_run.read(cx).picked().clone();
        let tiles = self.engines.read(cx).list().iter().enumerate().map(|(at, (engine, _))| {
            let id = engine.id.clone();
            let texts = engine.needs.iter().map(|need| words::text(cx, need)).collect();
            check_tile(("engine", at), words::text(cx, &engine.name), picked.contains(&engine.id), cx)
                .min_w_0()
                .on_press(cx.listener(move |view, _, _, cx| view.first_run.update(cx, |first_run, cx| first_run.toggle(&id, cx))))
                .child(text(Text::Body, words::text(cx, &engine.about), cx).text_color(tk.color.text_2))
                .child(needs(texts, cx))
        });
        let engines = h_flex().gap(tk.u(4.)).items_stretch().children(tiles);
        v_flex().gap(tk.u(4.)).child(engines).child(self.overlay_tile(cx))
    }

    fn overlay_tile(&self, cx: &mut Context<Self>) -> CheckTile {
        let on = self.settings.read(cx).prefs().overlay() == OverlayMode::InGame;
        let turned = if on { OverlayMode::Off } else { OverlayMode::InGame };
        check_tile("first-overlay", t(cx, key::SETTINGS_OVERLAY), on, cx)
            .on_press(cx.listener(move |view, _, _, cx| {
                view.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.set_overlay(turned), cx));
            }))
            .child(text(Text::Body, t(cx, key::FIRST_OVERLAY), cx).text_color(tokens(cx).color.text_2))
            .child(needs(vec![t(cx, key::FIRST_OVERLAY_NEEDS)], cx))
    }

    fn next(&self, cx: &App) -> (SharedString, bool) {
        let first_run = self.first_run.read(cx);
        match first_run.step() {
            Step::Engines => (t(cx, key::FIRST_CONTINUE), first_run.can_choose()),
            Step::Agree => (t(cx, key::FIRST_CONTINUE), self.shown.as_ref().is_some_and(Shown::ready)),
            Step::SetUp if self.missing(cx) => (t(cx, key::FIRST_FINISH_WITHOUT), true),
            Step::SetUp => (t(cx, key::FIRST_FINISH), true),
        }
    }

    fn advance(&mut self, cx: &mut Context<Self>) {
        // Agreed to exactly what the step showed, every box ticked, before it moves on.
        if let Some(shown) = &self.shown {
            if !shown.ready() {
                return;
            }
            if let Some(owed) = shown.owed() {
                self.settings.update(cx, |settings, cx| settings.agree(owed, cx));
            }
        }
        self.first_run.update(cx, |first_run, cx| first_run.next(cx));
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let first_run = self.first_run.read(cx);
        // The first step shown leads out of the app: nothing runs before the agreements.
        let back = match first_run.at(cx) == 0 {
            true => button("first-exit", t(cx, key::DISCLAIMER_EXIT), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(|_, _, _, cx| cx.quit())),
            false => button("first-back", t(cx, key::FIRST_BACK), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(|view, _, _, cx| view.first_run.update(cx, |first_run, cx| first_run.back(cx)))),
        };
        let both = first_run.step() == Step::Engines && first_run.picked().len() > 1;
        let hint = both.then(|| text(Text::Hint, t(cx, key::ENGINES_BOTH), cx).text_color(tk.color.text_3));
        let (label, ready) = self.next(cx);
        let next = button("first-next", label, Variant::Solid, Role::Accent, Size::Md, cx)
            .on_press_unless(!ready, cx.listener(|view, _, _, cx| view.advance(cx)));
        h_flex()
            .items_center()
            .gap(tk.u(2.))
            .pt(tk.u(4.))
            .border_t_1()
            .border_color(tk.color.stroke_1)
            .child(back)
            .child(div().flex_1())
            .children(hint)
            .child(next)
    }
}

/// What a tile's choice asks for, one line each.
fn needs(texts: Vec<SharedString>, cx: &App) -> Div {
    let tk = tokens(cx);
    let lines = texts.into_iter().map(|need| text(Text::Hint, format!("· {need}"), cx).text_color(tk.color.text_2));
    v_flex()
        .gap(tk.u(1.))
        .pt(tk.u(1.))
        .border_t_1()
        .border_color(tk.color.stroke_1)
        .child(text(Text::Eyebrow, t(cx, key::ENGINES_NEEDS), cx).text_color(tk.color.text_3).pt(tk.u(2.)))
        .children(lines)
}

impl Render for FirstRunView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let first_run = self.first_run.read(cx);
        if !first_run.is_up() {
            return div();
        }
        let (step, at) = (first_run.step(), first_run.at(cx));
        let labels: Vec<_> = first_run
            .steps(cx)
            .iter()
            .map(|step| match step {
                Step::Engines => t(cx, key::FIRST_STEP_ENGINES),
                Step::Agree => t(cx, key::FIRST_STEP_AGREE),
                Step::SetUp => t(cx, key::FIRST_STEP_SETUP),
            })
            .collect();
        let (title, lead, body) = match step {
            Step::Engines => (key::ENGINES_TITLE, Some(key::ENGINES_BODY), self.engines_step(cx)),
            Step::Agree => (key::DISCLAIMER_TITLE, None, self.agree_step(cx)),
            Step::SetUp => (key::FIRST_SETUP_TITLE, None, self.set_up_step(cx)),
        };
        let footer = self.footer(cx);
        let tk = tokens(cx);
        let head = v_flex()
            .gap(tk.u(2.))
            .child(text(Text::Headline, t(cx, title), cx).text_color(tk.color.text_1))
            .children(lead.map(|lead| text(Text::Hint, t(cx, lead), cx).text_color(tk.color.text_3)));
        // Compact at the minimum window height, full spacing at the default.
        let room = ((window.viewport_size().height - px(640.)) / px(160.)).clamp(0., 1.);
        let space = |units: f32| tk.u(3. + (units - 3.) * room);
        let gutter = tk.u(4.);
        let content = v_flex().px(gutter).gap(space(6.)).child(head).child(body);
        let column = v_flex()
            .w(px(WIDTH))
            .max_w_full()
            .flex_1()
            .min_h_0()
            .gap(space(6.))
            .pt(space(10.))
            .pb(space(7.))
            .child(steps("first-steps", labels, at, cx).w_full().flex_none())
            .child(scroll_area(("first-content", at)).flex_1().mx(-gutter).child(content))
            .child(footer.flex_none());
        div().flex().flex_col().items_center().size_full().px(tk.u(6.)).child(column)
    }
}
