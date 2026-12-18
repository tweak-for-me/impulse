//! Tracking a pin: the one pin the player goes to, drawn on both boards as a line and read in a strip. It follows the
//! live run: a pin found moves it to the next unfound one of its group, and the run's end stops it.

use client::map::state::Link;
use gpui_kit::{Context, Entity};
use model::Ref;

use super::{
    super::board::{Board, Spot},
    Maps,
};

/// What is tracked, and its group by id, which outlives the pin: a pin found or deleted still says where to go next.
pub(super) struct Tracked {
    spot: Spot,
    group: Option<Link>,
}

impl Maps {
    pub fn tracking(&self) -> Option<&Spot> {
        self.tracked.as_ref().map(|tracked| &tracked.spot)
    }

    /// Tracks `spot` while the game runs.
    pub fn track(&mut self, spot: Spot, cx: &mut Context<Self>) {
        if self.runs.read(cx).live_run().is_none() {
            return;
        }
        self.tracked = Some(Tracked { spot, group: None });
        self.reconcile(cx);
    }

    pub fn stop_tracking(&mut self, cx: &mut Context<Self>) {
        if self.tracked.take().is_some() {
            self.project(cx);
            cx.notify();
        }
    }

    /// NEXT UNFOUND: the one after the tracked pin among its group's by distance; with none tracked, the nearest on show
    /// on the live map.
    pub fn track_next(&mut self, cx: &mut Context<Self>) {
        let Some(player) = self.player(cx) else { return };
        let next = match &self.tracked {
            Some(Tracked { spot, group }) => self.holder(&spot.map, cx).and_then(|board| {
                let pin = board.read(cx).next_unfound(player, group.as_ref(), Some(&spot.pin))?;
                Some((spot.map.clone(), pin))
            }),
            None => {
                let board = self.live_map.read(cx).board.read(cx);
                board.id().cloned().zip(board.next_unfound(player, None, None))
            }
        };
        if let Some((map, pin)) = next {
            self.track(Spot { map, pin }, cx);
        }
    }

    /// The tracked pin may have been found, moved or deleted, or its map may have come in: read it again, and take the
    /// next one when it is found, or stop when it is gone or the run ended.
    pub(super) fn reconcile(&mut self, cx: &mut Context<Self>) {
        let Some(Tracked { spot, .. }) = &self.tracked else { return };
        if self.runs.read(cx).live_run().is_none() {
            return self.stop_tracking(cx);
        }
        let player = self.player(cx);
        // No board holding the map yet is no word on the pin.
        let Some(board) = self.holder(&spot.map, cx) else { return self.project(cx) };
        let board = board.read(cx);
        let Some(here) = board.locate(&spot.pin) else { return self.stop_tracking(cx) };
        let link = board.group_id(&here);
        let pin = match here.found {
            false => Some(spot.pin.clone()),
            // With no fix there is no order to take the next by.
            true if player.is_none() => Some(spot.pin.clone()),
            true => player.and_then(|player| board.next_unfound(player, link.as_ref(), Some(&spot.pin))),
        };
        match pin {
            Some(pin) => {
                let map = spot.map.clone();
                self.tracked = Some(Tracked { spot: Spot { map, pin }, group: link });
                self.project(cx);
                cx.notify();
            }
            None => self.stop_tracking(cx),
        }
    }

    /// The boards draw what is tracked.
    fn project(&self, cx: &mut Context<Self>) {
        cx.emit(crate::map::PanelChange::Live);
        let spot = self.tracking().cloned();
        let map = spot.as_ref().map(|spot| spot.map.clone());
        self.live_map.update(cx, |live, cx| {
            live.prefer(map, cx);
            cx.notify();
        });
        for board in [self.board.clone(), self.live_map.read(cx).board.clone()] {
            board.update(cx, |board, cx| board.set_route(spot.clone(), cx));
        }
    }

    /// The board that has `map` ready: the big one first, whose state of it is written, then the live one.
    fn holder(&self, map: &Ref, cx: &gpui_kit::App) -> Option<Entity<Board>> {
        [&self.board, &self.live_map.read(cx).board].into_iter().find(|board| board.read(cx).ready_for(map)).cloned()
    }

    /// Where the player is now: the fix of the board that follows the run (the big map while it is open and the live map
    /// is not), else the other's last.
    fn player(&self, cx: &gpui_kit::App) -> Option<[f64; 3]> {
        let (big, live) = (self.board.read(cx), self.live_map.read(cx).board.read(cx));
        let boards = if big.panel_tracking() || big.is_open() && !live.is_open() { [big, live] } else { [live, big] };
        boards.into_iter().find_map(Board::fix)
    }
}
