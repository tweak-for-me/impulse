//! A game's name over its mods, version, store and play time.

use client::library::{Game, Support};
use gpui_kit::{App, Div, IntoElement, SharedString, component::h_flex, div, prelude::*, relative};
use i18n::Arg;
use tweak_ui::{
    Text, tokens,
    widgets::{icon, text},
};

use super::Trainers;
use crate::ui::{
    assets::Icon,
    key,
    text::{digits, t, tf},
};

/// `role`: the name's text role (`Display`, `Headline`).
pub fn title(trainers: &Trainers, game: &Game, role: Text, cx: &App) -> Div {
    let tk = tokens(cx);
    let has_trainer = game.support != Support::NoTrainer;
    let title_size = tk.text(tk.character.of_text(role).size);
    div()
        .flex()
        .flex_col()
        .gap(title_size * 0.18)
        .child(text(role, SharedString::from(&game.name), cx).line_height(relative(0.95)).text_color(if has_trainer {
            tk.color.text_1
        } else {
            tk.color.text_3
        }))
        .child(meta(trainers, game, cx))
}

fn meta(trainers: &Trainers, game: &Game, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let slash = || text(Text::Meta, "/", cx).text_color(tk.color.text_4);
    let mods = match game.support {
        Support::NoTrainer => t(cx, key::TRAINER_NONE),
        // The catalog count, until the trainer itself is there.
        _ => {
            let count = trainers.sheet(&game.id).map_or(game.mods as usize, |sheet| sheet.cheats().len());
            tf(cx, key::TRAINER_MODS, &[("count", Arg::Num(count as f64))])
        }
    };
    let version = match game.install.as_ref().map(|install| install.build) {
        Some(Some(version)) => tf(cx, key::TRAINER_VERSION, &[("version", Arg::Num(version.into()))]),
        Some(None) => t(cx, key::TRAINER_VERSION_UNKNOWN),
        None => t(cx, key::TRAINER_NOT_INSTALLED),
    };
    let profile = trainers.game_profile(&game.id);
    h_flex()
        .flex_wrap()
        .gap_x(tk.u(2.5))
        .gap_y(tk.u(1.))
        .text_color(tk.color.text_3)
        .child(text(Text::Meta, mods, cx))
        .child(slash())
        .child(
            h_flex()
                .gap(tk.u(1.5))
                .child(text(Text::Meta, version, cx))
                .when(game.support == Support::Ready, |version| version.child(icon(Icon::Check.path(), 13., tk.color.accent.ink)))
                .when(game.support == Support::UpdatePending, |version| {
                    version.child(text(Text::Meta, t(cx, key::TRAINER_UPDATE_PENDING), cx).text_color(tk.color.warning.ink))
                }),
        )
        .child(slash())
        .child(text(Text::Meta, game.store.as_ref().map_or_else(|| t(cx, key::PAGE_CUSTOM), SharedString::from), cx))
        .when_some(game.trainer_from.as_ref(), |meta, from| {
            meta.child(slash()).child(text(Text::Meta, tf(cx, key::TRAINER_FROM, &[("store", Arg::Str(&from.name))]), cx))
        })
        .when(profile.sessions > 0, |meta| {
            let sessions = tf(cx, key::TRAINER_SESSIONS, &[("count", Arg::Num(profile.sessions as f64))]);
            meta.child(slash()).child(text(Text::Meta, played(profile.played, cx), cx)).child(slash()).child(text(Text::Meta, sessions, cx))
        })
}

/// `42 MIN PLAYED`, then `1.2 H PLAYED`.
fn played(secs: u64, cx: &App) -> SharedString {
    match secs {
        0..3600 => tf(cx, key::TRAINER_PLAYED_MIN, &[("count", Arg::Num((secs / 60) as f64))]),
        _ => {
            let hours = secs as f64 / 3600.;
            tf(cx, key::TRAINER_PLAYED_HOURS, &[("hours", Arg::Str(&digits(cx, &format!("{hours:.1}")))), ("count", Arg::Num(hours))])
        }
    }
}
