//! One game process, with independent trainer attempts and cleanup per engine.

mod cheats;
mod events;
mod readout;
mod session;
mod start;
mod tracker;
mod view;

use std::{sync::Arc, time::Instant};

use client::{
    engines::{self, Engines},
    library::{self, Game, GameId, Holds},
    run::Stage,
    trainer::{Sheet, SheetId},
};
use gpui_kit::{App, Context, Entity, EventEmitter, Task};
use model::{EngineId, Failure, Process, Ref, Rival, Session};
pub use readout::{ReadLease, ReadingsChanged, Readout};
use session::{Playing, TrainerSession};
pub use start::{Blocked, Elevation, Hosted, Pending, process_items};
use start::{Programs, Resume, Seen};
pub use tracker::{Fix, Lease, Tracked, Tracker};
use view::Clock;
pub use view::{Ask, AskClosed, busy, ended_callout, run_button, run_note, session_panel};

use crate::{
    library::{Library, LibraryEvent},
    trainer::{Hold, TrainerEvent, Trainers},
};

pub enum GameEvent {
    Live,
    Left,
}

/// A restart of the very same sheet still has a different address.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RunId(u64);

#[cfg(test)]
impl RunId {
    pub(crate) fn test(id: u64) -> Self {
        Self(id)
    }
}

pub enum RunEvent {
    Starting,
    Failed,
    Live,
    Stopping,
    Ended,
    Pressed(RunId, usize),
    Written(RunId, usize, Arc<str>),
    /// A mod asked for by itself, not in a batch, is at this value now: also when it was there already.
    Set(RunId, usize, f64),
    /// The newest write of a mod asked for by itself did not reach the game.
    Refused(RunId, usize),
    /// A collection came on with this many of its mods on, or went off.
    Collection {
        name: Arc<str>,
        on: Option<usize>,
    },
    Seen,
    Refusals {
        run: RunId,
        rejected: bool,
    },
}

impl RunEvent {
    pub fn changes_state(&self) -> bool {
        matches!(self, Self::Starting | Self::Failed | Self::Live | Self::Stopping | Self::Ended)
    }
}

/// The capabilities the map follows, independent of the visible trainer.
#[derive(Clone)]
pub struct Run {
    pub session: Arc<dyn Session>,
    pub tracker: Option<Entity<Tracker>>,
    pub teleport: bool,
}

pub struct LiveRun<'a> {
    pub id: RunId,
    pub sheet: SheetId,
    pub engine: &'a EngineId,
    pub run: &'a Run,
}

pub enum State<'a> {
    Idle,
    Starting(Stage),
    Live,
    Stopping,
    Failed(&'a Failure),
}

enum Play {
    Busy { stage: Stage, rival: Option<Rival> },
    Live(TrainerSession),
    Stopping,
}

struct Slot {
    id: RunId,
    game: GameId,
    engine: EngineId,
    sheet: SheetId,
    play: Play,
    /// The start, then the stop: a cancelled attach goes on under `Stopping`.
    _task: Task<()>,
    // All three guards outlive the writer and the asynchronous stop.
    _hold: Hold,
    _engines: engines::Held,
    held: library::Hold,
}

impl Slot {
    fn live(&self) -> Option<&TrainerSession> {
        match &self.play {
            Play::Live(trainer) => Some(trainer),
            _ => None,
        }
    }
}

struct Failed {
    game: GameId,
    // A refresh replaces the sheet, not the trainer whose mods may still be on.
    trainer: Option<Ref>,
    error: Failure,
    may_remain: bool,
}

pub struct Runs {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    engines: Arc<Engines>,
    holds: Holds,
    playing: Option<Playing>,
    slots: Vec<Slot>,
    failures: Vec<Failed>,
    starts: u64,
    warned: bool,
    resume: Option<Resume>,
    restart: fn(&GameId) -> anyhow::Result<bool>,
    handing_over: bool,
    hosted: Vec<GameId>,
    seen: Option<Seen>,
    programs: Programs,
}

impl EventEmitter<GameEvent> for Runs {}
impl EventEmitter<RunEvent> for Runs {}

