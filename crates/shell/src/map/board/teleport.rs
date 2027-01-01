//! What the trainer can do on the map, and moving the player through the live one: to a pin, a plane point or a spot
//! the player stood on.

use std::sync::Arc;

use client::map::{Destination, Place};
use gpui_kit::{App, Context, Task};
use i18n::Key;
use model::{Failure, FailureKind, Frame, Map, Places, Point};

use super::{Board, BoardEvent};
use crate::{
    Load,
    ui::{key, text::app_text},
};

/// What the open game's trainer can do, known before it runs.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Abilities {
    /// It tells where the player is.
    pub location: bool,
    pub teleport: bool,
}

impl Board {
    /// TELEPORTABLE ONLY filters by it: a change filters again.
    pub fn set_abilities(&mut self, abilities: Abilities, cx: &mut Context<Self>) {
        if self.abilities != abilities {
            let before = self.abilities();
            self.abilities = abilities;
            self.abilities_changed(before, cx);
            cx.notify();
        }
    }

    /// Other screens filter by them too.
    pub(super) fn abilities_changed(&self, before: Abilities, cx: &mut Context<Self>) {
        if self.abilities() != before {
            cx.emit(BoardEvent::Filtered);
            cx.emit(super::MapChange::Abilities);
        }
    }

    /// Whether the player is placed on `map`, running or not: what needs it shows, off until a run.
    pub fn tracks(&self, map: &Map) -> bool {
        map.places == Places::Camera || map.frame.is_some() && self.abilities().location
    }

    /// Whether the trainer teleports on `map`, running or not: only to places told as it tells them.
    pub fn teleports(&self, map: &Map) -> bool {
        self.abilities().teleport && map.teleport && map.places == Places::Trainer
    }

    /// Whether TELEPORT HEIGHT raises a teleport on `map`: only a frame names the up axis.
    pub fn lifts(&self, map: &Map) -> bool {
        self.teleports(map) && map.frame.is_some()
    }

    /// A run's own, the minimap's board knowing no other.
    pub(super) fn abilities(&self) -> Abilities {
        let Some(run) = &self.run else { return self.abilities };
        Abilities { location: run.location_tracker().is_some(), teleport: run.trainer.as_ref().is_some_and(|trainer| trainer.teleport) }
    }

    /// Whether the open game runs: what tracking or a teleport needs works only then.
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    pub fn lift(&self) -> f64 {
        self.lift
    }

    pub fn set_lift(&mut self, lift: f64, cx: &mut Context<Self>) {
        if self.lift != lift {
            self.lift = lift;
            cx.notify();
        }
    }

    fn can_teleport(&self, map: &Map) -> bool {
        self.running() && self.teleports(map)
    }

    /// A camera fix permits asking the trainer for the height, never using the camera's own.
    pub fn can_teleport_to_plane(&self, map: &Map) -> bool {
        self.can_teleport(map)
            && self.run.as_ref().and_then(|run| run.trainer_tracker()).is_some()
            && self.fix().is_some_and(|fix| fix.height)
    }

    /// Why TELEPORT is off on a map the trainer teleports on, unless it `can`.
    pub fn teleport_off(&self, can: bool) -> Option<Key> {
        (!can).then_some(if self.running() { key::MAP_TELEPORT_NO_HEIGHT } else { key::MAP_TELEPORT_OFF })
    }

    /// Moves the player to `at` on the plane, at the height the player is at now.
    pub fn teleport_to_plane(&mut self, at: Point, cx: &mut Context<Self>) {
        self.move_player(Destination::Plane(at), || true, cx).detach();
    }

    /// Whether the player can be moved to `place` now: one with its own position needs no fix of the player.
    pub fn can_teleport_to(&self, place: &Place) -> bool {
        let Load::Ready(map) = &self.map else { return false };
        match place.destination(map, &self.saved) {
            Some(Destination::Plane(_)) => self.can_teleport_to_plane(map),
            Some(_) => self.can_teleport(map),
            None => false,
        }
    }

    /// Moves the player to `place`: to its own position, else to its point at the height the player is at now.
    pub fn teleport_to(&mut self, place: &Place, cx: &mut Context<Self>) {
        let Some(to) = self.map.ready().and_then(|map| place.destination(map, &self.saved)) else { return };
        self.move_player(to, || true, cx).detach();
    }

