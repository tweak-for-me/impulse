//! Which of the panel's views go out: made once per burst of changes, each sent only when it changed.

use std::{
    mem,
    ops::BitOr,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use client::{api::View, library::GameId, trainer::SheetId};
use gpui_kit::{App, Context, Subscription};
use model::EngineId;

use super::{Remote, State, listed_open, views};
use crate::{
    library::Library,
    run::{ReadLease, ReadingsChanged, RunId, Runs},
    trainer::Trainers,
};

/// Which views may have changed.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Dirty(u16);

impl Dirty {
    pub const LIBRARY: Self = Self(1);
    pub const TRAINER: Self = Self(2);
    pub const RUN: Self = Self(4);
    pub const VALUES: Self = Self(8);
    pub const LOCALE: Self = Self(16);
    pub const THEME: Self = Self(32);
    pub const MAP: Self = Self(64);
    /// The watches' own lists.
    pub const LISTS: Self = Self(128);
    pub const PLAYER: Self = Self(256);
    pub const COLLECTIONS: Self = Self(512);
    pub const ALL: Self = Self(1023);

    pub(super) fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Dirty {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// The last of each view sent.
#[derive(Default)]
pub struct Shown {
    theme: Option<View>,
    locale: Option<View>,
    library: Option<View>,
    trainer: Option<View>,
    collections: Option<View>,
    values: Option<View>,
    run: Option<View>,
    engines: Option<View>,
    owner: Option<Owner>,
    attempt: u32,
    pub(super) sheet: u32,
    /// When the live run started, in Unix seconds: made once, so the panel's clock never jitters.
    pub(super) since: Option<u64>,
    /// The game's values, read while a phone is there to show them.
    reading: Option<(ReadLease, Subscription)>,
}

#[derive(PartialEq)]
struct Owner {
    game: GameId,
    engine: Option<EngineId>,
    copy: Option<SheetId>,
    run: Option<RunId>,
    since: Option<Instant>,
}

impl Owner {
    fn current(library: &Library, trainers: &Trainers, runs: &Runs, cx: &App) -> Option<Self> {
        let game = listed_open(library)?;
        Some(Self {
            game: game.id.clone(),
            engine: game.engine.clone(),
            copy: trainers.sheet(&game.id).map(|s| s.id),
            run: runs.selected_id(&game.id, cx),
            since: runs.since(),
        })
    }
}

impl Shown {
    pub(super) fn matches(&self, sheet: u32, remote: &Remote, cx: &App) -> bool {
        let current = Owner::current(remote.library.read(cx), remote.trainers.read(cx), remote.runs.read(cx), cx);
        self.accepts(sheet, current)
    }

    fn accepts(&self, sheet: u32, current: Option<Owner>) -> bool {
        self.trainer.is_some() && self.sheet == sheet && current.is_some() && self.owner == current
    }

    pub(super) fn stopping(&self, handle: u32, remote: &Remote, cx: &App) -> Option<RunId> {
        self.run_at(handle).filter(|_| self.matches(self.sheet, remote, cx))
    }

    fn run_at(&self, handle: u32) -> Option<RunId> {
        self.owner.as_ref()?.run.filter(|_| handle == self.attempt)
    }

    /// The handle `stopping` takes, while there is a run to stop.
    pub(super) fn run_handle(&self) -> Option<u32> {
        self.owner.as_ref()?.run.map(|_| self.attempt)
    }

    pub(super) fn offers_font(&self, id: u32) -> bool {
        matches!(&self.theme, Some(View::Theme { fonts, .. }) if fonts.iter().any(|face| face.id == id))
    }

    /// Another sheet came: its view takes a new generation even if it looks the same, as an index may name another
    /// cheat now.
    pub(super) fn renew(&mut self) {
        self.trainer = None;
    }

    fn follow(&mut self, owner: Option<Owner>) {
        if self.owner != owner {
            self.attempt += 1;
            self.owner = owner;
            self.renew();
        }
    }

    /// The trainer's `view` under a new generation, if it is not the one shown.
    fn next_trainer(&mut self, mut view: View) -> Option<&View> {
        if self.trainer.as_ref() == Some(&view) {
            return None;
        }
        self.sheet += 1;
        if let View::Trainer { sheet, .. } = &mut view {
            *sheet = self.sheet;
        }
        Some(self.trainer.insert(view))
    }
}

impl Remote {
    /// Marks views to make again; a burst of changes makes them once, after the current update.
    pub(super) fn touch(&mut self, dirty: Dirty, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        let idle = on.dirty == Dirty::default();
        on.dirty = on.dirty | dirty;
        if idle {
            let remote = cx.weak_entity();
            cx.defer(move |cx| drop(remote.update(cx, |remote, cx| remote.publish(cx))));
        }
    }

    fn is_dirty(&self, dirty: Dirty) -> bool {
        matches!(&self.state, State::On(on) if on.dirty.has(dirty))
    }

    fn publish(&mut self, cx: &mut Context<Self>) {
        if self.is_dirty(Dirty::MAP | Dirty::LIBRARY) {
            self.publish_map(cx);
        }
        if self.is_dirty(Dirty::MAP | Dirty::LISTS) {
            self.publish_lists(cx);
        }
        if self.is_dirty(Dirty::PLAYER | Dirty::LISTS | Dirty::MAP | Dirty::RUN) {
            self.publish_player(cx);
        }
        let Self { state: State::On(on), handles, library, trainers, runs, .. } = self else { return };
        let (dirty, board, shown) = (mem::take(&mut on.dirty), &on.views, &mut on.shown);
        let send = |kept: &mut Option<View>, view: View| {
            if kept.as_ref() != Some(&view) {
                board.publish(&view);
                *kept = Some(view);
            }
        };
        if dirty.has(Dirty::THEME) {
            send(&mut shown.theme, views::theme(cx));
        }
        if dirty.has(Dirty::LOCALE) {
            send(&mut shown.locale, views::locale(cx));
        }
        if dirty.has(Dirty::LIBRARY) {
            send(&mut shown.library, views::games(handles, library, trainers, runs, cx));
        }
        if dirty.has(Dirty::TRAINER | Dirty::RUN) {
            shown.follow(Owner::current(library.read(cx), trainers.read(cx), runs.read(cx), cx));
            if let Some(view) = shown.next_trainer(views::trainer(shown.sheet, handles, library, trainers, cx)) {
                board.publish(view);
            }
            let game = library.read(cx).open_id().filter(|_| board.connected());
            let readout = game.and_then(|game| runs.read(cx).readout(game, cx)).cloned();
            shown.reading = readout.map(|readout| {
                let lease = readout.update(cx, |readout, cx| readout.lease(cx));
                (lease, cx.subscribe(&readout, |remote, _, _: &ReadingsChanged, cx| remote.touch(Dirty::VALUES, cx)))
            });
        }
        if dirty.has(Dirty::TRAINER | Dirty::RUN | Dirty::COLLECTIONS) {
            send(&mut shown.collections, views::collections(shown.sheet, library, trainers, cx));
        }
        if dirty.has(Dirty::TRAINER | Dirty::RUN | Dirty::VALUES) {
            send(&mut shown.values, views::values(shown.sheet, library, trainers, runs, cx));
        }
        if dirty.has(Dirty::TRAINER | Dirty::RUN) {
            shown.since = runs.read(cx).since().map(|live| shown.since.unwrap_or_else(|| unix(live)));
            let run = views::run(shown, handles, library.read(cx), runs.read(cx), cx);
            send(&mut shown.run, run);
            send(&mut shown.engines, views::engines(shown.sheet, handles, library.read(cx), runs.read(cx), cx));
        }
    }
}

fn unix(instant: Instant) -> u64 {
    let then = SystemTime::now().checked_sub(instant.elapsed()).unwrap_or(UNIX_EPOCH);
    then.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use client::api::Sheet;

    use super::*;

    fn owner_at(since: Instant, run: Option<u64>) -> Owner {
        Owner {
            game: GameId::parse(r"store:steam:1@c:\g").unwrap(),
            engine: EngineId::new("a"),
            copy: None,
            run: run.map(RunId::test),
            since: Some(since),
        }
    }

    /// The generation the trainer's view goes out under, if it goes out.
    fn sent(shown: &mut Shown, owner: Owner, trainer: Sheet) -> Option<u32> {
        shown.follow(Some(owner));
        match shown.next_trainer(View::Trainer { sheet: shown.sheet, game: Some(1), profile: None, trainer })? {
            View::Trainer { sheet, .. } => Some(*sheet),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_rejoin_invalidates_the_phone_even_before_the_next_publication() {
        let since = Instant::now();
        let owner = |run| owner_at(since, Some(run));
        let mut shown = Shown {
            trainer: Some(View::Trainer { sheet: 4, game: Some(1), profile: None, trainer: Sheet::None }),
            sheet: 4,
            owner: Some(owner(1)),
            ..Shown::default()
        };
        assert!(shown.accepts(4, Some(owner(1))));
        assert!(!shown.accepts(4, Some(owner(2))));
        assert!(!shown.accepts(3, Some(owner(1))));
        shown.renew();
        assert!(!shown.accepts(4, Some(owner(1))));
    }

    #[test]
    fn a_changed_sheet_retires_its_handle_but_not_its_attempts() {
        let since = Instant::now();
        let owner = || owner_at(since, Some(1));
        let mut shown = Shown::default();
        assert!(!shown.accepts(0, Some(owner())), "nothing went out yet");
        assert_eq!(sent(&mut shown, owner(), Sheet::Pending), Some(1));
        let run = shown.run_handle().unwrap();
        assert_eq!(sent(&mut shown, owner(), Sheet::Pending), None, "nothing changed");
        assert!(shown.accepts(1, Some(owner())));
        assert_eq!(sent(&mut shown, owner(), Sheet::None), Some(2));
        assert!(!shown.accepts(1, Some(owner())) && shown.accepts(2, Some(owner())));
        shown.renew();
        assert_eq!(sent(&mut shown, owner(), Sheet::None), Some(3), "another sheet that looks the same");
        assert!(!shown.accepts(2, Some(owner())) && shown.accepts(3, Some(owner())));
        assert!(!shown.accepts(3, None), "no game is open");
        assert_eq!((shown.run_handle(), shown.run_at(run)), (Some(run), Some(RunId::test(1))));
    }

    #[test]
    fn a_stale_attempts_handles_stay_refused_even_when_its_run_is_selected_again() {
        let since = Instant::now();
        let mut shown = Shown::default();
        sent(&mut shown, owner_at(since, Some(1)), Sheet::None);
        let (sheet, run) = (shown.sheet, shown.run_handle().unwrap());
        for selected in [Some(2), None, Some(1)] {
            let current = || owner_at(since, selected);
            assert!(sent(&mut shown, current(), Sheet::None).is_some(), "the same sheet takes a new generation");
            assert!(!shown.accepts(sheet, Some(current())) && shown.accepts(shown.sheet, Some(current())));
            assert_eq!(shown.run_at(run), None);
            assert_eq!(shown.run_handle(), selected.map(|_| shown.attempt));
            assert_eq!(shown.run_at(shown.attempt), selected.map(RunId::test));
        }
    }
}
