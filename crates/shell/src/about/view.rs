use gpui_kit::{
    AnyView, App, Context, Div, IntoElement, Render, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, icon, pressable, text},
};

use super::links::{EMAIL, Link, VERSION};
use crate::{
    settings::label,
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};

/// The ABOUT tab: who made it and how to reach them. Each row is one way to help, the support ones lit in the accent.
/// The update rows come in from their slice, so this one never names it.
pub struct AboutView {
    updates: AnyView,
}

impl AboutView {
    pub fn new(updates: AnyView) -> Self {
        Self { updates }
    }
}

impl Render for AboutView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(&self.updates, cx)
    }
}

fn page(updates: &AnyView, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let version = tf(cx, key::ABOUT_VERSION, &[("version", Arg::Str(VERSION))]);
    let intro = v_flex()
        .gap(tk.u(2.))
        .py(tk.u(4.))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .child(
            h_flex()
                .gap(tk.u(2.5))
                .child(text(Text::Headline, "IMPULSE", cx).text_color(tk.color.text_1))
                .child(text(Text::Meta, version, cx).text_color(tk.color.text_4)),
        )
        .child(text(Text::Meta, t(cx, key::ABOUT_TAGLINE), cx).text_color(tk.color.accent.ink))
        .child(text(Text::Body, t(cx, key::ABOUT_INTRO), cx).text_color(tk.color.text_3));
    let contact = tf(cx, key::ABOUT_CONTACT_HINT, &[("address", Arg::Str(EMAIL))]);
    v_flex()
        .px(tk.u(4.5))
        .py(tk.u(1.5))
        .child(intro)
        .child(updates.clone())
        .child(entry(cx, Icon::Github, Link::Repo, [key::ABOUT_GITHUB, key::ABOUT_STAR], t(cx, key::ABOUT_GITHUB_HINT), true))
        .child(entry(cx, Icon::Discord, Link::Discord, [key::ABOUT_DISCORD, key::ABOUT_JOIN], t(cx, key::ABOUT_DISCORD_HINT), false))
        .child(entry(cx, Icon::Bug, Link::Bug, [key::ABOUT_BUG, key::ABOUT_REPORT], t(cx, key::ABOUT_BUG_HINT), false))
        .child(entry(cx, Icon::Coffee, Link::Support, [key::ABOUT_SUPPORT, key::ABOUT_COFFEE], t(cx, key::ABOUT_SUPPORT_HINT), true))
        .child(entry(cx, Icon::Mail, Link::Email, [key::ABOUT_CONTACT, key::ABOUT_EMAIL], contact, false).border_b_0())
}

fn frame(cx: &App, glyph: Icon, lit: bool) -> Div {
    let tk = tokens(cx);
    h_flex().min_h(px(64.)).gap(tk.u(4.)).border_b_1().border_color(tk.color.stroke_1).child(icon(
        glyph.path(),
        20.,
        if lit { tk.color.accent.ink } else { tk.color.text_3 },
    ))
}

/// A row of the tab: a glyph (`lit` draws it in the accent), a title with its hint, and room for what the row offers.
pub fn tab_row(cx: &App, glyph: Icon, lit: bool, title: impl Into<SharedString>, hint: impl Into<SharedString>) -> Div {
    frame(cx, glyph, lit).child(label(title, hint, cx).flex_1().min_w_0())
}

/// A `tab_row` with its controls under the text, so a long hint keeps the whole width.
pub fn stacked_row(
    cx: &App,
    glyph: Icon,
    lit: bool,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    controls: impl IntoElement,
) -> Div {
    let tk = tokens(cx);
    frame(cx, glyph, lit)
        .items_start()
        .py(tk.u(3.5))
        .child(v_flex().flex_1().min_w_0().gap(tk.u(2.5)).child(label(title, hint, cx)).child(controls))
}

fn entry(cx: &App, glyph: Icon, link: Link, [title, action]: [Key; 2], hint: SharedString, lit: bool) -> Div {
    let tk = tokens(cx);
    let (role, ink) = if lit { (Role::Accent, tk.color.accent.ink) } else { (Role::Neutral, tk.color.text_3) };
    let caption = t(cx, action);
    let go = pressable(title.0, caption.clone(), Variant::Outline, role, Size::Sm, cx)
        .on_press(move |_, _, cx| link.open(cx))
        .child(caption)
        .child(icon(Icon::External.path(), 12., ink));
    tab_row(cx, glyph, lit, t(cx, title), hint).child(go)
}
