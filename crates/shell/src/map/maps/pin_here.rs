//! PIN HERE: a user's pin where the player stands in the live game, with a shot of it. PIN THERE: where they look.

use std::future::Future;

use blocking::unblock;
use gpui_kit::{App, Context, Entity, SharedString};
use model::{Frame, Places, Ref};

use super::{super::live::Ground, Maps, MapsEvent};
use crate::{
    Load,
    run::{Fix, Tracker},
    ui::art,
};

// The note's copy of the shot, at most this many texels across: 64 px at a large scale.
const SHOT_NOTE: u32 = 192;

impl Maps {
    /// A pin at the player's next fix on the live game's map, with the picture `shot` takes meanwhile: nothing
    /// without a map that places the player. Once it landed, `MapsEvent::Pinned`.
    pub fn pin_here<S>(&mut self, shot: impl FnOnce(&mut App) -> S, cx: &mut Context<Self>)
    where
        S: Future<Output = Option<Vec<u8>>> + 'static,
    {
        let Some((tracker, map, frame)) = self.pin_target(cx) else {
            log::warn!("PIN HERE: no map of the live game places the player");
            return self.unplaced(cx);
        };
        let fix = tracker.update(cx, |tracker, cx| tracker.next_fix(&frame, cx));
        let shot = shot(cx);
        cx.spawn(async move |maps, cx| {
            // The shot is awaited whatever comes: its end shows the overlay again.
            let (fix, picture) = futures::join!(fix, shot);
            let Some(fix) = fix else {
                log::warn!("PIN HERE: nobody told where the player is");
                maps.update(cx, |maps, cx| maps.unplaced(cx)).ok();
                return;
            };
            let bytes = picture.clone();
            let placed = maps.update(cx, |maps, cx| {
                // Another run's fix must not land on this map.
                maps.runs_with(&tracker, cx).then(|| maps.put(&map, &frame, fix, picture, cx)).flatten()
            });
            let Ok(Some(name)) = placed else { return };
            let shot = match bytes {
                Some(bytes) => {
                    unblock(move || art::small(&bytes, SHOT_NOTE)).await.inspect_err(|e| log::warn!("PIN HERE: shot not shown: {e:#}")).ok()
                }
                None => None,
            };
            maps.update(cx, |maps, cx| {
                // Its note is the run's: one ended meanwhile has its notes gone.
                if maps.runs_with(&tracker, cx) {
                    cx.emit(MapsEvent::Pinned { map: name, shot });
                }
            })
            .ok();
        })
        .detach();
    }

    /// A pin at `position` in the game's world, on the map it was aimed by: a closed board may hold another tab, an open one
    /// gives way. Whether one was put.
    pub fn pin_at(&mut self, Ground { map, frame, tied_to, .. }: &Ground, position: [f64; 3], cx: &mut Context<Self>) -> bool {
        let fix = Fix { position, height: true, bearing: None, camera: false };
        let held = self.hold(map, true, cx) && self.board.read(cx).map.ready().is_some_and(|held| &held.tied_to == tied_to);
        let Some(name) = held.then(|| self.put(map, frame, fix, None, cx)).flatten() else {
            log::warn!("PIN THERE: the live map is not one the big board can take");
            return false;
        };
        cx.emit(MapsEvent::Pinned { map: name, shot: None });
        true
    }

    /// With the name of its map.
    fn put(&mut self, map: &Ref, frame: &Frame, at: Fix, picture: Option<Vec<u8>>, cx: &mut Context<Self>) -> Option<SharedString> {
        self.board.update(cx, |board, cx| board.pin_player(map, frame, at, picture, cx))?;
        Some(self.offers.iter().find(|offer| offer.id == *map).map(|offer| offer.name.clone()).unwrap_or_default().into())
    }

    /// With the trainer's maps the key stays silent, as in a menu.
    fn unplaced(&self, cx: &mut Context<Self>) {
        let boards = [&self.board, &self.live_map.read(cx).board];
        if boards.iter().any(|board| matches!(&board.read(cx).map, Load::Ready(map) if map.places == Places::Camera)) {
            cx.emit(MapsEvent::Unplaced);
        }
    }

    fn runs_with(&self, tracker: &Entity<Tracker>, cx: &App) -> bool {
        self.placing(cx).is_some_and(|(live, ..)| live == *tracker)
    }

    /// The big board's map, the one board that writes the user's state: as it is when it places the player, else, closed,
    /// it takes the minimap's.
    fn pin_target(&mut self, cx: &mut Context<Self>) -> Option<(Entity<Tracker>, Ref, Frame)> {
        if self.placing(cx).is_none() && !self.is_open(cx) {
            let live = self.live_map.read(cx);
            let id = live.ready(cx).then(|| live.board.read(cx).id().cloned()).flatten()?;
            let index = self.reach(&id, false, cx)?;
            self.choose(index, cx);
        }
        self.placing(cx)
    }

    /// The big board's map with who tells the live run's place on it, when it has a frame and is one of the listed game's:
    /// a closed board may still hold another game's.
    fn placing(&self, cx: &App) -> Option<(Entity<Tracker>, Ref, Frame)> {
        let (game, run) = self.runs.read(cx).live_run()?;
        let board = self.board.read(cx);
        let Load::Ready(map) = &board.map else { return None };
        let id = board.id()?;
        if self.game.as_ref() != Some(game) || !self.holds(self.offer_index(id)?, cx) {
            return None;
        }
        Some((run.tracker(map)?.clone(), id.clone(), map.frame.clone()?))
    }
}
