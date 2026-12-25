//! The game list with what it takes from the slices it cannot name: its rows' marks, and hiding one of them.

use client::library::GameId;
use gpui_kit::{App, Entity, Window, prelude::*};
use i18n::Arg;
use tweak_ui::widgets::toast;

use super::owners::Owners;
use crate::{
    help::Help,
    library::{Actions, Library, Marks, Played, Sidebar},
    run::{RunEvent, Runs},
    trainer::{GameMarksChanged, Trainers},
    ui::{
        key, say,
        text::{t, tf},
    },
};

pub(super) fn sidebar(owners: &Owners, help: &Entity<Help>, actions: Actions, window: &mut Window, cx: &mut App) -> Entity<Sidebar> {
    let Owners { settings, library, trainers, runs, picker, .. } = owners;
    cx.new(|cx| {
        // What `marks` reads: a cheat's value or key leaves the list alone.
        cx.subscribe(trainers, |sidebar: &mut Sidebar, _, _: &GameMarksChanged, cx| sidebar.remark(cx)).detach();
        cx.subscribe(runs, |sidebar: &mut Sidebar, _, event: &RunEvent, cx| {
            if event.changes_state() {
                sidebar.remark(cx);
            }
        })
        .detach();
        cx.observe(help, |sidebar: &mut Sidebar, help, cx| sidebar.set_touring(help.read(cx).touring(cx), cx)).detach();
        let marks = marks(trainers.clone(), runs.clone());
        Sidebar::new(library.clone(), settings.clone(), picker.clone(), marks, actions, window, cx)
    })
}

/// The starred games, those Impulse ran, and the run.
fn marks(trainers: Entity<Trainers>, runs: Entity<Runs>) -> impl Fn(&App) -> Marks {
    move |cx| {
        let trainers = trainers.read(cx);
        let favorites = trainers.profiles().favorites().map(|(id, record)| (id.clone(), record)).collect();
        let hidden = trainers.profiles().hidden().cloned().collect();
        let runs = runs.read(cx);
        let waiting = runs.waiting().cloned();
        Marks { favorites, hidden, played: played(trainers), live: runs.live_game().cloned(), waiting }
    }
}

/// Each game Impulse ran but the hidden ones, for the search's Recent.
pub(super) fn history(trainers: Entity<Trainers>) -> impl Fn(&App) -> Played {
    move |cx| {
        let trainers = trainers.read(cx);
        let mut played = played(trainers);
        played.retain(|id, _| !trainers.game_profile(id).hidden);
        played
    }
}

fn played(trainers: &Trainers) -> Played {
    trainers.profiles().played().map(|(id, played)| (id.clone(), played)).collect()
}

/// Takes the game off the list, with an Undo as its row goes, or puts it back.
pub(super) fn toggle_hidden(library: &Entity<Library>, trainers: &Entity<Trainers>, id: &GameId, window: &mut Window, cx: &mut App) {
    let hide = !trainers.read(cx).game_profile(id).hidden;
    trainers.update(cx, |trainers, cx| trainers.set_hidden(id, hide, cx));
    let Some(name) = library.read(cx).game(id).filter(|_| hide).map(|game| game.name.clone()) else { return };
    let (trainers, id) = (trainers.clone(), id.clone());
    let note = toast(tf(cx, key::PAGE_HIDDEN, &[("name", Arg::Str(&name))])).action(t(cx, key::PAGE_UNDO), move |_, cx| {
        trainers.update(cx, |trainers, cx| trainers.set_hidden(&id, false, cx));
    });
    say(note, window, cx);
}
