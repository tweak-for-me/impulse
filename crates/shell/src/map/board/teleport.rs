//! What the trainer can do on the map, and moving the player through the live one: to a pin, a plane point or a spot
//! the player stood on.

use std::sync::Arc;

use client::map::{Destination, Place};
use gpui_kit::{Context, Task};
use i18n::Key;
use model::{Map, Point};

use super::{Board, BoardEvent};
use crate::{Load, ui::key};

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

    /// Whether the trainer places the player on `map`, running or not: what needs it shows, off until a run.
    pub fn tracks(&self, map: &Map) -> bool {
        self.abilities().location && map.frame.is_some()
    }

    /// Whether the trainer teleports on `map`, running or not.
    pub fn teleports(&self, map: &Map) -> bool {
        self.abilities().teleport && map.teleport
    }

    /// Whether TELEPORT HEIGHT raises a teleport on `map`: only a frame names the up axis.
    pub fn lifts(&self, map: &Map) -> bool {
        self.teleports(map) && map.frame.is_some()
    }

    /// A run's own, the minimap's board knowing no other.
    pub(super) fn abilities(&self) -> Abilities {
        self.run.as_ref().map_or(self.abilities, |run| Abilities { location: run.tracker.is_some(), teleport: run.teleport })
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

    /// Where the player is or was last, its height told: what a plane point takes its own from. At 0, one never told, the
    /// player could land under the ground.
    fn grounded(&self) -> Option<[f64; 3]> {
        self.player.filter(|fix| fix.height).map(|fix| fix.position)
    }

    /// Whether the player can be moved to a plane point.
    pub fn can_teleport_to_plane(&self, map: &Map) -> bool {
        self.grounded().is_some() && self.can_teleport(map)
    }

    /// Why TELEPORT is off on a map the trainer teleports on, unless it `can`.
    pub fn teleport_off(&self, can: bool) -> Option<Key> {
        (!can).then_some(if self.running() { key::MAP_TELEPORT_NO_HEIGHT } else { key::MAP_TELEPORT_OFF })
    }

    /// Moves the player to `at` on the plane, at the height the player is at now.
    pub fn teleport_to_plane(&mut self, at: Point, cx: &mut Context<Self>) {
        self.move_player(Destination::Plane(at), self.grounded(), || true, cx).detach();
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
        self.move_player(to, self.grounded(), || true, cx).detach();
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
        Some(self.move_player(to, self.standing(), valid, cx))
    }

    /// Where in the game a move to `destination` puts the player, a plane point at the height of `player`; `None` when the
    /// player cannot be moved there.
    fn landing(&self, destination: Destination, player: Option<[f64; 3]>) -> Option<[f64; 3]> {
        let map = self.map.ready().filter(|map| self.can_teleport(map))?;
        let to = match destination {
            Destination::Exact(to) => to,
            Destination::Raised(to) => map.frame.as_ref().map_or(to, |frame| frame.raised(to, self.lift)),
            Destination::Plane(at) => {
                let frame = map.frame.as_ref()?;
                frame.raised(frame.to_game(at, frame.height(player?)), self.lift)
            }
        };
        to.into_iter().all(f64::is_finite).then_some(to)
    }

    fn move_player(
        &mut self,
        destination: Destination,
        player: Option<[f64; 3]>,
        valid: impl Fn() -> bool + Sync + 'static,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        let (Some(run), Some(to)) = (&self.run, self.landing(destination, player)) else { return Task::ready(false) };
        let generation = Arc::downgrade(&self.run_id);
        let valid = move || generation.upgrade().is_some() && valid();
        let session = run.session.clone();
        // The tracker's, fresher than this board's while another board asks for fixes.
        let from = run.tracker.as_ref().and_then(|tracker| tracker.read(cx).last()).filter(|fix| fix.height).map(|fix| fix.position);
        self.note = None;
        cx.notify();
        cx.spawn(async move |board, cx| {
            let moved = session.teleport(to, &valid).await;
            if moved.is_err() && !valid() {
                return false;
            }
            if let Err(e) = &moved {
                log::warn!("teleport: {e:#}");
            }
            board
                .update(cx, |board, cx| {
                    if !board.run.as_ref().is_some_and(|run| Arc::ptr_eq(&run.session, &session)) {
                        return false;
                    }
                    let ok = moved.is_ok();
                    if ok {
                        cx.emit(BoardEvent::Teleported { to, from });
                    }
                    board.note = moved.err();
                    cx.notify();
                    ok
                })
                .unwrap_or(false)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use client::storage::Paths;

    use super::*;
    use crate::run::Fix;

    #[test]
    fn a_plane_point_takes_only_a_height_the_trainer_told() {
        let mut board = Board::new(Paths::new(""), PathBuf::new());
        let fix = |height| Some(Fix { position: [1., 0., 2.], bearing: None, height });
        assert_eq!(board.grounded(), None);
        board.player = fix(false);
        assert_eq!(board.grounded(), None);
        board.player = fix(true);
        assert_eq!(board.grounded(), Some([1., 0., 2.]), "the last one, though no fix is current");
    }
}
