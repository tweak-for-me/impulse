//! Game accounting spans the first successful attach through the last trainer's departure, or the whole play of a game begun
//! with no trainer.

use std::{collections::HashMap, sync::Arc};

use client::{
    library::GameId,
    run::{GameSession, Stage},
    trainer::SheetId,
};
use futures::{FutureExt, channel::mpsc::UnboundedSender};
use gpui_kit::{App, AppContext as _, Context, Entity, Task};
use model::{Failure, FailureKind, Live, Session};

use super::{Attached, Clock, Failed, GameEvent, Play, Readout, RunEvent, RunFact, RunId, Runs, Tracker, cheats, events, start::Alone};

pub(super) struct Playing {
    pub id: GameId,
    pub session: GameSession,
    pub clock: Entity<Clock>,
    pub eye: Entity<Tracker>,
    pub fitted: Option<Entity<Tracker>>,
    /// The trainer the map follows.
    pub map: Option<RunId>,
    /// `None`: it ends with its last trainer.
    pub alone: Option<Alone>,
}

pub(super) struct TrainerSession {
    pub attached: Attached,
    pub writes: UnboundedSender<cheats::Job>,
    pub refused: HashMap<usize, Failure>,
    pub readout: Option<Entity<Readout>>,
    _writer: Task<()>,
    _events: Task<()>,
}

fn map_source(current: Option<RunId>, live: impl Iterator<Item = (RunId, bool)>) -> Option<RunId> {
    live.min_by_key(|&(id, tracker)| (!tracker, Some(id) != current)).map(|(id, _)| id)
}

impl Play {
    /// A started attach may already have applied mods. Keep its reservation through the reply and Stop.
    fn cancel_start(&mut self) -> bool {
        match self {
            Self::Busy { stage: Stage::Attaching, .. } => {
                *self = Self::Stopping;
                true
            }
            Self::Busy { .. } => false,
            _ => true,
        }
    }
}

impl Runs {
    pub(super) fn attached(&mut self, id: RunId, outcome: Result<(Option<GameSession>, Live), Failure>, cx: &mut Context<Self>) {
        let Some(slot) = self.slot(id) else { return };
        if matches!(slot.play, Play::Stopping) {
            match outcome {
                Ok((game, live)) => self.cleanup(id, live.session.into(), game.as_ref(), cx),
                Err(error) if error.kind == FailureKind::Cleanup => self.stopped(id, Err(error), cx),
                Err(_) => self.stopped(id, Ok(()), cx),
            }
            return;
        }
        let (session, live) = match outcome {
            Ok(attached) => attached,
            Err(error) => return self.failed(id, error, cx),
        };
        let (game, sheet) = (slot.game.clone(), slot.sheet);
        let first = session.is_some();
        if session.as_ref().or_else(|| self.playing.as_ref().map(|game| &game.session)).is_none_or(GameSession::has_exited) {
            return self.failed(id, Failure::new(FailureKind::GameExited), cx);
        }
        if let Some(session) = session {
            self.enter(game.clone(), session, Some(id), None, cx);
        }
        log::info!("trainer is live in {game}");
        let trainer = self.trainer_session(id, sheet, live, cx);
        self.slot_mut(id).unwrap().play = Play::Live(trainer);
        self.follow_map();
        let kept = self.trainers.update(cx, |trainers, cx| {
            trainers.reset(sheet, cx);
            Some((trainers.active_kept(sheet), trainers.saved_mods(sheet)?))
        });
        if let Some(kept) = kept {
            self.switch(id, sheet, kept, cx);
        }
        if first {
            cx.emit(GameEvent::Live);
        }
        cx.emit(RunEvent::Live);
        cx.emit(RunFact::Live { run: id, game });
        cx.notify();
    }

    pub(super) fn enter(&mut self, id: GameId, session: GameSession, map: Option<RunId>, alone: Option<Alone>, cx: &mut Context<Self>) {
        self.trainers.update(cx, |trainers, cx| trainers.game_opened(&id, cx));
        let (clock, eye) = (cx.new(|_| Clock::new(session.since)), cx.new(|_| Tracker::eye()));
        self.playing = Some(Playing { id, session, clock, eye, fitted: None, map, alone });
    }

