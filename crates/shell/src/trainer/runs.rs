//! What a run does to a sheet: it holds it, writes its values and keeps what it leaves. A run names its sheet, never
//! its game: the user may show another engine's copy meanwhile.

use std::time::{SystemTime, UNIX_EPOCH};

use client::{
    library::GameId,
    profile::Active,
    trainer::{Sheet, SheetId},
};
use futures::channel::oneshot;
use gpui_kit::Context;

use super::{Hold, TrainerEvent, Trainers};

impl Trainers {
    /// Keeps `sheet` shown in its engine's slot until the `Hold` drops.
    pub fn hold(&mut self, sheet: SheetId, cx: &mut Context<Self>) -> Hold {
        let (release, released) = oneshot::channel::<()>();
        self.shelf.hold(sheet);
        let game = self.shelf.game_of(sheet).cloned();
        cx.spawn(async move |trainers, cx| {
            let _ = released.await;
            trainers
                .update(cx, |trainers, cx| {
                    let slot = trainers.shelf.release(sheet, &trainers.profiles);
                    let Some(game) = game else { return };
                    if slot.is_some_and(|(_, engine)| trainers.shelf.shows(&game, &engine)) {
                        trainers.installed(&game, cx);
                    } else if trainers.shelf.sheet(&game).is_some_and(|copy| copy.id == sheet) && !trainers.shelf.is_held(sheet) {
                        // Admission changed after Ended, even without a replacement sheet.
                        trainers.changed(&game, cx);
                    }
                    // A trainer chosen while held may have had no copy waiting.
                    if trainers.library.read(cx).open_id() == Some(&game) {
                        trainers.open(cx);
                    } else {
                        trainers.reconcile(&game, cx);
                    }
                })
                .ok();
        })
        .detach();
        Hold { _release: release }
    }

    /// The sheet a new run of `game` starts with: the shown one only if it is what the game asks for now (its trainer,
    /// stamp and release) and no run holds it.
    pub fn current(&self, game: &client::library::Game) -> Option<&Sheet> {
        let sheet = self.shelf.sheet(&game.id)?;
        let offer = game.offer()?;
        if self.shelf.is_held(sheet.id) || !self.shelf.shows(&game.id, &offer.engine) || sheet.trainer != offer.id {
            return None;
        }
        let picked = self.profiles.game(&game.id).releases.contains_key(&offer.id);
        let fits = if picked { sheet.stamp == self.asked(game, &offer.engine) } else { sheet.stamp == game.stamp };
        fits.then_some(sheet)
    }

    /// The write's number (`Sheet::set`); `None`: the cheat waits for its parent, or the sheet is gone.
    pub fn set(&mut self, sheet: SheetId, index: usize, value: f64, cx: &mut Context<Self>) -> Option<u32> {
        let write = self.shelf.exact_mut(sheet)?.set(index, value)?;
        let game = self.shelf.game_of(sheet)?.clone();
        cx.emit(TrainerEvent::Set { game, sheet, index, value });
        cx.notify();
        Some(write)
    }

    /// The run's session took or refused `index`'s write `write` of `sent` (`Sheet::answered`).
    pub fn answered(&mut self, sheet: SheetId, index: usize, write: u32, sent: f64, taken: bool, cx: &mut Context<Self>) {
        let Some(game) = self.shelf.game_of(sheet).cloned() else { return };
        let Some(copy) = self.shelf.exact_mut(sheet) else { return };
        let was = copy.values[index];
        let once = copy.answered(index, write, sent, taken);
        let value = copy.values[index];
        if value != was {
            cx.emit(TrainerEvent::Set { game: game.clone(), sheet, index, value });
            cx.notify();
        }
        if once {
            cx.emit(TrainerEvent::Sent { game, sheet, index, value: sent });
            cx.notify();
        }
    }

    /// Every cheat of `sheet` at rest, as a trainer starts.
    pub fn reset(&mut self, sheet: SheetId, cx: &mut Context<Self>) {
        let Some(game) = self.shelf.game_of(sheet).cloned() else { return };
        let Some(copy) = self.shelf.exact_mut(sheet) else { return };
        copy.reset();
        self.changed(&game, cx);
    }

    /// Counts a run that went live: the game's history only.
    pub fn game_opened(&mut self, game: &GameId, cx: &mut Context<Self>) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
        self.profiles.edit_game(game, |game| game.opened(now));
        cx.notify();
    }

    /// The mods a run of `sheet` starts with: the kept ones it restores; `None` unless its trainer saves them.
    pub fn saved_mods(&self, sheet: SheetId) -> Option<Vec<(usize, f64)>> {
        let sheet = self.shelf.exact(sheet)?;
        let kept = self.profiles.trainer(&sheet.trainer).saved()?;
        Some(sheet.restorable(kept))
    }

    /// The collection the last run of `sheet`'s trainer left on.
    pub fn active_kept(&self, sheet: SheetId) -> Option<Active> {
        self.profiles.trainer(&self.shelf.exact(sheet)?.trainer).active.clone()
    }

    /// Keeps what a run of `sheet` leaves on, when its trainer saves mods; nothing if the sheet is gone.
    pub fn trainer_closed(&mut self, sheet: SheetId, cx: &mut Context<Self>) {
        let Some(sheet) = self.shelf.exact(sheet) else { return };
        self.profiles.edit_trainer(&sheet.trainer, |trainer| trainer.keep(|never| (sheet.kept(never), sheet.activated().cloned())));
        cx.notify();
    }

    /// Keeps a run's time in the game's history.
    pub fn game_closed(&mut self, game: &GameId, secs: u64, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |game| game.closed(secs));
        cx.notify();
    }
}
