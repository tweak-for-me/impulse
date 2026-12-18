//! PIN HERE: a user's pin where the player stands in the live game, with a shot of it.

use std::{future::Future, rc::Rc, time::Duration};

use blocking::unblock;
use futures::future::{self, Either};
use gpui_kit::{App, Context, Entity};
use model::{Frame, Ref};

use super::{Maps, MapsEvent};
use crate::{Load, run::Tracker, ui::art};

// The trainer answers well within it; past it no pin is placed.
const FIX_WITHIN: Duration = Duration::from_secs(3);
// The note's copy of the shot, at most this many texels across: 64 px at a large scale.
const SHOT_NOTE: u32 = 192;

pub(super) type Capture = Box<dyn Fn(u32, &App) -> future::LocalBoxFuture<'static, Option<Vec<u8>>>>;

impl Maps {
    pub fn set_capture<S: Future<Output = Option<Vec<u8>>> + 'static>(&mut self, capture: impl Fn(u32, &App) -> S + 'static) {
        self.capture = Some(Box::new(move |pid, cx| Box::pin(capture(pid, cx))));
    }

    pub(in crate::map) fn can_capture(&self, cx: &App) -> bool {
        self.capture.is_some() && self.runs.read(cx).pid().is_some()
    }

    pub fn pin_here(&mut self, shot: bool, cx: &mut Context<Self>) {
        self.place_here(shot, false, cx);
    }

    pub(in crate::map) fn panel_pin_here(&mut self, shot: bool, cx: &mut Context<Self>) -> bool {
        self.panel_ready(cx) && !self.panel_busy(cx) && self.place_here(shot, true, cx)
    }

    fn place_here(&mut self, with_shot: bool, panel: bool, cx: &mut Context<Self>) -> bool {
        if self.pinning || with_shot && !self.can_capture(cx) {
            return false;
        }
        let Some((tracker, map, frame)) = self.pin_target(cx) else { return false };
        let original = self.board.read(cx).map.ready().cloned();
        self.pinning = true;
        cx.emit(crate::map::PanelChange::Live);
        let fix = tracker.update(cx, |tracker, cx| tracker.next_fix(&frame, cx));
        let timeout = cx.background_executor().timer(FIX_WITHIN);
        // The receiver goes at the timeout: the tracker stops asking for it.
        let fix = async move {
            match future::select(fix, timeout).await {
                Either::Left((Ok(fix), _)) => Some(fix),
                _ => None,
            }
        };
        let shot = match (with_shot, &self.capture, self.runs.read(cx).pid()) {
            (true, Some(capture), Some(pid)) => capture(pid, cx),
            _ => Box::pin(future::ready(None)),
        };
        cx.spawn(async move |maps, cx| {
            // The shot is awaited whatever comes: its end shows the overlay again.
            let (fix, picture) = futures::join!(fix, shot);
            let bytes = picture.clone();
            let placed = maps.update(cx, |maps, cx| {
                maps.pinning = false;
                let board = maps.board.read(cx);
                let current = !panel
                    || maps.panel_ready(cx)
                        && board.panel_tracking()
                        && board.fix().is_some()
                        && original.as_ref().zip(board.map.ready()).is_some_and(|(a, b)| Rc::ptr_eq(a, b))
                        && (!with_shot || picture.is_some());
                let pin = fix
                    .filter(|_| current && maps.runs_with(&tracker, cx))
                    .and_then(|fix| maps.board.update(cx, |board, cx| board.pin_player(&map, &frame, fix, panel, picture, cx)));
                cx.emit(if panel && pin.is_none() { crate::map::PanelChange::Failed } else { crate::map::PanelChange::Live });
                pin.map(|_| maps.offers.iter().find(|offer| offer.id == map).map(|offer| offer.name.clone()).unwrap_or_default())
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
                    cx.emit(MapsEvent::Pinned { map: name.into(), shot });
                }
            })
            .ok();
        })
        .detach();
        true
    }

    fn runs_with(&self, tracker: &Entity<Tracker>, cx: &App) -> bool {
        self.live_tracker(cx).as_ref() == Some(tracker)
    }

    /// The live run's, while its game is the one whose maps are listed.
    fn live_tracker(&self, cx: &App) -> Option<Entity<Tracker>> {
        let (game, run) = self.runs.read(cx).live_run()?;
        run.tracker.clone().filter(|_| self.game.as_ref() == Some(game))
    }

    /// The live run's tracker and the big board's map, the one board that writes the user's state: as it is when it
    /// places the player, else, closed, it takes the minimap's.
    fn pin_target(&mut self, cx: &mut Context<Self>) -> Option<(Entity<Tracker>, Ref, Frame)> {
        let tracker = self.live_tracker(cx)?;
        if self.placing(cx).is_none() && !self.is_open(cx) {
            let live = self.live_map.read(cx);
            let id = live.ready(cx).then(|| live.board.read(cx).id().cloned()).flatten()?;
            let index = self.offers.iter().position(|offer| offer.id == id)?;
            self.choose(index, cx);
        }
        let (map, frame) = self.placing(cx)?;
        Some((tracker, map, frame))
    }

    /// The big board's map and its frame, when it has one and is one of the listed game's: a closed board may still
    /// hold another game's.
    fn placing(&self, cx: &App) -> Option<(Ref, Frame)> {
        let board = self.board.read(cx);
        let Load::Ready(map) = &board.map else { return None };
        let id = board.id().filter(|id| self.offers.iter().any(|offer| offer.id == **id))?;
        Some((id.clone(), map.frame.clone()?))
    }
}
