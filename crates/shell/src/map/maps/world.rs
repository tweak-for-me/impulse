//! The wheel and direct shortcuts act on the same live occurrence. Only the desktop board writes.

use client::{
    bindings::Global,
    map::{Located, Place, state::pack_of},
};
use gpui_kit::{App, Context, SharedString};

use super::{
    super::board::{Spot, Then},
    Board, Maps, MapsEvent, Tracked,
};

impl Maps {
    fn live_target<'a>(&self, place: &Place, action: Global, cx: &'a App) -> Option<(&'a Board, Located<'a>)> {
        let live = self.live_map.read(cx).board.read(cx);
        let pin = live.locate(place)?;
        let writable = || live.id().is_some_and(|id| self.reach(id, false, cx).is_some());
        let allowed = match action {
            Global::PinFound => writable(),
            Global::PinTrack => !pin.found || live.is_tracked(place),
            Global::PinTravel => live.can_teleport_live(place, cx),
            Global::PinEdit => matches!(place, Place::Mine(id) if pack_of(id).is_none()) && writable(),
            // Entering the overlay opens the live game's page.
            Global::PinShow => true,
            _ => false,
        };
        allowed.then_some((live, pin))
    }

    pub fn can_act_live(&self, place: &Place, action: Global, cx: &App) -> bool {
        self.live_target(place, action, cx).is_some()
    }

    /// The held pin or the trainer's fix can change while the wheel is open.
    pub fn act_live(&mut self, place: &Place, action: Global, cx: &mut Context<Self>) -> bool {
        let Some((board, pin)) = self.live_target(place, action, cx) else { return false };
        let (Some(id), Some(map)) = (board.id().cloned(), board.map.ready()) else { return false };
        match action {
            Global::PinFound => {
                let mark = Then::Mark(vec![place.pinned(map)], !pin.found);
                if !self.hold(&id, false, cx) {
                    return false;
                }
                self.board.update(cx, |board, cx| board.then(&id, mark, cx));
            }
            Global::PinTrack if board.is_tracked(place) => self.stop_tracking(cx),
            Global::PinTrack => {
                let Some(tracked) = Tracked::at(board, place) else { return false };
                self.track(tracked, cx);
            }
            Global::PinTravel => self.teleport_live(place.clone(), SharedString::new(pin.name), cx),
            Global::PinEdit => return self.hold(&id, false, cx),
            Global::PinShow => cx.emit(MapsEvent::ShowOnMap(Spot { pin: place.pinned(map), at: pin.at, map: id })),
            _ => return false,
        }
        true
    }

    pub fn finish_live(&mut self, place: &Place, position: Option<[f64; 3]>, cx: &mut Context<Self>) -> bool {
        let Place::Mine(pin) = place else { return false };
        let live = self.live_map.read(cx).board.read(cx);
        let board = self.board.read(cx);
        let (Some(map), Some(held)) = (live.map.ready(), board.map.ready()) else { return false };
        if board.id() != live.id() || board.game() != live.game() || held.tied_to != map.tied_to || held.frame != map.frame {
            return false;
        }
        self.board.update(cx, |board, cx| board.finish_mark(pin, position, cx))
    }
}
