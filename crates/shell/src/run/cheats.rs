//! One ordered queue per attempt. Only that attempt may commit its answers.

use std::{collections::HashMap, sync::Arc};

use client::{
    library::GameId,
    profile::Active,
    trainer::{Sheet, SheetId, Step},
};
use futures::{
    StreamExt,
    channel::mpsc::{self, UnboundedSender},
};
use gpui_kit::{App, Context, Task};
use model::{Failure, Session};

use super::{Play, RunEvent, RunId, Runs};

type Read = Result<Vec<Option<f64>>, Failure>;

pub(super) struct Write {
    index: usize,
    value: Value,
    number: Option<u32>,
    /// Asked for by itself, not in a batch.
    alone: bool,
}

enum Value {
    Number(f64),
    Text(Arc<str>),
}

/// What waits for the trainer, one at a time.
pub(super) enum Job {
    Write(Write),
    /// The value `key` names is read first: nobody looks, so it is not known.
    Relative {
        index: usize,
        key: String,
        press: Relative,
    },
    /// The writes of a collection's switch are answered: what it came to.
    Switched(u32),
}

/// A press that goes by the value the game has.
#[derive(Clone, Copy)]
pub(super) enum Relative {
    Step(usize),
    Key(u64),
}

enum Answer {
    Taken,
    Refused(Failure),
    Dropped,
}

pub(super) fn writer(id: RunId, session: Arc<dyn Session>, cx: &mut Context<Runs>) -> (UnboundedSender<Job>, Task<()>) {
    let (writes, mut queued) = mpsc::unbounded::<Job>();
    let task = cx.spawn(async move |runs, cx| {
        while let Some(job) = queued.next().await {
            let write = match job {
                Job::Write(write) => write,
                Job::Relative { index, key, press } => {
                    let read = session.read(std::slice::from_ref(&key)).await;
                    if runs.update(cx, |runs, cx| runs.read_first(id, index, press, read, cx)).is_err() {
                        return;
                    }
                    continue;
                }
                Job::Switched(collection) => {
                    if runs.update(cx, |runs, cx| runs.switched(id, collection, cx)).is_err() {
                        return;
                    }
                    continue;
                }
            };
            // A parent may have failed or another write produced a report since enqueue.
            let Ok(Some((key, revision, sendable))) = runs.update(cx, |runs, cx| runs.destination(id, &write, cx)) else { return };
            let sent = match &write.value {
                _ if !sendable => None,
                Value::Number(number) => Some(session.set(&key, *number).await),
                Value::Text(text) => Some(session.write_text(&key, text).await),
            };
            let answer = match sent {
                None => Answer::Dropped,
                Some(Ok(())) => Answer::Taken,
                Some(Err(e)) => {
                    log::warn!("trainer refused {key}: {e:#}");
                    Answer::Refused(e)
                }
            };
            if runs.update(cx, |runs, cx| runs.answered(id, write, answer, Some((&key, revision)), cx)).is_err() {
                return;
            }
        }
    });
    (writes, task)
}

