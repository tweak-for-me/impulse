//! The pin the player tracks, as this board's copy of its map has it: where it lies, the way from the player, and the
//! unfound pins to take next. `Maps` owns what is tracked; each board holds it to draw.

use client::map::{
    Located,
    route::{self, Course},
    state::Link,
};
use gpui_kit::Context;
use model::{Point, Ref};

use super::{Board, BoardEvent, Pinned, Place, Spot};
use crate::Load;

/// The tracked pin on a board: its place in the map's list, found once per copy.
pub(super) struct Route {
    spot: Spot,
    index: Option<usize>,
}

impl Board {
    /// What `Maps` tracks, drawn here while this board shows its map; `index`: a map's pin in this copy.
    pub(in crate::map) fn set_route(&mut self, spot: Option<Spot>, index: Option<usize>, cx: &mut Context<Self>) {
        if self.route.as_ref().map(|route| &route.spot) != spot.as_ref() || self.route.as_ref().and_then(|r| r.index) != index {
            self.route = spot.map(|spot| Route { spot, index });
            self.route_id += 1;
            cx.emit(super::MapChange::Player);
            cx.notify();
        }
    }

    /// After a new copy of the map: the tracked pin's place in it.
    pub(super) fn index_route(&mut self) {
        let (Load::Ready(map), Some(route)) = (&self.map, &mut self.route) else { return };
        route.index = route.spot.pin.index(map);
    }

    /// Whether `map` is in, ready.
    pub fn ready_for(&self, map: &Ref) -> bool {
        self.id.as_ref() == Some(map) && matches!(self.map, Load::Ready(_))
    }

    /// The tracked pin, while this board shows its map.
    pub fn route(&self) -> Option<&Pinned> {
        self.routed_by().map(|route| &route.spot.pin)
    }

