//! Where the player is: the run's tracker asked while a screen is open, its fixes and its losses.

use std::{mem, sync::Arc};

use client::map::own::OwnMaps;
use gpui_kit::{App, Context, Entity};
use model::{Camera, Point};

use super::{Board, BoardEvent, MapChange};
use crate::run::{Fix, MapRun, Tracked, Tracker, Turned};

impl Board {
    /// Where the player is, or was last.
    pub fn player(&self) -> Option<[f64; 3]> {
        self.player.map(|fix| fix.position)
    }

    /// The view should show where the player is on a map the user ties.
    pub(in crate::map) fn bring_player(&self, cx: &mut Context<Self>) {
        if let Some((camera, frame)) = self.ties(cx).zip(self.map.ready().and_then(|map| map.frame.as_ref())) {
            cx.emit(BoardEvent::Bring { to: frame.to_map(camera.at.map(f64::from)), close: false });
        }
    }

    /// Where the player is, while the tracker places them now.
    pub fn fix(&self) -> Option<Fix> {
        self.player.filter(|_| self.fixed)
    }

    /// The displayed position including height, for elevation labels.
    pub fn standing(&self) -> Option<[f64; 3]> {
        self.fix().filter(|fix| fix.height).map(|fix| fix.position)
    }

    /// Whether it is another one.
    pub fn set_run(&mut self, run: Option<MapRun>, cx: &mut Context<Self>) -> bool {
        let before = self.abilities();
        // An event of no concern asks again for the run followed: no new lease, no pending move dropped.
        if self.run == run {
            return false;
        }
        // Moves made for the session before are dropped (`teleport`'s `valid`).
        self.run_id = Arc::new(*self.run_id + 1);
        (self.player, self.fixed) = (None, false);
        cx.emit(MapChange::Player);
        self.run = run;
        self.abilities_changed(before, cx);
        self.watch(cx);
        cx.notify();
        true
    }

    pub(in crate::map) fn run_id(&self) -> Option<u32> {
        self.run.as_ref().map(|_| *self.run_id)
    }

    /// Who tells where the player is on the map shown.
    pub fn tracker(&self) -> Option<&Entity<Tracker>> {
        self.run.as_ref()?.tracker(self.map.ready()?)
    }

    pub(super) fn watch(&mut self, cx: &mut Context<Self>) {
        let frame = self.map.ready().and_then(|map| map.frame.clone());
        self._fixes = None;
        let Some(tracker) = self.tracker().filter(|_| self.map.ready().is_some_and(|map| map.finds_player())).cloned() else {
            self.lost(cx);
            return;
        };
        if self.told_by.replace(tracker.entity_id()) != Some(tracker.entity_id()) {
            self.player = None;
        }
        let Some(frame) = frame else {
            self.lost(cx);
            // Closed too: the camera is found in the game, by those who play.
            let lease = tracker.update(cx, |tracker, cx| tracker.lease(self.every, None, false, cx));
            self._fixes = Some((lease, vec![cx.subscribe(&tracker, Self::begin)]));
            return;
        };
        let open = self.open && self.seen;
        let secondary = self.presenting && !open;
        let every = if secondary { super::LIVE_EVERY } else { self.every };
        let lease = (open || secondary).then(|| tracker.update(cx, |tracker, cx| tracker.lease(every, Some(&frame), secondary, cx)));
        // A dormant tracker's last known height is not a current fix on a newly opened phone.
        let source = tracker.read(cx);
        match source.on(&frame).filter(|_| !secondary && source.uses(&frame)) {
            Some(fix) => self.fixed(fix, cx),
            None => self.lost(cx),
        }
        let Some(lease) = lease else { return };
        let on = frame.clone();
        let turns = cx.subscribe(&tracker, move |board, source, _: &Turned, cx| {
            if let Some(player) = board.player.as_mut().filter(|_| board.fixed) {
                player.bearing = source.read(cx).bearing(&on);
                cx.emit(BoardEvent::Turned);
            }
        });
        let fixes = cx.subscribe(&tracker, move |board, source, _: &Tracked, cx| match source.read(cx).on(&frame) {
            Some(placed) => board.fixed(placed, cx),
            None => board.lost(cx),
        });
        self._fixes = Some((lease, vec![fixes, turns]));
    }

    /// The map lies nowhere in the game until the camera is found.
    pub fn awaits_camera(&self) -> bool {
        self.map.ready().is_some_and(|map| map.finds_player() && map.frame.is_none())
    }

    /// Only the user can say where on the map they stand.
    pub fn asks_place(&self) -> bool {
        self.map.ready().is_some_and(|map| map.untied() || map.tied_to.is_some() && map.frame.is_none())
    }

    /// The game's camera, on a map the user ties to the game by it.
    pub fn ties(&self, cx: &App) -> Option<Camera> {
        self.map.ready()?.tied_to.as_ref()?;
        self.run.as_ref()?.eye.read(cx).camera()
    }

    /// The player stands `at` this point: the map is tied by one more place.
    pub fn stand(&self, at: Point, cx: &mut Context<Self>) {
        if let (Some(map), Some(camera)) = (self.id.clone(), self.ties(cx)) {
            cx.emit(BoardEvent::Stood { map, camera, at });
        }
    }

    /// The camera is found: a map of the user's own lies around it from now on, one they tie waits for their word.
    fn begin(&mut self, tracker: Entity<Tracker>, _: &Tracked, cx: &mut Context<Self>) {
        match (self.id.clone(), tracker.read(cx).camera()) {
            (Some(map), Some(camera)) if OwnMaps::holds(&map) => cx.emit(BoardEvent::Begun { map, camera }),
            _ => cx.emit(BoardEvent::Sighted),
        }
    }

    fn lost(&mut self, cx: &mut Context<Self>) {
        if mem::take(&mut self.fixed) {
            cx.emit(BoardEvent::Moved { fix: false });
            cx.notify();
        }
    }

    fn fixed(&mut self, fix: Fix, cx: &mut Context<Self>) {
        let before = self.fix();
        if before == Some(fix) {
            return;
        }
        self.fixed = true;
        self.player = Some(fix);
        if before.is_none_or(|old| old.camera != fix.camera || old.height != fix.height) {
            cx.notify();
        }
        cx.emit(BoardEvent::Moved { fix: true });
    }
}
