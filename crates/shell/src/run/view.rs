//! What the page shows of a run: its button and stage, the session panel and the note over the cheat list.

use std::time::Duration;

use client::{
    library::{Game, GameId},
    run::Stage,
};
use gpui_kit::{
    AnyElement, App, Div, Entity, IntoElement, SharedString,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px, relative,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, icon, keycap, panel, pressable, styled, text},
};

use super::{Ask, Runs, State, clock::print};
use crate::{
    trainer::Trainers,
    ui::{
        assets::Icon,
        key,
        text::{self as texts, t, tf, why},
    },
};

fn label(stage: Stage, runs: &Runs, cx: &App) -> SharedString {
    let key = match stage {
        Stage::Preparing => key::RUN_PREPARING,
        Stage::WaitingForApp => return tf(cx, key::RUN_RIVAL_WAIT, &[("app", Arg::Str(&rival_name(runs, cx)))]),
        Stage::Launching => key::RUN_LAUNCHING,
        Stage::WaitingForGame => key::RUN_WAITING,
        Stage::Attaching => key::RUN_ATTACHING,
    };
    t(cx, key)
}

fn rival_name(runs: &Runs, cx: &App) -> SharedString {
    runs.rival().map(|rival| texts::text(cx, &rival.name)).unwrap_or_default()
}

/// LAUNCH + ATTACH (through `Ask`), the run's stage, or STOP; `covered`: it lies over art, so STOP
/// takes the page's color under its outline.
pub fn run_button(runs: &Entity<Runs>, ask: &Entity<Ask>, game: &Game, covered: bool, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let run = runs.read(cx);
    let state = run.state(&game.id);
    let starting = match state {
        State::Starting(stage) => Some(stage),
        _ => None,
    };
    let stoppable = starting.is_some() || matches!(state, State::Live);
    let stopping = matches!(state, State::Stopping);
    let launchable = run.can_start(game, cx);
    let stopping_text = t(cx, key::RUN_STOPPING);
    let stop_text = t(cx, key::RUN_STOP);
    let launch_text = t(cx, key::RUN_LAUNCH);
    let enter_text = t(cx, key::RUN_ENTER);
    let close = (starting == Some(Stage::WaitingForApp)).then(|| tf(cx, key::RUN_RIVAL_CLOSE, &[("app", Arg::Str(&rival_name(run, cx)))]));
    let (stop, start, id, support) = (runs.clone(), ask.clone(), game.id.clone(), game.support);
    let rival = runs.clone();
    h_flex()
        .gap(tk.u(2.))
        .when_some(starting, |bar, stage| bar.child(text(Text::Label, label(stage, run, cx), cx).text_color(tk.color.accent.ink)))
        .when_some(close, |bar, caption| {
            bar.child(
                pressable("close-rival", caption.clone(), Variant::Outline, Role::Accent, Size::Lg, cx)
                    .on_press(move |_, _, cx| rival.update(cx, |runs, cx| runs.close_rival(cx)))
                    .child(caption),
            )
        })
        .when(stopping, |bar| bar.child(text(Text::Label, stopping_text, cx).text_color(tk.color.accent.ink)))
        .when(stoppable, |bar| {
            bar.child(
                pressable("stop", stop_text.clone(), Variant::Outline, Role::Accent, Size::Lg, cx)
                    .when(covered, |button| button.bg(tk.color.scrim))
                    .on_press(move |_, _, cx| stop.update(cx, |runs, cx| runs.stop(cx)))
                    .child(div().size(px(9.)).flex_none().bg(tk.color.accent.base))
                    .child(stop_text),
            )
        })
        .when(launchable, |bar| {
            bar.child(
                pressable("launch", launch_text.clone(), Variant::Solid, Role::Accent, Size::Lg, cx)
                    .pl(tk.u(4.))
                    .pr(tk.u(2.5))
                    .gap(tk.u(3.))
                    .on_press(move |_, window, cx| start.update(cx, |ask, cx| ask.launch(id.clone(), support, window, cx)))
                    .child(icon(Icon::Play.path(), 13., tk.color.accent.fg))
                    .child(launch_text)
                    .child(
                        keycap("launch-key", enter_text, cx)
                            .bg(tk.color.accent.base.opacity(0.))
                            .border_color(tk.color.accent.fg.opacity(0.45))
                            .text_color(tk.color.accent.fg),
                    ),
            )
        })
}