    pub fn routed(&self) -> Option<Located<'_>> {
        if self.saved.original()
            && let Pinned::Mine(id) = self.route()?
        {
            self.saved.pin(id)?;
        }
        self.routed_enabled()
    }

    /// The tracked pin as screens that follow the enabled packs have it, whatever the desktop compares.
    pub(in crate::map) fn routed_enabled(&self) -> Option<Located<'_>> {
        let route = self.routed_by()?;
        self.locate_at(&route.spot.pin, route.index)
    }

    fn routed_by(&self) -> Option<&Route> {
        self.route.as_ref().filter(|route| self.id.as_ref() == Some(&route.spot.map))
    }

    /// What `Maps` tracks outlives the desktop's comparison, so it is read as the enabled packs have it.
    pub(in crate::map) fn locate_at(&self, pin: &Pinned, index: Option<usize>) -> Option<Located<'_>> {
        let map = self.map.ready()?;
        let cached = index.map(Place::Map).filter(|place| pin.is(map, place));
        self.locate(&cached.or_else(|| pin.place(map))?)
    }

    /// What tracking `place` goes on with: a hidden pin leaves it to the top copy that stands in for it. As `locate_at`,
    /// by the enabled packs.
    pub(in crate::map) fn followed(&self, place: &Place) -> Option<Place> {
        let Place::Map(index) = place else { return Some(place.clone()) };
        let (id, saved) = (self.map.ready()?.pins.get(*index)?.id.as_str(), self.saved.clone().effective());
        if !saved.hides(id) {
            return Some(place.clone());
        }
        let copy = saved.pins().rev().find(|copy| copy.stands_for() == Some(id))?;
        Some(Place::Mine(copy.id.clone()))
    }

    pub fn trackable(&self, place: &Place) -> bool {
        self.followed(place).as_ref() == Some(place)
    }

    /// The way from the player to `to`, while the trainer places the player now.
    pub fn course(&self, to: &Located) -> Option<Course> {
        self.course_by(to.at, to.position)
    }

    fn course_by(&self, at: Point, position: Option<[f64; 3]>) -> Option<Course> {
        let (Load::Ready(map), Some(fix)) = (&self.map, self.fix()) else { return None };
        Some(route::course(map.frame.as_ref()?, fix.position, fix.height, at, position))
    }

    /// The way from the player to a listed place.
    pub fn course_to_place(&self, place: &Place) -> Option<Course> {
        let Load::Ready(map) = &self.map else { return None };
        let (at, position) = place.geometry(map, &self.saved)?;
        self.course_by(at, position)
    }

    /// The pin to track after `current`, by distance from `player` around the unfound ones: those in `group` that no
    /// filter hides, or all on show when none (or it is gone).
    pub fn next_unfound(&self, player: [f64; 3], group: Option<&Link>, current: Option<&Place>) -> Option<Place> {
        self.listing(self.map.ready()?).next_unfound(player, group, current)
    }

    /// Whether a pin can be tracked here: the trainer places the player on this map, and the game runs.
    pub fn can_track(&self) -> bool {
        matches!(&self.map, Load::Ready(map) if self.tracks(map)) && self.running()
    }

    /// By its place: a map may have several pins of one id.
    pub fn is_tracked(&self, place: &Place) -> bool {
        self.routed().is_some_and(|pin| pin.place == *place)
    }

    /// TRACK THIS PIN: `Maps` takes it up.
    pub fn track(&mut self, place: Place, cx: &mut Context<Self>) {
        cx.emit(BoardEvent::Track(Some(place)));
    }

    pub fn untrack(&mut self, cx: &mut Context<Self>) {
        cx.emit(BoardEvent::Track(None));
    }

    pub fn track_next(&mut self, cx: &mut Context<Self>) {
        cx.emit(BoardEvent::TrackNext);
    }

    /// TRACK NEAREST UNFOUND among the places a list shows.
    pub fn track_nearest(&mut self, among: &[Place], cx: &mut Context<Self>) {
        if !self.can_track() {
            return;
        }
        let pins = among.iter().filter_map(|place| self.locate(place));
        let near = pins.filter(|pin| !pin.found).filter_map(|pin| Some((self.course(&pin)?.distance, pin.place)));
        let Some((_, place)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else { return };
        self.track(place, cx);
    }

    /// R: the open card's pin or mark; again, stops.
    pub fn track_selected(&mut self, cx: &mut Context<Self>) {
        let Some(place) = self.card.clone().filter(|place| self.can_track() && self.trackable(place)) else { return };
        match self.is_tracked(&place) {
            true => self.untrack(cx),
            false => self.track(place, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{path::PathBuf, rc::Rc};

    use client::storage::Paths;
    use model::{Map, Pin};

    use super::*;
    use crate::map::fixture::{blank, pin};

    #[test]
    fn tracking_a_hidden_pin_goes_to_the_one_in_its_place_or_ends_and_a_filter_leaves_it() {
        let pins = ["a", "b"].map(|id| Pin { id: id.into(), ..pin(0.5, 0.5) }).into();
        let map = Rc::new(Map { pins, ..blank() });
        let mut board = Board::new(Paths::new(""), PathBuf::new());
        board.map = Load::Ready(map.clone());
        let [a, b] = [0, 1].map(Place::Map);
        let saved = Rc::make_mut(&mut board.saved);
        saved.view_mut().filters.found_only = true;
        saved.toggle_hidden("a");
        assert_eq!((board.followed(&a), board.followed(&b)), (None, Some(b.clone())));
        let saved = Rc::make_mut(&mut board.saved);
        let mine = Place::Mine(saved.override_pin(&map, &map.pins[1]));
        // Compared with the original too, as the phone has it.
        for original in [false, true] {
            Rc::make_mut(&mut board.saved).set_original(original);
            assert_eq!(board.followed(&b), Some(mine.clone()));
            assert!(!board.trackable(&b) && board.trackable(&mine));
        }
    }
}
