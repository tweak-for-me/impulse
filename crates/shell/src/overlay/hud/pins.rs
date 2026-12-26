//! PIN HERE, with a shot or not: from a key the game stays in front, and a note says the pin is saved. SHOW ON MAP: the
//! overlay comes over the game with the MAP dock on the Nearby pin's card.

use futures::future;
use gpui_kit::{Context, Window};

use super::Hud;
use crate::overlay::{layout::MAP_DOCK, shot};

impl Hud {
    /// The shot is the overlay's, given to the map, which never names the overlay.
    pub(super) fn pin_here(&mut self, with_shot: bool, cx: &mut Context<Self>) {
        let (pid, in_game) = (self.runs.read(cx).pid(), self.in_game.clone());
        self.maps.update(cx, |maps, cx| match (with_shot, pid) {
            (false, _) => maps.pin_here(|_| future::ready(None), cx),
            (true, Some(pid)) => maps.pin_here(move |cx| shot::shot(pid, &in_game, cx), cx),
            (true, None) => {}
        })
    }

    /// SHOW ON MAP: the toast's pin, taken now, as the toast may go before the map opens.
    pub(super) fn show_nearby(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(spot) = self.maps.read(cx).nearby_spot(cx) else { return };
        self.on_map = Some(spot);
        if !self.docks.read(cx).is_shown(&MAP_DOCK) {
            self.docks.update(cx, |docks, cx| docks.toggle(&MAP_DOCK, cx));
        }
        // Coming over the game places the map, and the pin with it.
        if self.over {
            self.place_map(window, cx);
        } else {
            self.layer.read(cx).enter();
        }
    }

    /// The pin opens once its map shows in the dock and its game's maps are listed, which entering the overlay does.
    pub(super) fn open_on_map(&mut self, cx: &mut Context<Self>) {
        let Some(spot) = self.on_map.clone().filter(|_| self.docked(cx) && self.maps.read(cx).is_open(cx)) else { return };
        if self.maps.update(cx, |maps, cx| maps.reveal(&spot, cx)) {
            self.on_map = None;
        }
    }
}
