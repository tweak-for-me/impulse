//! The status bar: the live run, the log's problems and the hotkeys' state.

use gpui_kit::{App, Div, Entity, Hsla, IntoElement, SharedString, component::h_flex, div, prelude::*, px};
use i18n::{Arg, Key};
use tweak_ui::{
    Text, tokens,
    widgets::{Edge, Press, WithTip, anchor, bar, icon, icon_button, separator, text, tip},
};

use crate::{
    about::Link,
    hotkeys::{Hotkeys, Target},
    library::Library,
    log_view::LogView,
    run::Runs,
    trainer::Trainers,
    ui::{
        anchor,
        assets::Icon,
        key, status_button,
        text::{t, tf},
    },
    update::{Mode, Updates, chip},
};

pub fn status_bar(
    log: &Entity<LogView>,
    updates: &Entity<Updates>,
    runs: &Runs,
    library: &Library,
    trainers: &Trainers,
    hotkeys: &Hotkeys,
    cx: &App,
) -> impl IntoElement {
    let tk = tokens(cx);
    let (errors, warnings) = log.read(cx).problems();
    let open = log.read(cx).is_open();
    let log = log.clone();
    let problem = |count: usize, mark: Hsla, ink: Hsla| {
        h_flex()
            .gap(tk.u(1.5))
            .child(div().size(px(7.)).flex_none().bg(mark))
            .child(text(Text::Meta, count.to_string(), cx).text_color(ink))
    };
    let running = runs.live().and_then(|live| library.game(live));
    let log_label = t(cx, key::PAGE_LOG);
    let log_hover = tk.color.text_1;
    let log_button = status_button("log", log_label.clone(), cx)
        .gap(tk.u(2.5))
        .text_color(if open { log_hover } else { tk.color.text_3 })
        .when(open, |item| item.bg(tk.color.hover))
        .on_press(move |_, window, cx| log.update(cx, |log, cx| log.toggle(window, cx)))
        .child(text(Text::Meta, log_label, cx))
        .when(errors > 0, |item| item.child(problem(errors, tk.color.danger.base, tk.color.danger.ink)))
        .when(warnings > 0, |item| item.child(problem(warnings, tk.color.warning.base, tk.color.warning.ink)));
    bar(Edge::Top, cx)
        .flex()
        .items_center()
        .h(px(30.))
        .flex_none()
        .px(tk.u(5.))
        .gap(tk.u(5.5))
        .text_color(tk.color.text_3)
        .child(anchor(anchor::LINKS, links(cx)))
        .map(|bar| match running {
            Some(game) => {
                let (active, total) = trainers.sheet(&game.id).map_or((0, 0), |sheet| (sheet.active(), sheet.cheats().len()));
                bar.child(
                    h_flex()
                        .gap(tk.u(2.))
                        .child(div().size(px(7.)).flex_none().bg(tk.color.accent.base))
                        .child(text(Text::Meta, t(cx, key::PAGE_LIVE), cx).text_color(tk.color.accent.ink)),
                )
                .child(text(Text::Meta, game.name.clone(), cx))
                .child(text(
                    Text::Meta,
                    tf(cx, key::PAGE_ACTIVE, &[("active", Arg::Num(active as f64)), ("total", Arg::Num(total as f64))]),
                    cx,
                ))
            }
            None => bar.child(text(Text::Meta, t(cx, key::PAGE_IDLE), cx)),
        })
        .child(div().flex_1())
        .children(chip(updates, cx))
        .child(anchor(anchor::LOG, log_button))
        .child(anchor(anchor::HOTKEYS, hotkeys_status(hotkeys, cx)))
        .child(version(updates, cx))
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
        let label = t(cx, title);
        icon_button(title.0, label.clone(), icon(glyph.path(), 13., color), 22., cx).on_press(move |_, _, cx| link.open(cx)).tip(tip(label))
    };
    h_flex()
        .gap(tk.u(0.5))
        .child(quick(Link::Repo, Icon::Github, key::ABOUT_GITHUB, tk.color.text_3))
        .child(quick(Link::Discord, Icon::Discord, key::ABOUT_DISCORD, tk.color.text_3))
        .child(quick(Link::Bug, Icon::Bug, key::ABOUT_BUG, tk.color.text_3))
        .child(quick(Link::Support, Icon::Coffee, key::ABOUT_SUPPORT, tk.color.accent.ink))
        .child(separator(cx).h(tk.u(3.)).mr_0().ml(tk.u(2.)))
}

/// The hotkeys' state; while binding, the keys that end it.
fn hotkeys_status(hotkeys: &Hotkeys, cx: &App) -> Div {
    let tk = tokens(cx);
    // A cheat's slot has its keys in a popover over its cap.
    if let Some(Target::Key { required, .. }) = hotkeys.capturing() {
        let keys = t(cx, if *required { key::PAGE_BINDING } else { key::PAGE_BINDING_UNBIND });
        return text(Text::Meta, keys, cx).text_color(tk.color.accent.ink);
    }
    match hotkeys.is_armed() {
        true => text(Text::Meta, t(cx, key::PAGE_HOTKEYS_ON), cx),
        false => text(Text::Meta, t(cx, key::PAGE_HOTKEYS_OFF), cx).text_color(tk.color.text_4),
    }
}
