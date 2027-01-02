//! The status bar: the live run, the log's problems and the hotkeys' state.

use gpui_kit::{App, Div, Entity, Hsla, IntoElement, SharedString, component::h_flex, div, prelude::*, px};
use i18n::{Arg, Key};
use tweak_ui::{
    Text, tokens,
    widgets::{Edge, Press, WithTip, anchor, bar, icon, icon_button, separator, text, tip},
};

use super::{Page, owners::Owners};
use crate::{
    about::Link,
    hotkeys::Hotkeys,
    library::Library,
    log_view::LogView,
    plugins::part::Part,
    run::Runs,
    ui::{
        anchor,
        assets::Icon,
        key, status_button,
        text::{t, tf},
    },
    update::{Mode, Updates, chip},
};

pub(super) const HEIGHT: f32 = 30.;

impl Page {
    pub(super) fn status_bar(&self, cx: &App) -> impl IntoElement {
        let tk = tokens(cx);
        let Owners { library, runs, hotkeys, updates, .. } = &self.owners;
        bar(Edge::Top, cx)
            .flex()
            .items_center()
            .h(px(HEIGHT))
            .flex_none()
            .px(tk.u(5.))
            .gap(tk.u(5.5))
            .text_color(tk.color.text_3)
            .child(anchor(anchor::LINKS, links(cx)))
            .children(run_status(library.read(cx), runs.read(cx), cx))
            .children(said(&self.extensions.status, cx))
            .child(div().flex_1())
            .children(chip(updates, cx))
            .child(anchor(anchor::LOG, log_button(&self.log, cx)))
            .child(anchor(anchor::HOTKEYS, hotkeys_status(hotkeys.read(cx), cx)))
            .child(version(updates, cx))
    }
}

/// The plugins' lines after Impulse's own state, each in its plugin's frame.
fn said(parts: &[Part], cx: &App) -> Option<Div> {
    let tk = tokens(cx);
    let lines = parts.iter().enumerate().map(|(at, part)| {
        let whose = div().id(part.id.clone()).child(part.credit.picture(16.)).tip(tip(part.credit.of(&part.title, cx)));
        let line = h_flex().min_w_0().gap(tk.u(1.5)).child(whose).child(div().min_w_0().overflow_hidden().child(part.mount.clone()));
        anchor(anchor::PLUGIN_LINE.item(at), line)
    });
    let row = h_flex().min_w_0().overflow_hidden().gap(tk.u(5.5)).child(separator(cx).h(tk.u(3.)).mx_0().flex_none());
    (!parts.is_empty()).then(|| row.children(lines))
}

/// The live game with its active mods, or that nothing runs.
fn run_status(library: &Library, runs: &Runs, cx: &App) -> Vec<Div> {
    let tk = tokens(cx);
    let Some(game) = runs.live_game().and_then(|live| library.game(live)) else {
        return vec![text(Text::Meta, t(cx, key::PAGE_IDLE), cx)];
    };
    let live = h_flex()
        .gap(tk.u(2.))
        .child(div().size(px(7.)).flex_none().bg(tk.color.accent.base))
        .child(text(Text::Meta, t(cx, key::PAGE_LIVE), cx).text_color(tk.color.accent.ink));
    let name = text(Text::Meta, game.name.clone(), cx);
    if runs.solo(&game.id).is_some() {
        return vec![live, name];
    }
    let sheets = runs.live_sheets(cx).map(|(_, sheet)| sheet);
    let (active, total) = sheets.fold((0, 0), |(active, total), sheet| (active + sheet.active(), total + sheet.cheats().len()));
    let counts = [("active", Arg::Num(active as f64)), ("total", Arg::Num(total as f64))];
    vec![live, name, text(Text::Meta, tf(cx, key::PAGE_ACTIVE, &counts), cx)]
}

/// Opens and closes the log, with its errors and warnings.
fn log_button(log: &Entity<LogView>, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let (label, open) = (t(cx, key::PAGE_LOG), log.read(cx).is_open());
    let (errors, warnings) = log.read(cx).problems();
    let problem = |count: usize, mark: Hsla, ink: Hsla| {
        h_flex()
            .gap(tk.u(1.5))
            .child(div().size(px(7.)).flex_none().bg(mark))
            .child(text(Text::Meta, count.to_string(), cx).text_color(ink))
    };
    let log = log.clone();
    status_button("log", label.clone(), cx)
        .gap(tk.u(2.5))
        .text_color(if open { tk.color.text_1 } else { tk.color.text_3 })
        .when(open, |item| item.bg(tk.color.hover))
        .on_press(move |_, window, cx| log.update(cx, |log, cx| log.toggle(window, cx)))
        .child(text(Text::Meta, label, cx))
        .when(errors > 0, |item| item.child(problem(errors, tk.color.danger.base, tk.color.danger.ink)))
        .when(warnings > 0, |item| item.child(problem(warnings, tk.color.warning.base, tk.color.warning.ink)))
}

/// The build's version; a click opens the changelog.
fn version(updates: &Entity<Updates>, cx: &App) -> impl IntoElement {
    let updates = updates.clone();
    let label = SharedString::new_static(concat!("IMPULSE ", env!("CARGO_PKG_VERSION")));
    status_button("version", label.clone(), cx)
        .text_color(tokens(cx).color.text_4)
        .on_press(move |_, _, cx| updates.update(cx, |updates, cx| updates.present(Mode::Changelog, cx)))
        .child(text(Text::Meta, label, cx))
}

/// The project's places, one click from anywhere; support rests in the accent.
fn links(cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let quick = |link: Link, glyph: Icon, title: Key, color: Hsla| {
        icon_button(title.0, t(cx, title), icon(glyph.path(), 13., color), 22., cx).on_press(move |_, _, cx| link.open(cx)).tipped()
    };
    h_flex()
        .gap(tk.u(0.5))
        .child(quick(Link::Repo, Icon::Github, key::ABOUT_GITHUB, tk.color.text_3))
        .child(quick(Link::Discord, Icon::Discord, key::ABOUT_DISCORD, tk.color.text_3))
        .child(quick(Link::Bug, Icon::Bug, key::ABOUT_BUG, tk.color.text_3))
        .child(quick(Link::Support, Icon::Coffee, key::ABOUT_SUPPORT, tk.color.accent.ink))
        .child(separator(cx).h(tk.u(3.)).mr_0().ml(tk.u(2.)))
}

/// The hotkeys' state.
fn hotkeys_status(hotkeys: &Hotkeys, cx: &App) -> Div {
    let tk = tokens(cx);
    match hotkeys.is_armed() {
        true => text(Text::Meta, t(cx, key::PAGE_HOTKEYS_ON), cx),
        false => text(Text::Meta, t(cx, key::PAGE_HOTKEYS_OFF), cx).text_color(tk.color.text_4),
    }
}