    /// Whether the camera tells the player's place in the trainer's coordinates (`MapRun::fitted`).
    pub fn set_fitted(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(game) = self.playing.as_mut().filter(|game| game.fitted.is_some() != on) else { return };
        game.fitted = on.then(|| cx.new(|_| Tracker::eye()));
        cx.emit(RunEvent::Located);
        cx.notify();
    }

    fn trainer_session(&self, id: RunId, sheet: SheetId, live: Live, cx: &mut Context<Self>) -> TrainerSession {
        let session: Arc<dyn Session> = Arc::from(live.session);
        let (writes, writer) = cheats::writer(id, session.clone(), cx);
        let sheet = self.trainers.read(cx).exact(sheet).expect("held until cleanup");
        let (location, teleport) = (sheet.location, sheet.teleport);
        let readout = Readout::of(sheet, session.clone()).map(|readout| cx.new(|_| readout));
        let reports = readout.as_ref().map(Entity::downgrade);
        let exited = self.playing.as_ref().unwrap().session.exited();
        let watcher = cx.spawn(async move |runs, cx| {
            let end = events::watch(live.events, exited, |key, value| {
                if let Some(readout) = &reports {
                    readout.update(cx, |readout, cx| readout.reported(key, value, cx)).ok();
                }
            })
            .await;
            runs.update(cx, |runs, cx| runs.ended(id, end, cx)).ok();
        });
        let tracker = location.then(|| cx.new(|_| Tracker::new(session.clone())));
        let attached = Attached { session, tracker, teleport };
        TrainerSession { attached, writes, refused: HashMap::new(), readout, _writer: writer, _events: watcher }
    }

    fn follow_map(&mut self) {
        let Some(game) = &mut self.playing else { return };
        let live = self.slots.iter().filter_map(|slot| Some((slot.id, slot.live()?.attached.tracker.is_some())));
        game.map = map_source(game.map, live);
    }

    fn save(&self, sheet: SheetId, cx: &mut App) {
        self.trainers.update(cx, |trainers, cx| {
            trainers.trainer_closed(sheet, cx);
            trainers.reset(sheet, cx);
        });
    }

    fn ended(&mut self, id: RunId, failure: Option<Failure>, cx: &mut Context<Self>) {
        let Some(slot) = self.slot(id).filter(|slot| slot.live().is_some()) else { return };
        let may_remain = failure.is_some() && self.playing.as_ref().is_some_and(|game| !game.session.has_exited());
        let fact = RunFact::Ended { run: id, game: slot.game.clone(), failed: failure.is_some() };
        self.save(slot.sheet, cx);
        self.remove(id, failure, may_remain);
        self.departed(cx);
        self.changed(RunEvent::Ended, cx);
        cx.emit(fact);
    }

    pub fn stop(&mut self, id: RunId, cx: &mut Context<Self>) {
        let Some(slot) = self.slot_mut(id) else { return };
        match &slot.play {
            Play::Stopping => return,
            Play::Busy { .. } => {
                if !slot.play.cancel_start() {
                    self.remove(id, None, false);
                    return self.changed(RunEvent::Ended, cx);
                }
            }
            Play::Live(trainer) => {
                let (session, sheet, game) = (trainer.attached.session.clone(), slot.sheet, slot.game.clone());
                self.save(sheet, cx);
                self.cleanup(id, session, None, cx);
                // One that ends by itself leaves the play going.
                if self.live_slots().next().is_none()
                    && let Some(game) = &mut self.playing
                {
                    game.alone = None;
                }
                self.departed(cx);
                cx.emit(RunFact::Ended { run: id, game, failed: false });
            }
        }
        self.changed(RunEvent::Stopping, cx);
    }

