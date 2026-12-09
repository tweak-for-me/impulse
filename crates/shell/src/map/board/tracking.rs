//! Where the player is: the run's tracker asked while the map is open, its fixes and its losses.

use std::mem;

use gpui_kit::Context;

use super::{Board, BoardEvent};
use crate::run::{Fix, Run, Tracked};

impl Board {
    pub fn set_run(&mut self, run: Option<Run>, cx: &mut Context<Self>) {
        self.run = run;
        if self.run.is_none() {
            (self.player, self.bearing, self.here, self.fixed) = (None, None, false, false);
        }
        self.watch(cx);
        cx.notify();
    }

    /// Asks the run's tracker for fixes while the map is open and both the trainer and the map can place the player;
    /// closed, it shows where the player last was.
    pub(super) fn watch(&mut self, cx: &mut Context<Self>) {
        let frame = self.map.ready().and_then(|map| map.frame.clone());
        let tracker = self.run.as_ref().and_then(|run| run.tracker.clone());
        let (Some(tracker), Some(frame)) = (tracker, frame) else {
            self._fixes = None;
            return;
        };
        let lease = self.open.then(|| tracker.update(cx, |tracker, cx| tracker.lease(self.every, &frame, cx)));
        // Where the player was and the way they last went, before the next fix.
        match tracker.read(cx).last() {
            Some(fix) => self.fixed(fix, cx),
            None => self.lost(cx),
        }
        let Some(lease) = lease else {
            self._fixes = None;
            return;
        };
        let fixes = cx.subscribe(&tracker, |board, _, tracked: &Tracked, cx| match tracked {
            Tracked::Fix(fix) => board.fixed(*fix, cx),
            Tracked::Lost => board.lost(cx),
        });
        self._fixes = Some((lease, fixes));
    }

    /// The last position stays, to teleport from at its height; the way is no longer known.
    fn lost(&mut self, cx: &mut Context<Self>) {
        self.fixed = false;
        let here = mem::take(&mut self.here);
        if self.bearing.take().is_some() || here {
            cx.emit(BoardEvent::Moved { fix: false });
        }
    }

    /// Tells the stage only when the player, the bearing or `here` changed.
    fn fixed(&mut self, fix: Fix, cx: &mut Context<Self>) {
        self.fixed = true;
        if self.player == Some(fix.position) && self.bearing == fix.bearing && self.here == fix.height {
            return;
        }
        if self.player.replace(fix.position).is_none() {
            cx.notify();
        }
        (self.bearing, self.here) = (fix.bearing, fix.height);
        cx.emit(BoardEvent::Moved { fix: true });
    }
}