impl Runs {
    pub(super) fn live_sheet<'a>(&self, id: RunId, cx: &'a App) -> Option<&'a Sheet> {
        let slot = self.slot(id).filter(|slot| slot.live().is_some())?;
        self.trainers.read(cx).exact(slot.sheet)
    }

    pub fn set(&mut self, id: RunId, index: usize, value: f64, cx: &mut Context<Self>) {
        if self.write(id, index, value, true, cx).is_some() {
            cx.emit(RunEvent::Set(id, index, value));
        }
    }

    fn write(&mut self, id: RunId, index: usize, value: f64, alone: bool, cx: &mut Context<Self>) -> Option<()> {
        let sheet = self.live_sheet(id, cx)?;
        let (sheet, keyed) = (sheet.id, sheet.cheats().get(index)?.key.is_some());
        let number = self.trainers.update(cx, |trainers, cx| trainers.set(sheet, index, value, cx))?;
        let write = Write { index, value: Value::Number(value), number: Some(number), alone };
        if keyed {
            self.send(id, Job::Write(write));
        } else {
            self.answered(id, write, Answer::Taken, None, cx);
        }
        Some(())
    }

    pub fn write_text(&mut self, id: RunId, index: usize, text: Arc<str>, cx: &mut Context<Self>) {
        let Some(sheet) = self.live_sheet(id, cx) else { return };
        if sheet.cheats().get(index).is_some_and(|c| c.kind == model::Kind::Text && c.key.is_some()) && sheet.ready(index) {
            self.send(id, Job::Write(Write { index, value: Value::Text(text), number: None, alone: true }));
        }
    }

    pub fn value_key(&mut self, id: RunId, index: usize, key: u64, cx: &mut Context<Self>) {
        self.relative(id, index, Relative::Key(key), cx);
    }

    pub fn step(&mut self, id: RunId, index: usize, slot: usize, cx: &mut Context<Self>) {
        self.relative(id, index, Relative::Step(slot), cx);
    }

    fn relative(&mut self, id: RunId, index: usize, press: Relative, cx: &mut Context<Self>) {
        let unread = self.trainer(id).and_then(|trainer| trainer.readout.as_ref()?.read(cx).unread(index).cloned());
        match unread {
            // After the writes before it: one may be of this value.
            Some(key) => self.send(id, Job::Relative { index, key, press }),
            None => self.pressed(id, index, press, self.report(id, index, cx), cx),
        }
    }

    fn read_first(&mut self, id: RunId, index: usize, press: Relative, read: Read, cx: &mut Context<Self>) {
        let Some(readout) = self.trainer(id).and_then(|trainer| trainer.readout.clone()) else { return };
        match readout.update(cx, |readout, _| readout.read_once(read)) {
            Ok(value) => self.pressed(id, index, press, value, cx),
            // A step from a value nobody knows would put a wrong one in the game.
            Err(e) if matches!(press, Relative::Step(_)) => log::debug!("a step dropped, its value unread: {e}"),
            Err(_) => self.pressed(id, index, press, None, cx),
        }
    }

    fn pressed(&mut self, id: RunId, index: usize, press: Relative, report: Option<f64>, cx: &mut Context<Self>) {
        let Some(sheet) = self.live_sheet(id, cx) else { return };
        let next = match press {
            Relative::Key(key) => sheet.value_key(index, key, report).map(Step::Set),
            Relative::Step(slot) => sheet.step(index, slot, report),
        };
        match next {
            Some(Step::Press) => self.press(id, index, cx),
            Some(Step::Set(next)) => self.set(id, index, next, cx),
            Some(Step::Stay(value)) if sheet.ready(index) => cx.emit(RunEvent::Set(id, index, value)),
            Some(Step::Stay(_)) | None => {}
        }
    }

    pub fn press(&mut self, id: RunId, index: usize, cx: &mut Context<Self>) {
        let Some(sheet) = self.live_sheet(id, cx) else { return };
        let Some(cheat) = sheet.cheats().get(index).filter(|c| c.kind == model::Kind::Button) else { return };
        if sheet.ready(index) {
            if cheat.key.is_some() {
                let value = Value::Number(cheat.args.pressed);
                self.send(id, Job::Write(Write { index, value, number: None, alone: true }));
            }
            cx.emit(RunEvent::Pressed(id, index));
        }
    }

    pub fn reset(&mut self, game: &GameId, cx: &mut Context<Self>) {
        let Some(id) = self.live_id(game, cx) else {
            if self.selected_id(game, cx).is_none() {
                self.trainers.update(cx, |trainers, cx| trainers.forget_kept(game, cx));
            }
            return;
        };
        let Some(sheet) = self.live_sheet(id, cx) else { return };
        let writes = sheet.changes(&sheet.rest(&sheet.live_values()));
        self.switch(id, sheet.id, (None, writes), cx);
    }

    /// Turns the collection on in the game's run, in place of the one that is on; that one is turned off.
    pub fn toggle_collection(&mut self, game: &GameId, collection: u32, cx: &mut Context<Self>) {
        if let Some(id) = self.live_id(game, cx) {
            self.flip_collection(id, collection, cx);
        }
    }

    /// `toggle_collection`, in the run a hotkey was bound for. One that would set nothing is not turned on.
    pub fn flip_collection(&mut self, id: RunId, collection: u32, cx: &mut Context<Self>) {
        let Some(sheet) = self.live_sheet(id, cx) else { return };
        let on = sheet.activated().is_some_and(|active| active.collection == collection);
        let to = self.trainers.read(cx).profiles().trainer(&sheet.trainer).collection(collection).filter(|to| sheet.applies(to));
        if on || to.is_some() {
            self.switch(id, sheet.id, sheet.switched(to.filter(|_| !on)), cx);
            self.send(id, Job::Switched(collection));
        }
    }

    fn switched(&mut self, id: RunId, collection: u32, cx: &mut Context<Self>) {
        let Some(sheet) = self.live_sheet(id, cx) else { return };
        let Some(of) = self.trainers.read(cx).profiles().trainer(&sheet.trainer).collection(collection) else { return };
        let on = sheet.activated().is_some_and(|active| active.collection == collection);
        let mods = || (0..).zip(sheet.cheats()).filter(|&(at, cheat)| of.has(&cheat.id) && sheet.is_live(at)).count();
        cx.emit(RunEvent::Collection { name: of.name.as_str().into(), on: on.then(mods) });
    }

    pub(super) fn switch(
        &mut self,
        id: RunId,
        sheet: SheetId,
        (active, writes): (Option<Active>, Vec<(usize, f64)>),
        cx: &mut Context<Self>,
    ) {
        for (index, value) in writes {
            self.write(id, index, value, false, cx);
        }
        self.trainers.update(cx, |trainers, cx| trainers.own(sheet, active, cx));
    }

    fn send(&self, id: RunId, job: Job) {
        if let Some(trainer) = self.trainer(id) {
            let _ = trainer.writes.unbounded_send(job);
        }
    }

    fn destination(&self, id: RunId, write: &Write, cx: &App) -> Option<(String, u64, bool)> {
        let sheet = self.live_sheet(id, cx)?;
        let key = sheet.cheats()[write.index].key.clone()?;
        let revision = self.trainer(id)?.readout.as_ref().map_or(0, |r| r.read(cx).revision(&key));
        let sendable = match &write.value {
            Value::Number(value) => sheet.sendable(write.index, *value),
            Value::Text(_) => sheet.takes_text(write.index),
        };
        Some((key, revision, sendable))
    }

    fn answered(&mut self, id: RunId, write: Write, answer: Answer, target: Option<(&str, u64)>, cx: &mut Context<Self>) {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.id == id) else { return };
        let Play::Live(trainer) = &mut slot.play else { return };
        let taken = matches!(answer, Answer::Taken);
        let Write { index, value, number, alone } = write;
        match (number, value) {
            (Some(number), Value::Number(sent)) => {
                self.trainers.update(cx, |trainers, cx| trainers.answered(slot.sheet, index, number, sent, taken, cx));
            }
            (_, Value::Text(text)) if taken => cx.emit(RunEvent::Written(id, index, text)),
            _ => {}
        }
        // An older write's answer says nothing of the one asked for since.
        let newest = number.is_none() || self.trainers.read(cx).exact(slot.sheet).is_some_and(|sheet| !sheet.answering(index));
        if alone && newest && !taken {
            cx.emit(RunEvent::Refused(id, index));
        }
        if let (Some(readout), Some((key, revision))) = (&trainer.readout, target) {
            readout.update(cx, |readout, cx| readout.verdict(key, revision, taken, cx));
        }
        let changed = match answer {
            Answer::Taken => trainer.refused.remove(&index).is_some(),
            Answer::Refused(failure) => {
                trainer.refused.insert(index, failure);
                true
            }
            Answer::Dropped => false,
        };
        if changed {
            cx.emit(RunEvent::Refusals { run: id, rejected: !taken });
            cx.notify();
        }
    }

    pub fn refusal(&self, game: &GameId, index: usize, cx: &App) -> Option<&Failure> {
        self.refusals(game, cx)?.get(&index)
    }

    pub fn refusals(&self, game: &GameId, cx: &App) -> Option<&HashMap<usize, Failure>> {
        let refused = &self.selected(game, cx)?.live()?.refused;
        (!refused.is_empty()).then_some(refused)
    }
}
