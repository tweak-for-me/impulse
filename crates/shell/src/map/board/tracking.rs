//! Where the player is: the run's tracker asked while a screen is open, its fixes and its losses.

use std::{mem, sync::Arc};

use gpui_kit::Context;

use super::{Board, BoardEvent, MapChange};
use crate::run::{Fix, Run, Tracked};

impl Board {
    /// Where the player is, or was last.
    pub fn player(&self) -> Option<[f64; 3]> {
        self.player.map(|fix| fix.position)
    }

    /// Where the player is, while the tracker places them now.
    pub fn fix(&self) -> Option<Fix> {
        self.player.filter(|_| self.fixed)
    }

    /// Where the player is now, once the height is told too: what a pin can keep.
    pub fn standing(&self) -> Option<[f64; 3]> {
        self.fix().filter(|fix| fix.height).map(|fix| fix.position)
    }

    pub fn set_run(&mut self, run: Option<Run>, cx: &mut Context<Self>) {
        let before = self.abilities();
        let same = match (&self.run, &run) {
            (Some(previous), Some(next)) => Arc::ptr_eq(&previous.session, &next.session),
            (None, None) => true,
            _ => false,
        };
        // An event of no concern asks again for the session followed: no new lease, no pending move dropped.
        if same {
            return;
        }
        // Moves made for the session before are dropped (`teleport`'s `valid`).
        self.run_id = Arc::new(*self.run_id + 1);
        (self.player, self.fixed) = (None, false);
        cx.emit(MapChange::Player);
        self.run = run;
        self.abilities_changed(before, cx);
        self.watch(cx);
        cx.notify();
    }

    pub(in crate::map) fn run_id(&self) -> Option<u32> {
        self.run.as_ref().map(|_| *self.run_id)
    }

    pub(super) fn watch(&mut self, cx: &mut Context<Self>) {
        let frame = self.map.ready().and_then(|map| map.frame.clone());
        let tracker = self.run.as_ref().and_then(|run| run.tracker.clone());
        self._fixes = None;
        let (Some(tracker), Some(frame)) = (tracker, frame) else {
            self.lost(cx);
            return;
        };
        let open = self.open && self.seen;
        let secondary = self.presenting && !open;
        let every = if secondary { super::LIVE_EVERY } else { self.every };
        let lease = (open || secondary).then(|| tracker.update(cx, |tracker, cx| tracker.lease(every, &frame, secondary, cx)));
        // A dormant tracker's last known height is not a current fix on a newly opened phone.
        let source = tracker.read(cx);
        match source.last().filter(|_| !secondary && source.uses(&frame)) {
            Some(fix) => self.fixed(fix, cx),
            None => self.lost(cx),
        }
        let Some(lease) = lease else { return };
        let fixes = cx.subscribe(&tracker, move |board, source, tracked: &Tracked, cx| {
            if let Tracked::Fix(raw) = tracked
                && let Some(placed) = source.read(cx).on_frame(*raw, &frame)
            {
                board.fixed(placed, cx);
            } else {
                board.lost(cx);
            }
        });
        self._fixes = Some((lease, fixes));
    }

    fn lost(&mut self, cx: &mut Context<Self>) {
        if mem::take(&mut self.fixed) {
            cx.emit(BoardEvent::Moved { fix: false });
        }
    }

    fn fixed(&mut self, fix: Fix, cx: &mut Context<Self>) {
        if self.fix() == Some(fix) {
            return;
        }
        self.fixed = true;
        if self.player.replace(fix).is_none() {
            cx.notify();
        }
        cx.emit(BoardEvent::Moved { fix: true });
    }
}
