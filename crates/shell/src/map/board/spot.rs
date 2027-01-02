//! A pin named by id on a map that may still be on its way: its card opened, or marked found, now or as it comes in.

use gpui_kit::{Context, SharedString};
use model::{Point, Ref};

use super::{Board, BoardEvent, Pinned};
use crate::Load;

/// A pin on its map, by id: what MARK FOUND, SHOW ON MAP and tracking act on, after the toast too.
#[derive(Clone, Debug)]
pub struct Spot {
    pub(in crate::map) map: Ref,
    pub(in crate::map) pin: Pinned,
    /// Where it was: a map may have several pins of its id.
    pub(in crate::map) at: Point,
}

/// A pin that moved is the same one.
impl PartialEq for Spot {
    fn eq(&self, other: &Self) -> bool {
        (&self.map, &self.pin) == (&other.map, &other.pin)
    }
}

pub enum Then {
    /// Its card, the camera on it.
    Open(Spot),
    /// Found, or not.
    Mark(Vec<Pinned>, bool),
}

impl Board {
    /// Does `then` on the map `map` asked for last, now or once it is in; another map asked for drops it.
    pub fn then(&mut self, map: &Ref, then: Then, cx: &mut Context<Self>) {
        if self.id.as_ref() != Some(map) {
            return;
        }
        self.waiting = Some(then);
        self.waited(cx);
    }

    pub(super) fn waited(&mut self, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let Some(then) = self.waiting.take() else { return };
        match then {
            Then::Open(Spot { pin: Pinned::Mine(id), .. }) => self.select_mark(id, true, cx),
            Then::Open(Spot { pin, at, .. }) => {
                if let Some(index) = pin.index_near(map, at) {
                    self.select(index, true, cx);
                }
            }
            Then::Mark(pins, on) => {
                let places = Pinned::places(&pins, map);
                self.set_found(&places, on, cx);
                for pin in places.iter().filter(|_| on).filter_map(|place| self.locate(place)) {
                    cx.emit(BoardEvent::Found(SharedString::new(pin.name)));
                }
            }
        }
    }
}
