//! What the user found, told as it is committed with the pins in it, and what a plugin may see and mark of the map that is
//! up. A merge's pins are another PC's news, and a plugin's own mark tells no plugin: two of them would answer each other.

use std::{
    rc::{Rc, Weak},
    slice,
};

use client::map::{Pinned, ProgressTally, own::OwnMaps, state::Tally};
use gpui_kit::{App, Context, Entity, EventEmitter, Subscription};
use model::{Map, Ref};

use super::{super::Maps, Board, Place};

/// Pins newly found in one go, by name.
pub struct Found {
    pub map: Ref,
    pub copy: Weak<Map>,
    pub count: usize,
    pub pins: Vec<(Pinned, String)>,
}

impl EventEmitter<Found> for Board {}

impl Board {
    pub(super) fn unfound(&self, places: &[Place]) -> Vec<Place> {
        if self.found_watch.strong_count() == 0 {
            return Vec::new();
        }
        places.iter().filter(|place| self.locate(place).is_some_and(|at| !at.found)).cloned().collect()
    }

    /// Those of `before`, not found until now, that are; a pin and its copies share one mark.
    fn newly_found(&self, before: &[Place]) -> Option<Found> {
        if before.is_empty() {
            return None;
        }
        let (map, id) = self.shown()?;
        let mut marks = ProgressTally::default();
        let found = before.iter().filter_map(|place| self.locate(place)).filter(|at| at.found && marks.first(at.original));
        // MARK ALL can reach thousands. Include their total but copy only the first few names.
        let mut pins = Vec::new();
        let mut count = 0;
        for at in found {
            count += 1;
            if pins.len() < 32 {
                pins.push((at.place.pinned(map), at.name.to_owned()));
            }
        }
        (count != 0).then(|| Found { map: id.clone(), copy: Rc::downgrade(map), pins, count })
    }

    pub(super) fn tell_found(&self, before: &[Place], cx: &mut Context<Self>) {
        if let Some(found) = self.newly_found(before) {
            cx.emit(found);
        }
    }
}

impl Maps {
    /// Hears of each map's pins as the user marks them found here.
    pub fn on_found<T: 'static>(
        maps: &Entity<Self>,
        mut heard: impl FnMut(&mut T, &Found, &mut Context<T>) + 'static,
        cx: &mut Context<T>,
    ) -> Subscription {
        let board = maps.read(cx).board().clone();
        let watch = board.update(cx, |board, _| {
            let token = board.found_watch.upgrade().unwrap_or_default();
            board.found_watch = std::rc::Rc::downgrade(&token);
            token
        });
        cx.subscribe(&board, move |this, _, found: &Found, cx| {
            let _ = &watch;
            heard(this, found, cx);
        })
    }

    /// The map that is up, by its name unless the user gave it one, and how much of it is found.
    pub fn progress(&self, cx: &App) -> Option<(Ref, Option<String>, Tally)> {
        let offer = self.offers().get(self.chosen())?;
        let board = self.board().read(cx);
        let (_, id) = board.shown().filter(|(_, id)| **id == offer.id)?;
        let name = (!OwnMaps::holds(id)).then(|| offer.name.clone());
        Some((id.clone(), name, board.layers.groups().map(|group| &group.tally).sum()))
    }

    /// A reloaded map can reuse both the source id and the pin id.
    pub fn mark_pin(&mut self, copy: &Weak<Map>, pin: &Pinned, on: bool, cx: &mut Context<Self>) -> bool {
        self.board().clone().update(cx, |board, cx| {
            let place = board.shown().filter(|(shown, _)| copy.as_ptr() == Rc::as_ptr(shown)).and_then(|(shown, _)| pin.place(shown));
            let Some(place) = place else { return false };
            let Some(found) = board.locate(&place).map(|at| at.found) else { return false };
            if found != on {
                board.mark(slice::from_ref(&place), on, cx);
            }
            true
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{path::PathBuf, rc::Rc};

    use client::storage::Paths;
    use model::Pin;

    use super::*;
    use crate::{
        Load,
        map::fixture::{blank, pin},
    };

    #[test]
    fn a_bulk_mark_counts_every_pin_but_only_copies_the_first_32() {
        let mut map = blank();
        map.pins = (0..4000).map(|i| Pin { id: i.to_string(), ..pin(0.5, 0.5) }).collect();
        let mut board = Board::new(Paths::new(""), PathBuf::new());
        board.id = Ref::parse("test:bulk");
        board.map = Load::Ready(Rc::new(map));
        let places: Vec<_> = (0..4000).map(Place::Map).collect();
        for i in 0..4000 {
            board.saved_mut().set_found(&i.to_string(), true);
        }
        board.recount();
        let found = board.newly_found(&places).unwrap();
        assert_eq!((found.count, found.pins.len()), (4000, 32));
        assert_eq!(found.pins.last().unwrap().0, Pinned::Map("31".into()));
    }

    #[test]
    fn only_pins_not_found_before_are_told_once_per_mark() {
        let named = |id: &str| Pin { id: id.into(), name: format!("Chest {id}"), ..pin(0.5, 0.5) };
        let mut map = blank();
        map.pins = vec![named("a"), named("b"), named("b"), named("c")];
        let mut board = Board::new(Paths::new(""), PathBuf::new());
        board.id = Ref::parse("test:bay");
        board.map = Load::Ready(Rc::new(map));
        board.saved_mut().set_found("a", true);
        board.recount();
        let places = [0, 1, 2, 3].map(Place::Map);

        assert!(board.unfound(&places).is_empty());
        let watch = Rc::new(());
        board.found_watch = Rc::downgrade(&watch);
        let before = board.unfound(&places);
        assert_eq!(before, [1, 2, 3].map(Place::Map));
        assert!(board.newly_found(&before).is_none());
        board.saved_mut().set_found("b", true);
        board.recount();
        let found = board.newly_found(&before).unwrap();
        assert_eq!(found.map.to_string(), "test:bay");
        assert_eq!(found.copy.as_ptr(), Rc::as_ptr(board.shown().unwrap().0));
        assert_eq!(found.pins, [(Pinned::Map("b".into()), "Chest b".to_owned())]);
        let before = board.unfound(&places[..3]);
        assert!(board.newly_found(&before).is_none(), "found already");
        board.map = Load::Ready(Rc::new(blank()));
        assert!(found.copy.upgrade().is_none(), "the event holds no map alive");
        assert_ne!(found.copy.as_ptr(), Rc::as_ptr(board.shown().unwrap().0));
    }
}
