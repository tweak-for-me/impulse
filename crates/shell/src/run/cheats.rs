//! What a live run sends its trainer: a control's value, a hotkey's, a collection's, one at a time in order; a value
//! refused goes back.

use std::sync::Arc;

use client::{library::GameId, profile::Values, trainer::Step};
use futures::{
    StreamExt,
    channel::mpsc::{self, UnboundedSender},
};
use gpui_kit::{Context, Task};
use model::{Failure, Session};

use super::{Play, RunEvent, Runs};

/// A value on its way to the trainer; `write`: its number on the sheet, none for a press.
pub(super) struct Write {
    index: usize,
    key: String,
    value: f64,
    write: Option<u32>,
}

enum Answer {
    Taken,
    Refused(Failure),
    /// Not sent: its parent's activation was refused meanwhile.
    Dropped,
}

/// Sends a run's values one by one, each answered before the next goes: a child's after its parent's, and the answers
/// in the order sent. Dropping the task drops what waits.
pub(super) fn writer(session: Arc<dyn Session>, cx: &mut Context<Runs>) -> (UnboundedSender<Write>, Task<()>) {
    let (writes, mut queued) = mpsc::unbounded::<Write>();
    let task = cx.spawn(async move |runs, cx| {
        while let Some(Write { index, key, value, write }) = queued.next().await {
            let Ok(sendable) = runs.update(cx, |runs, cx| runs.sendable(index, value, cx)) else { return };
            let answer = match sendable {
                false => Answer::Dropped,
                true => session.set(&key, value).await.map_or_else(
                    |e| {
                        log::warn!("{key} = {value}: {e:#}");
                        Answer::Refused(e)
                    },
                    |()| Answer::Taken,
                ),
            };
            if runs.update(cx, |runs, cx| runs.answered(index, value, write, answer, cx)).is_err() {
                return;
            }
        }
    });
    (writes, task)
}

impl Runs {
    /// Sets a live cheat and sends it, unless it waits for its parent. One that sets nothing (no `key`) takes it at once.
    pub fn set(&mut self, index: usize, value: f64, cx: &mut Context<Self>) {
        let Some(game) = self.live().cloned() else { return };
        let Some(write) = self.trainers.update(cx, |trainers, cx| trainers.set(&game, index, value, cx)) else { return };
        if !self.send(index, value, Some(write), cx) {
            self.trainers.update(cx, |trainers, cx| trainers.answered(&game, index, write, value, true, cx));
        }
    }

    /// A hotkey slot of a live cheat.
    pub fn step(&mut self, index: usize, slot: usize, cx: &mut Context<Self>) {
        let Some(game) = self.live() else { return };
        match self.trainers.read(cx).sheet(game).and_then(|sheet| sheet.step(index, slot)) {
            Some(Step::Press) => self.press(index, cx),
            Some(Step::Set(next)) => self.set(index, next, cx),
            None => {}
        }
    }

    /// A live button cheat's press: sent, kept nowhere.
    pub fn press(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(game) = self.live() else { return };
        let sheet = self.trainers.read(cx).sheet(game).filter(|sheet| sheet.ready(index));
        if let Some(pressed) = sheet.map(|sheet| sheet.cheats()[index].args.pressed) {
            self.send(index, pressed, None, cx);
            cx.emit(RunEvent::Pressed(index));
        }
    }

    /// Sets the live cheats to `values`, as moving each control would.
    pub fn apply(&mut self, values: &Values, cx: &mut Context<Self>) {
        let Some(game) = self.live() else { return };
        let Some(changes) = self.trainers.read(cx).sheet(game).map(|sheet| sheet.changes(values)) else { return };
        for (index, value) in changes {
            self.set(index, value, cx);
        }
    }

    /// RESET: every live mod at rest; with no run, the kept ones are forgotten.
    pub fn reset(&mut self, game: &GameId, cx: &mut Context<Self>) {
        if !self.is_live(game) {
            return self.trainers.update(cx, |trainers, cx| trainers.forget_kept(game, cx));
        }
        if let Some(rest) = self.trainers.read(cx).sheet(game).map(|sheet| sheet.rest(&sheet.live_values())) {
            self.apply(&rest, cx);
        }
    }

    /// The live game's collection `at`: its mods on, or at rest when all of them are.
    pub fn toggle_collection(&mut self, game: &GameId, at: usize, cx: &mut Context<Self>) {
        if !self.is_live(game) {
            return;
        }
        let trainers = self.trainers.read(cx);
        let (Some(collection), Some(sheet)) = (trainers.trainer_profile(game).collections.get(at), trainers.sheet(game)) else { return };
        let values = if sheet.holds(&collection.mods) { sheet.rest(&collection.mods) } else { collection.mods.clone() };
        self.apply(&values, cx);
    }

    /// Queues the value for the trainer; `false` for a cheat that sets nothing.
    fn send(&self, index: usize, value: f64, write: Option<u32>, cx: &mut Context<Self>) -> bool {
        let Play::Live { game, writes, .. } = &self.play else { return false };
        let Some(key) = self.trainers.read(cx).sheet(game).and_then(|sheet| sheet.cheats()[index].key.clone()) else { return false };
        // Gone only with the run.
        let _ = writes.unbounded_send(Write { index, key, value, write });
        true
    }

    fn sendable(&self, index: usize, value: f64, cx: &Context<Self>) -> bool {
        let sheet = self.live().and_then(|game| self.trainers.read(cx).sheet(game));
        sheet.is_some_and(|sheet| sheet.sendable(index, value))
    }

    /// The trainer's answer to a value of the live run.
    fn answered(&mut self, index: usize, sent: f64, write: Option<u32>, answer: Answer, cx: &mut Context<Self>) {
        let Some(game) = self.live().cloned() else { return };
        if let Some(write) = write {
            let taken = matches!(answer, Answer::Taken);
            self.trainers.update(cx, |trainers, cx| trainers.answered(&game, index, write, sent, taken, cx));
        }
        if let Answer::Refused(failure) = answer {
            cx.emit(RunEvent::Refused { index, failure });
        }
    }
}