    /// The live board can be dormant while world pins hold a tracker lease.
    pub(in crate::map) fn can_teleport_live(&self, place: &Place, cx: &App) -> bool {
        let Some(map) = self.map.ready().filter(|map| self.can_teleport(map)) else { return false };
        match place.destination(map, &self.saved) {
            Some(Destination::Plane(_)) => self.run.as_ref().and_then(|run| run.trainer_tracker()).is_some_and(|tracker| {
                let tracker = tracker.read(cx);
                tracker.current_position().is_some() || tracker.follows_camera() == Some(true)
            }),
            Some(_) => true,
            None => false,
        }
    }

    /// T: to the open card's place, as its TELEPORT would.
    pub fn teleport_to_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(place) = self.card.clone() {
            self.teleport_to(&place, cx);
        }
    }

    /// The exact occurrence, never borrowing height from a dormant or lost fix.
    pub(in crate::map) fn teleport_place(
        &mut self,
        place: &Place,
        valid: impl Fn() -> bool + Sync + 'static,
        cx: &mut Context<Self>,
    ) -> Option<Task<bool>> {
        let to = place.destination(self.map.ready()?, &self.saved)?;
        Some(self.move_player(to, valid, cx))
    }

    fn move_player(&mut self, destination: Destination, valid: impl Fn() -> bool + Sync + 'static, cx: &mut Context<Self>) -> Task<bool> {
        let Some(map) = self.map.ready().filter(|map| self.can_teleport(map)) else { return Task::ready(false) };
        let Some(trainer) = self.run.as_ref().and_then(|run| run.trainer.as_ref()) else { return Task::ready(false) };
        let Some(permit) = trainer.begin_teleport() else { return Task::ready(false) };
        let generation = Arc::downgrade(&self.run_id);
        let valid = move || generation.strong_count() > 0 && valid();
        let session = trainer.session.clone();
        let (frame, lift) = (map.frame.clone(), self.lift);
        let from = trainer.tracker.as_ref().and_then(|tracker| tracker.read(cx).current_position());
        let request = trainer
            .tracker
            .as_ref()
            .filter(|tracker| from.is_none() && tracker.read(cx).follows_camera() == Some(true))
            .map(|tracker| tracker.update(cx, |tracker, cx| tracker.next_position(cx)));
        self.note = None;
        cx.notify();
        cx.spawn(async move |board, cx| {
            let _permit = permit;
            let from = match request {
                Some(request) => request.await,
                None => from,
            };
            if !valid() {
                return false;
            }
            let moved = match landing(destination, frame.as_ref(), lift, from) {
                Some(to) => session.teleport(to, &valid).await.map(|()| to),
                None => Err(Failure::new(FailureKind::Refused).saying(app_text(key::MAP_TELEPORT_NO_HEIGHT))),
            };
            if moved.is_err() && !valid() {
                return false;
            }
            if let Err(e) = &moved {
                log::warn!("teleport: {e:#}");
            }
            board
                .update(cx, |board, cx| {
                    if !board
                        .run
                        .as_ref()
                        .and_then(|run| run.trainer.as_ref())
                        .is_some_and(|trainer| Arc::ptr_eq(&trainer.session, &session))
                    {
                        return false;
                    }
                    if let Ok(to) = moved {
                        cx.emit(BoardEvent::Teleported { to, from });
                    }
                    board.note = moved.err();
                    cx.notify();
                    board.note.is_none()
                })
                .unwrap_or(false)
        })
    }
}

fn landing(destination: Destination, frame: Option<&Frame>, lift: f64, trainer: Option<[f64; 3]>) -> Option<[f64; 3]> {
    let to = match destination {
        Destination::Exact(to) => to,
        Destination::Raised(to) => frame.map_or(to, |frame| frame.raised(to, lift)),
        Destination::Plane(at) => {
            let frame = frame?;
            frame.raised(frame.to_game(at, frame.height(trainer?)), lift)
        }
    };
    to.into_iter().all(f64::is_finite).then_some(to)
}

#[test]
fn a_plane_point_needs_the_trainer_but_an_exact_pin_does_not() {
    let frame = Frame::straight([0, 2, 1], Point { x: 0., y: 0. }, (1., 1.));
    let plane = || Destination::Plane(Point { x: 1., y: 2. });
    assert_eq!(landing(plane(), Some(&frame), 1., None), None);
    assert_eq!(landing(plane(), Some(&frame), 1., Some([0., 4., 0.])), Some([1., 5., 2.]));
    assert_eq!(landing(Destination::Exact([1., 0., 2.]), None, 1., None), Some([1., 0., 2.]));
}
