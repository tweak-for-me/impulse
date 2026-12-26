//! The program a game's trainers attach to when the user chose it: what runs now, and a run that found nothing goes on
//! with the choice.

use blocking::unblock;
use client::{
    library::{Game, GameId},
    run::{self, Stage},
};
use gpui_kit::{App, Context, Entity, SharedString, Task, base::Align, prelude::*};
use model::FailureKind;
use tweak_ui::{
    Role,
    widgets::{Item, Menu, Size, Variant, pressable_on_media},
};

use crate::{
    run::{RunEvent, Runs, State},
    ui::{key, text::t},
};

#[derive(Default)]
pub(in crate::run) struct Programs {
    /// By file name, as read when a menu opened last; `None` until then.
    list: Option<Vec<SharedString>>,
    /// The game whose Choose process menu is open.
    pub open: Option<GameId>,
    _reading: Option<Task<()>>,
}

impl Runs {
    /// Reads what runs now, for a menu of the open game.
    pub fn read_programs(&mut self, cx: &mut Context<Self>) {
        let Some(site) = self.library.read(cx).opened().and_then(|game| game.target()) else { return };
        self.programs.list = None;
        self.programs._reading = Some(cx.spawn(async move |runs, cx| {
            let list = unblock(move || run::programs(&site)).await.into_iter().map(Into::into).collect();
            runs.update(cx, |runs, cx| {
                runs.programs.list = Some(list);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// `game`'s run waits for its program, or found none: the user may name it.
    fn can_choose(&self, game: &GameId, cx: &App) -> bool {
        self.playing.is_none()
            && match self.state(game, cx) {
                State::Starting(stage) => stage == Stage::WaitingForGame,
                State::Failed(error) => {
                    !self.is_active()
                        && matches!(error.kind, FailureKind::NotStarted | FailureKind::NotRunning | FailureKind::ExternalLaunch)
                }
                _ => false,
            }
    }

    /// Keeps `process` as `game`'s (`None`: the trainer's own again) and looks for it: the wait under way starts over.
    /// After a failure Auto only takes the choice back: it would start the game.
    fn choose_process(&mut self, game: &GameId, process: Option<&str>, cx: &mut Context<Self>) {
        if !self.can_choose(game, cx) {
            return;
        }
        let waiting = self.selected_id(game, cx);
        if let Some(id) = waiting {
            if self.library.read(cx).game(game).is_some_and(|game| game.process.as_deref() == process) {
                return;
            }
            self.remove(id, None, false);
            self.changed(RunEvent::Ended, cx);
        }
        self.library.update(cx, |library, cx| library.set_process(game, process, cx));
        if waiting.is_some() || process.is_some() {
            // The dropped run's sheet is free only later: the launch waits for it.
            self.launch(game.clone(), cx);
        }
    }
}

/// Auto, `own` (the game's choice) if it does not run, then what runs; `picks` gives a row what it does with its choice.
pub fn process_items(runs: &Runs, own: Option<&str>, picks: impl Fn(Item, Option<SharedString>) -> Item, cx: &App) -> Vec<Item> {
    let row =
        |name: SharedString| picks(Item::new(name.clone()).current(own.is_some_and(|own| own.eq_ignore_ascii_case(&name))), Some(name));
    let runs = runs.programs.list.as_deref();
    let gone = own.filter(|own| runs.is_none_or(|runs| runs.iter().all(|name| !own.eq_ignore_ascii_case(name))));
    let note = |words| Item::new(t(cx, words)).disabled(true);
    let mut running: Vec<Item> = match runs {
        None => vec![note(key::LIBRARY_VERSION_LOADING)],
        Some([]) => vec![note(key::RUN_PROCESS_NONE)],
        Some(runs) => runs.iter().cloned().map(row).collect(),
    };
    running[0] = std::mem::replace(&mut running[0], Item::new("")).group(t(cx, key::RUN_PROCESS_RUNNING));
    let auto = picks(Item::new(t(cx, key::RUN_PROCESS_AUTO)).current(own.is_none()), None);
    [auto].into_iter().chain(gone.map(|name| row(name.to_owned().into()))).chain(running).collect()
}

/// Choose process, beside a run that waits for its game or found none.
pub(in crate::run) fn process_menu(runs: &Entity<Runs>, game: &Game, covered: bool, cx: &App) -> Option<Menu> {
    let run = runs.read(cx);
    if !run.can_choose(&game.id, cx) {
        return None;
    }
    let caption = t(cx, key::RUN_PROCESS_CHOOSE);
    let name = caption.clone();
    let trigger = move |_: bool, cx: &App| {
        pressable_on_media(covered, "choose-process", name.clone(), Variant::Outline, Role::Neutral, Size::Lg, cx).child(name.clone())
    };
    let (own, id, view, of) = (game.process.clone(), game.id.clone(), runs.clone(), game.id.clone());
    let items = move |cx: &App| {
        let picks = |item: Item, choice: Option<SharedString>| {
            let game = id.clone();
            item.on_pick_in(&view.downgrade(), move |runs, _, cx| runs.choose_process(&game, choice.as_deref(), cx))
        };
        process_items(view.read(cx), own.as_deref(), picks, cx)
    };
    let owner = runs.clone();
    let menu =
        Menu::new(caption, trigger, items).align(Align::End).open(run.programs.open.as_ref() == Some(&game.id), move |open, _, cx| {
            owner.update(cx, |runs, cx| {
                runs.programs.open = open.then(|| of.clone());
                if open {
                    runs.read_programs(cx);
                }
                cx.notify();
            });
        });
    Some(menu)
}
