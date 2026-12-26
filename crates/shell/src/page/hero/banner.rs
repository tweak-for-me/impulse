//! The open game's art and title.

use client::library::Game;
use gpui_kit::{AnyElement, App, Div, Hsla, div, linear_color_stop, linear_gradient, prelude::*, px};
use tweak_theme::Stage;
use tweak_ui::{Text, look::knobs, tokens, widgets::Size};

use crate::{
    page::artwork::header,
    trainer::{Trainers, title},
};

/// The art is the stage itself, behind the whole page.
pub(super) fn backdrop(cx: &App) -> bool {
    knobs(cx).stage == Stage::Artwork
}

/// The title leaves room at the top for the pinned bar.
/// `meta`: the line under the title, instead of the trainer's own.
pub fn banner(game: &Game, trainers: &Trainers, art_shown: bool, meta: Option<AnyElement>, cx: &App) -> Div {
    let tk = tokens(cx);
    let base = tk.stage.base;
    let background = backdrop(cx);
    let cover = || div().absolute().top_0().left_0().size_full();
    div()
        .relative()
        .min_h(px(230.))
        .flex_none()
        .flex()
        .flex_col()
        .justify_between()
        .gap(tk.u(5.))
        .px(tk.u(6.))
        .pt(tk.u(4.))
        .pb(tk.u(5.5))
        .overflow_hidden()
        .when(!background, |hero| hero.border_b_1().border_color(tk.color.stroke_1))
        .when(art_shown && !background, |hero| {
            hero.when_some(header(game), |hero, image| hero.child(cover().child(image)))
                .child(cover().bg(linear_gradient(
                    90.,
                    linear_color_stop(Hsla { a: 0.94, ..base }, 0.),
                    linear_color_stop(Hsla { a: 0.15, ..base }, 0.8),
                )))
                .child(cover().bg(linear_gradient(180., linear_color_stop(Hsla { a: 0., ..base }, 0.4), linear_color_stop(base, 1.))))
        })
        // No art: the stage shows through the accent's glow.
        .when(!art_shown && !background, |hero| {
            hero.child(cover().bg(linear_gradient(
                120.,
                linear_color_stop(Hsla { a: 0., ..base }, 0.35),
                linear_color_stop(tk.color.accent.soft, 1.),
            )))
        })
        .child(div().h(px(tk.character.controls[Size::Lg as usize].height)))
        .child(title(trainers, game, Text::Display, meta, cx).relative())
}
