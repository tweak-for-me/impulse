//! Where the player is: the run's tracker asked while the map is open, its fixes and its losses.

use std::mem;

use gpui_kit::Context;

use super::{Board, BoardEvent};
use crate::run::{Fix, Run, Tracked};

impl Board {
    pub(in crate::map) fn panel_run(&self) -> Option<&Run> {
        self.run.as_ref().filter(|_| self.panel)
    }

    pub(in crate::map) fn panel_tracking(&self) -> bool {
        self.panel && self.can_track() && self._fixes.is_some()
    }

    pub(in crate::map) fn set_panel(&mut self, panel: bool) {
        self.panel = panel;
    }

    pub fn set_run(&mut self, run: Option<Run>, cx: &mut Context<Self>) {
        if !self.run.as_ref().zip(run.as_ref()).is_some_and(|(a, b)| std::sync::Arc::ptr_eq(&a.session, &b.session)) {
            self.teleporting = false;
        }
        self.run = run;
        if self.run.is_none() {
            (self.player, self.bearing, self.here, self.fixed) = (None, None, false, false);
        }
        self.watch(cx);
        cx.notify();
    }

    /// Asks the run's tracker for fixes while the map is open and both the trainer and the map can place the player;
    /// closed, it shows where the player last was.
    pub(in crate::map) fn watch(&mut self, cx: &mut Context<Self>) {
        self._fixes = None;
        cx.emit(crate::map::PanelChange::Live);
        let frame = self.map.ready().and_then(|map| map.frame.clone());
        let tracker = self.run.as_ref().and_then(|run| run.tracker.clone());
        let (Some(tracker), Some(frame)) = (tracker, frame) else {
            self.lost(cx);
            return;
        };
        let lease = if self.panel && !self.open {
            tracker.update(cx, |tracker, cx| tracker.lease_beside(super::LIVE_EVERY, &frame, cx))
        } else {
            let every = if self.panel { super::LIVE_EVERY } else { self.every };
            self.open.then(|| tracker.update(cx, |tracker, cx| tracker.lease(every, &frame, cx)))
        };
        let state = tracker.read(cx);
        match state.last().filter(|_| state.frame() == Some(&frame)) {
            Some(fix) => self.fixed(fix, cx),
            None => self.lost(cx),
        }
        let Some(lease) = lease else { return };
        let fixes = cx.subscribe(&tracker, move |board, tracker, tracked: &Tracked, cx| match tracked {
            Tracked::Fix(fix) if tracker.read(cx).frame() == Some(&frame) => board.fixed(*fix, cx),
            _ => board.lost(cx),
        });
        self._fixes = Some((lease, fixes));
    }

    /// The last position stays, to teleport from at its height; the way is no longer known.
    fn lost(&mut self, cx: &mut Context<Self>) {
        let fixed = mem::take(&mut self.fixed);
        let here = mem::take(&mut self.here);
        if self.bearing.take().is_some() || here || fixed {
            cx.emit(BoardEvent::Moved { fix: false });
        }
    }

    /// Tells the stage only when the player, the bearing or `here` changed.
    fn fixed(&mut self, fix: Fix, cx: &mut Context<Self>) {
        if mem::replace(&mut self.fixed, true)
            && self.player == Some(fix.position)
            && self.bearing == fix.bearing
            && self.here == fix.height
        {
            return;
        }
        if self.player.replace(fix.position).is_none() {
            cx.notify();
        }
        (self.bearing, self.here) = (fix.bearing, fix.height);
        cx.emit(BoardEvent::Moved { fix: true });
    }
}
