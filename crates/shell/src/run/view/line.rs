//! The run where its page is not in sight, in a bar over something else.

use gpui_kit::{AnyElement, App, Div, Entity, Stateful, component::h_flex, div, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, styled, text},
};

use super::busy;
use crate::{
    run::Runs,
    ui::{key, text::t},
};

/// Whose run it is, its clock or what it waits for, and STOP, which `stop` places; none with nothing running.
pub fn run_line(runs: &Entity<Runs>, stop: impl FnOnce(Stateful<Div>) -> AnyElement, cx: &App) -> Option<Div> {
    let tk = tokens(cx);
    let run = runs.read(cx);
    let id = run.game()?;
    let game = run.library.read(cx).game(id)?;
    let live = run.live_game() == Some(id);
    let clock = run.clock().filter(|_| live).map(|clock| styled(div(), Text::Field, tk).text_color(tk.color.text_2).child(clock.clone()));
    let waits = busy(run, id, cx).filter(|_| !live).map(|stage| text(Text::Hint, stage, cx).text_color(tk.color.accent.ink));
    let caption = t(cx, if live { key::RUN_STOP } else { key::RUN_ASK_CANCEL });
    let runs = runs.clone();
    let face = button("run-stop", caption, Variant::Solid, if live { Role::Danger } else { Role::Neutral }, Size::Md, cx)
        .on_press(move |_, _, cx| runs.update(cx, |runs, cx| runs.stop_all(cx)));
    Some(
        h_flex()
            .gap(tk.u(3.))
            .child(
                h_flex()
                    .gap(tk.u(2.))
                    .child(div().size(px(7.)).flex_none().bg(tk.color.accent.base))
                    .child(text(Text::Name, game.name.clone(), cx).truncate())
                    .children(clock)
                    .children(waits),
            )
            .when(!run.is_stopping(), |line| line.child(stop(face))),
    )
}