    fn cleanup(&mut self, id: RunId, session: Arc<dyn Session>, first: Option<&GameSession>, cx: &mut Context<Self>) {
        let exited = first.or_else(|| self.playing.as_ref().map(|game| &game.session)).map(GameSession::exited);
        let stop = cx.spawn(async move |runs, cx| {
            let cleanup = cx.background_spawn(async move { session.stop().await });
            let done = events::stop(cleanup, || exited.is_some_and(|exit| exit.now_or_never().is_some())).await;
            runs.update(cx, |runs, cx| runs.stopped(id, done, cx)).ok();
        });
        let slot = self.slot_mut(id).unwrap();
        (slot.play, slot._task) = (Play::Stopping, stop);
    }

    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        self.resume = None;
        self.failures.clear();
        let alone = self.playing.as_mut().is_some_and(|game| game.alone.take().is_some()) | self.opening.take().is_some();
        let ids: Vec<_> = self.slots.iter().map(|slot| slot.id).collect();
        for id in ids {
            self.stop(id, cx);
        }
        // Else its last trainer has ended it.
        if alone {
            if self.playing.is_some() {
                self.departed(cx);
            }
            self.changed(RunEvent::Ended, cx);
        }
    }

    fn stopped(&mut self, id: RunId, done: Result<(), Failure>, cx: &mut Context<Self>) {
        if !matches!(self.slot(id).map(|slot| &slot.play), Some(Play::Stopping)) {
            return;
        }
        let failure = done.err().map(|e| Failure { detail: e.detail, ..Failure::new(FailureKind::Cleanup) });
        self.remove(id, failure, false);
        self.changed(RunEvent::Ended, cx);
    }

    pub(super) fn failed(&mut self, id: RunId, error: Failure, cx: &mut Context<Self>) {
        self.remove(id, Some(error), false);
        self.changed(RunEvent::Failed, cx);
    }

    pub(super) fn remove(&mut self, id: RunId, failure: Option<Failure>, may_remain: bool) {
        let Some(at) = self.slots.iter().position(|slot| slot.id == id) else { return };
        let slot = self.slots.remove(at);
        if let Some(error) = failure {
            log::warn!("trainer ended: {error}");
            self.failures.push(Failed { game: slot.game, trainer: slot.held.trainer().cloned(), error, may_remain });
        }
    }

    pub(super) fn changed(&mut self, event: RunEvent, cx: &mut Context<Self>) {
        cx.emit(event);
        self.programs.open = None;
        self.follow_seen(cx);
        cx.notify();
    }

    /// The game is left with its last trainer, or once it exits when it is played with none.
    pub(super) fn departed(&mut self, cx: &mut Context<Self>) {
        let goes_on = self.playing.as_ref().is_some_and(|game| game.alone.is_some() && !game.session.has_exited());
        if goes_on || self.live_slots().next().is_some() {
            return self.follow_map();
        }
        // A pending join must not turn into a new first start.
        self.slots.retain_mut(|slot| slot.play.cancel_start());
        self.close(cx);
        self.playing = None;
        cx.emit(GameEvent::Left);
    }

    pub(super) fn close(&mut self, cx: &mut App) {
        let Some(game) = &mut self.playing else { return };
        let Some(secs) = game.session.close() else { return };
        self.trainers.update(cx, |trainers, cx| {
            for slot in self.slots.iter().filter(|slot| slot.live().is_some()) {
                trainers.trainer_closed(slot.sheet, cx);
            }
            trainers.game_closed(&game.id, secs, cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_releases_waiters_but_keeps_an_attach_reserved_for_cleanup() {
        let busy = |stage| Play::Busy { stage, rival: None };
        let mut slots = vec![busy(Stage::Preparing), busy(Stage::WaitingForGame), busy(Stage::Attaching)];
        slots.retain_mut(Play::cancel_start);
        assert!(matches!(slots.as_slice(), [Play::Stopping]));
        slots.retain_mut(Play::cancel_start);
        assert_eq!(slots.len(), 1);
    }

    #[test]
    fn the_map_follows_a_capable_attempt_until_it_leaves() {
        let (a, b, c) = (RunId(1), RunId(2), RunId(3));
        assert_eq!(map_source(Some(a), [(a, false), (b, true)].into_iter()), Some(b));
        assert_eq!(map_source(Some(b), [(a, true), (b, true), (c, true)].into_iter()), Some(b));
        assert_eq!(map_source(Some(b), [(a, false), (c, true)].into_iter()), Some(c));
        assert_eq!(map_source(Some(c), [(a, false)].into_iter()), Some(a));
        assert_eq!(map_source(None, [(a, false), (b, true)].into_iter()), Some(b), "the first to join a play with none");
        assert_eq!(map_source(Some(a), std::iter::empty()), None);
    }
}