/// The live run's clock, or the last run's time, over the active count and `scope`, the hotkeys' switch.
/// `strip`: all of it in one line that wraps.
pub fn session_panel(runs: &Runs, trainers: &Trainers, game: &Game, strip: bool, scope: AnyElement, cx: &App) -> Div {
    let tk = tokens(cx);
    let running = matches!(runs.state(&game.id), State::Live);
    let live = runs.clock().filter(|_| running);
    let last = trainers.game_profile(&game.id).last;
    let title = t(cx, if live.is_none() && last > 0 { key::RUN_LAST_SESSION } else { key::RUN_SESSION });
    let sheet = trainers.sheet(&game.id);
    let total = sheet.map_or(game.mods as usize, |sheet| sheet.cheats().len());
    let active = match (running, sheet) {
        (true, Some(sheet)) => format!("{:02}", sheet.active()),
        _ => "-".to_owned(),
    };
    let active = h_flex()
        .gap(tk.u(2.))
        .child(text(Text::Code, active, cx).text_color(if running { tk.color.accent.ink } else { tk.color.text_4 }))
        .child(text(Text::Code, format!("/ {total}"), cx).text_color(tk.color.text_4));
    let clock = |role: Text| {
        let face = styled(div(), role, tk).line_height(relative(1.15)).text_color(if running { tk.color.text_1 } else { tk.color.text_4 });
        match live {
            Some(clock) => face.child(clock.clone()),
            None => face.child(print(Duration::from_secs(last))),
        }
    };
    let box_el = panel(cx).flex().px(tk.u(4.));
    if strip {
        let pair = |name: SharedString| h_flex().gap(tk.u(3.)).child(caption(name, cx));
        return box_el
            .flex_wrap()
            .items_center()
            .gap_x(tk.u(8.))
            .gap_y(tk.u(1.5))
            .py(tk.u(2.5))
            .child(pair(title).child(clock(Text::Headline)))
            .child(div().flex_1())
            .child(pair(t(cx, key::RUN_ACTIVE)).child(active))
            .child(pair(t(cx, key::RUN_HOTKEYS)).child(scope));
    }
    // In a taller box the stats keep to its bottom.
    box_el
        .flex_col()
        .justify_between()
        .pt(tk.u(3.5))
        .pb(tk.u(1.5))
        .child(v_flex().child(caption(title, cx)).child(clock(Text::Figure).mt(tk.u(1.5)).mb(tk.u(2.5))))
        .child(v_flex().child(stat(t(cx, key::RUN_ACTIVE), cx).child(active)).child(stat(t(cx, key::RUN_HOTKEYS), cx).child(scope)))
}

/// The line above the cheat list while the trainer is not live.
pub fn run_note(runs: &Runs, game: &GameId, cx: &App) -> Div {
    let tk = tokens(cx);
    match runs.state(game) {
        State::Failed(error) => text(Text::Meta, why(cx, error), cx).text_color(tk.color.warning.ink),
        State::Starting(stage) => text(Text::Meta, label(stage, runs, cx), cx).text_color(tk.color.accent.ink),
        State::Stopping => text(Text::Meta, t(cx, key::RUN_STOPPING), cx).text_color(tk.color.accent.ink),
        State::Idle | State::Live => text(Text::Meta, t(cx, key::RUN_IDLE), cx).text_color(tk.color.text_3),
    }
}

fn caption(label: SharedString, cx: &App) -> Div {
    text(Text::Eyebrow, label, cx).text_color(tokens(cx).color.text_3)
}

fn stat(name: SharedString, cx: &App) -> Div {
    h_flex().h(px(40.)).justify_between().border_t_1().border_color(tokens(cx).color.stroke_1).child(caption(name, cx))
}
