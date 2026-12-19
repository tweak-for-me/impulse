//! The pin heading, independent of the card's host and actions.

use gpui_kit::{
    App, Div, IntoElement, SharedString, Stateful,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px, relative, rgb,
};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Size, text},
};

const BADGE: f32 = 40.;
pub(crate) const CLOSE_INSET: f32 = 2.;

/// The badge and close button align with the name field.
pub(crate) fn field_height(cx: &App) -> f32 {
    tokens(cx).character.controls[Size::Md as usize].height
}

pub(crate) fn head(picture: Option<impl IntoElement>, badge: Div, title: Div, close: Stateful<Div>, cx: &App) -> Div {
    let tk = tokens(cx);
    match picture {
        Some(picture) => {
            // Occluding, so the picture under it does not take its press too.
            let close =
                div().occlude().absolute().top(tk.u(1.5)).right(tk.u(1.5)).rounded(tk.radius(Radius::Sm)).bg(tk.color.scrim).child(close);
            let badge = badge.size(px(BADGE)).mt(px(-BADGE / 4.));
            let row = h_flex().items_start().gap(tk.u(3.)).px(tk.u(3.5)).child(badge).child(title.pt(tk.u(1.)));
            v_flex().relative().child(picture).child(close).child(row)
        }
        None => h_flex()
            .items_start()
            .gap(tk.u(2.5))
            .pl(tk.u(3.5))
            .pr(tk.u(CLOSE_INSET))
            .pt(tk.u(3.5))
            .child(badge.size(px(field_height(cx))))
            .child(title)
            .child(close),
    }
}

pub(crate) fn badge(color: u32, glyph: impl IntoElement, cx: &App) -> Div {
    let tk = tokens(cx);
    h_flex()
        .flex_none()
        .justify_center()
        .rounded(tk.radius(Radius::Base))
        .bg(rgb(color))
        .border_2()
        .border_color(tk.material.pop.fill)
        .child(glyph)
}

pub(crate) fn title(name: impl IntoElement, kind: impl Into<SharedString>, cx: &App) -> Div {
    let tk = tokens(cx);
    v_flex().flex_1().min_w_0().gap(tk.u(0.5)).child(name).child(text(Text::Meta, kind, cx).text_color(tk.color.text_3))
}

pub(crate) fn name(words: impl Into<SharedString>, cx: &App) -> Div {
    text(Text::Lead, words, cx).line_height(relative(1.2)).text_color(tokens(cx).color.text_1)
}