impl Runs {
    pub fn new(
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        engines: Arc<Engines>,
        resume: Option<Pending>,
        restart: fn(&GameId) -> anyhow::Result<bool>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&library, |runs, library, event: &LibraryEvent, cx| {
            if matches!(event, LibraryEvent::Listed) && runs.game().is_some_and(|game| library.read(cx).game(game).is_none()) {
                runs.stop_all(cx);
            }
            if matches!(event, LibraryEvent::Opened) {
                runs.programs.open = None;
            }
            runs.follow_seen(cx);
        })
        .detach();
        cx.subscribe(&trainers, |runs, _, event: &TrainerEvent, cx| {
            if matches!(event, TrainerEvent::Installed(_) | TrainerEvent::Changed(_)) {
                runs.follow_seen(cx);
            }
        })
        .detach();
        cx.on_app_quit(|runs, cx| {
            runs.close(cx);
            async {}
        })
        .detach();
        cx.on_release(|runs, cx| runs.close(cx)).detach();
        let holds = library.read(cx).holds().clone();
        let mut runs = Self {
            library,
            trainers,
            engines,
            holds,
            playing: None,
            slots: Vec::new(),
            failures: Vec::new(),
            starts: 0,
            warned: false,
            resume: None,
            restart,
            handing_over: false,
            hosted: Vec::new(),
            seen: None,
            programs: Programs::default(),
        };
        if let Some(game) = resume {
            runs.resume(game, cx);
        }
        runs
    }

    pub fn live_game(&self) -> Option<&GameId> {
        self.playing.as_ref().map(|game| &game.id)
    }

    pub fn live_record(&self, cx: &App) -> Option<Ref> {
        self.library.read(cx).game(self.live_game()?)?.record_id().cloned()
    }

    /// The live game's install, as its run started with it.
    pub fn live_install(&self) -> Option<&model::Install> {
        self.playing.as_ref().map(|game| &game.session.install)
    }

    pub fn live_slots(&self) -> impl Iterator<Item = LiveRun<'_>> {
        self.slots.iter().filter_map(|slot| Some(LiveRun { id: slot.id, sheet: slot.sheet, engine: &slot.engine, run: &slot.live()?.run }))
    }

    pub fn live_sheets<'a>(&self, cx: &'a App) -> impl Iterator<Item = (RunId, &'a Sheet)> {
        let trainers = self.trainers.read(cx);
        self.live_slots().filter_map(move |slot| Some((slot.id, trainers.exact(slot.sheet)?)))
    }

    pub fn live_on(&self, game: &GameId, engine: &EngineId) -> bool {
        self.live_game() == Some(game) && self.live_slots().any(|slot| slot.engine == engine)
    }

    pub fn live_run(&self) -> Option<(&GameId, &Run)> {
        let game = self.playing.as_ref()?;
        Some((&game.id, &self.trainer(game.map)?.run))
    }

    fn slot(&self, id: RunId) -> Option<&Slot> {
        self.slots.iter().find(|slot| slot.id == id)
    }

    fn slot_mut(&mut self, id: RunId) -> Option<&mut Slot> {
        self.slots.iter_mut().find(|slot| slot.id == id)
    }

    fn trainer(&self, id: RunId) -> Option<&TrainerSession> {
        self.slot(id)?.live()
    }

    fn selected(&self, game: &GameId, cx: &App) -> Option<&Slot> {
        let sheet = self.trainers.read(cx).sheet(game)?.id;
        self.slots.iter().find(|slot| slot.sheet == sheet)
    }

    pub fn selected_id(&self, game: &GameId, cx: &App) -> Option<RunId> {
        Some(self.selected(game, cx)?.id)
    }

    pub fn live_id(&self, game: &GameId, cx: &App) -> Option<RunId> {
        Some(self.selected(game, cx).filter(|slot| slot.live().is_some())?.id)
    }

    pub fn is_live(&self, game: &GameId, cx: &App) -> bool {
        self.live_id(game, cx).is_some()
    }

    pub fn pid(&self) -> Option<u32> {
        self.process().map(|process| process.pid)
    }

    pub fn process(&self) -> Option<&Process> {
        self.playing.as_ref().map(|game| &game.session.process)
    }

    pub fn since(&self) -> Option<Instant> {
        self.playing.as_ref().map(|game| game.session.since)
    }

    fn clock(&self) -> Option<&Entity<Clock>> {
        self.playing.as_ref().map(|game| &game.clock)
    }

    pub fn is_active(&self) -> bool {
        self.handing_over || !self.slots.is_empty()
    }

    pub fn is_stopping(&self) -> bool {
        self.slots.iter().any(|slot| matches!(slot.play, Play::Stopping))
    }

    pub fn waiting(&self) -> Option<&GameId> {
        self.slots.iter().find(|slot| matches!(slot.play, Play::Busy { .. })).map(|slot| &slot.game)
    }

    pub fn game(&self) -> Option<&GameId> {
        self.slots.first().map(|slot| &slot.game)
    }

    pub fn holds(&self, game: &GameId) -> bool {
        self.game() == Some(game)
    }

    pub fn can_start(&self, game: &Game, cx: &App) -> bool {
        self.blocked(game, cx).is_none()
    }

    pub fn needs_warning(&self) -> bool {
        self.playing.is_some() && !self.warned
    }

    pub fn acknowledge(&mut self) {
        self.warned = true;
    }

    fn failure(&self, game: &GameId, cx: &App) -> Option<&Failed> {
        let trainer = self.library.read(cx).game(game)?.stamp.trainer.as_ref();
        self.failures.iter().find(|failed| failed.game == *game && failed.trainer.as_ref() == trainer)
    }

    pub fn ended_by_itself(&self, game: &GameId, cx: &App) -> Option<&Failure> {
        self.failure(game, cx).filter(|failed| failed.may_remain).map(|failed| &failed.error)
    }

    pub fn state(&self, game: &GameId, cx: &App) -> State<'_> {
        match self.selected(game, cx).map(|slot| &slot.play) {
            Some(Play::Busy { stage, .. }) => State::Starting(*stage),
            Some(Play::Live(_)) => State::Live,
            Some(Play::Stopping) => State::Stopping,
            None => self.failure(game, cx).map_or(State::Idle, |failed| State::Failed(&failed.error)),
        }
    }
}
