//! The pin the player tracks, as this board's copy of its map has it: where it lies, the way from the player, and the
//! unfound pins to take next. `Maps` owns what is tracked; each board holds it to draw.

use client::map::{
    route::{self, Course},
    state::Link,
};
use gpui_kit::Context;
use model::{Point, Ref};

use super::{Board, BoardEvent, Pinned, Place, Spot, plane};
use crate::Load;

/// The tracked pin on a board: its place in the map's list, found once per copy.
pub(super) struct Route {
    spot: Spot,
    index: Option<usize>,
}

/// A pin as a board has it.
pub struct Located<'a> {
    pub name: &'a str,
    pub at: Point,
    position: Option<[f64; 3]>,
    pub found: bool,
    /// Its group's place in the layers.
    pub group: Option<(usize, usize)>,
    pub place: Place,
}

impl Board {
    /// What `Maps` tracks, drawn here while this board shows its map.
    pub(in crate::map) fn set_route(&mut self, spot: Option<Spot>, cx: &mut Context<Self>) {
        if self.route.as_ref().map(|route| &route.spot) != spot.as_ref() {
            self.route = spot.map(|spot| Route { spot, index: None });
            self.index_route();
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

    /// Where the player is, while the tracker places them now.
    pub fn fix(&self) -> Option<[f64; 3]> {
        self.player.filter(|_| self.fixed)
    }

    /// `located`'s group by id, which outlives a copy of the layers.
    pub fn group_id(&self, located: &Located) -> Option<Link> {
        match &located.place {
            Place::Mine(id) => self.saved.active_pin(id)?.group.clone(),
            Place::Map(_) => located.group.map(|at| self.layers.group(at).id.clone()),
        }
    }

    /// The tracked pin, while this board shows its map.
    pub fn route(&self) -> Option<&Pinned> {
        self.routed_by().map(|route| &route.spot.pin)
    }

    pub fn routed(&self) -> Option<Located<'_>> {
        let route = self.routed_by()?;
        self.locate_at(&route.spot.pin, route.index, false)
    }

    pub(in crate::map) fn panel_routed(&self) -> Option<Located<'_>> {
        let route = self.routed_by()?;
        self.locate_at(&route.spot.pin, route.index, true)
    }

    fn routed_by(&self) -> Option<&Route> {
        self.route.as_ref().filter(|route| self.id.as_ref() == Some(&route.spot.map))
    }

    /// `pin` on this board's map; `None` while another map shows or the pin is gone.
    pub fn locate(&self, pin: &Pinned) -> Option<Located<'_>> {
        self.locate_at(pin, None, true)
    }

    fn locate_at(&self, pin: &Pinned, index: Option<usize>, shared: bool) -> Option<Located<'_>> {
        let Load::Ready(map) = &self.map else { return None };
        match pin {
            Pinned::Map(id) => {
                let index = index.filter(|index| map.pins.get(*index).is_some_and(|pin| *pin.id == **id));
                let index = index.or_else(|| pin.index(map))?;
                let pin = &map.pins[index];
                let (found, group) = (self.saved.found(&pin.id), Some(pin.group));
                Some(Located { name: &pin.name, at: pin.at, position: pin.position, found, group, place: Place::Map(index) })
            }
            Pinned::Mine(id) => {
                let pin = if shared { self.saved.active_pin(id) } else { self.saved.pin(id) }?;
                let (at, found, group) = (plane(pin.at), self.saved.found_mine(pin), self.layers.group_of(pin));
                Some(Located { name: &pin.name, at, position: pin.position, found, group, place: Place::Mine(pin.id.clone()) })
            }
        }
    }

    /// The way from the player to `to`, while the trainer places the player now.
    pub fn course(&self, to: &Located) -> Option<Course> {
        self.course_by(to.at, to.position)
    }

    fn course_by(&self, at: Point, position: Option<[f64; 3]>) -> Option<Course> {
        let (Load::Ready(map), Some(player)) = (&self.map, self.fix()) else { return None };
        Some(route::course(map.frame.as_ref()?, player, self.here, at, position))
    }

    /// The way from the player to a listed place.
    pub fn course_to_place(&self, place: &Place) -> Option<Course> {
        let Load::Ready(map) = &self.map else { return None };
        let (at, position) = match place {
            Place::Map(index) => (map.pins[*index].at, map.pins[*index].position),
            Place::Mine(id) => {
                let pin = self.saved.pin(id)?;
                (plane(pin.at), pin.position)
            }
        };
        self.course_by(at, position)
    }

    /// The pin to track after `current`, by distance from `player` around the unfound ones: those in `group` that no
    /// filter hides, or all on show when none (or it is gone).
    pub fn next_unfound(&self, player: [f64; 3], group: Option<&Link>, current: Option<&Pinned>) -> Option<Pinned> {
        let Load::Ready(map) = &self.map else { return None };
        let frame = map.frame.as_ref()?;
        let saved = self.effective();
        let layers = self.effective_layers(map, &saved);
        let group = group.and_then(|link| layers.at(link));
        let marks = self.marks(map);
        let away = |at: Point| route::course(frame, player, false, at, None).distance;
        let pins = map.pins.iter().enumerate().filter(|(index, pin)| {
            !saved.found(&pin.id) && !layers.hides(*index) && group.map_or_else(|| self.shows(map, *index), |group| pin.group == group)
        });
        let pins = pins.map(|(index, pin)| (away(pin.at), Place::Map(index)));
        let mine = saved
            .pins()
            .filter(|pin| !saved.found_mine(pin) && group.map_or_else(|| marks.shows(pin), |group| layers.group_of(pin) == Some(group)));
        let mine = mine.map(|pin| (away(plane(pin.at)), Place::Mine(pin.id.clone())));
        let current = current.and_then(|pin| pin.place(map));
        Some(route::next(pins.chain(mine).collect(), current.as_ref())?.pinned(map))
    }

    /// Whether a pin can be tracked here: the trainer places the player on this map, and the game runs.
    pub fn can_track(&self) -> bool {
        matches!(&self.map, Load::Ready(map) if self.tracks(map)) && self.running()
    }

    /// TRACK THIS PIN: `Maps` takes it up.
    pub fn track(&mut self, pin: Pinned, cx: &mut Context<Self>) {
        cx.emit(BoardEvent::Track(Some(pin)));
    }

    pub fn untrack(&mut self, cx: &mut Context<Self>) {
        cx.emit(BoardEvent::Track(None));
    }

    pub fn track_next(&mut self, cx: &mut Context<Self>) {
        cx.emit(BoardEvent::TrackNext);
    }

    /// TRACK NEAREST UNFOUND among the places a list shows.
    pub fn track_nearest(&mut self, among: &[Place], cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        if !self.can_track() {
            return;
        }
        let unfound = among.iter().filter(|place| !self.is_found(map, place));
        let near = unfound.filter_map(|place| Some((self.course_to_place(place)?.distance, place)));
        let Some((_, place)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else { return };
        self.track(place.pinned(map), cx);
    }

    /// R: the open card's pin or mark; again, stops.
    pub fn track_selected(&mut self, cx: &mut Context<Self>) {
        let (Load::Ready(map), true) = (&self.map, self.can_track()) else { return };
        let pin = match (&self.mark, self.selected) {
            (Some(id), _) => Pinned::Mine(id.clone()),
            (None, Some(index)) => Place::Map(index).pinned(map),
            (None, None) => return,
        };
        match self.route() == Some(&pin) {
            true => self.untrack(cx),
            false => self.track(pin, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use client::{
        map::{
            pack,
            state::{PackInfo, PackShare, Saved},
        },
        storage::Paths,
    };
    use model::{Frame, Map};

    use super::*;

    #[test]
    fn a_shared_route_advances_within_the_pack_group_while_comparing_original() {
        let origin = Point { x: 0., y: 0. };
        let map = Map {
            tile_sets: vec![],
            background: 0,
            categories: vec![],
            pins: vec![],
            regions: vec![],
            labels: vec![],
            frame: Some(Frame { axes: [0, 1, 2], origin, scale: (1., 1.) }),
            teleport: false,
            unfinished: false,
        };
        let mut author = Saved::default();
        let category = author.add_category("Food".into(), 1);
        let group = author.add_group("Fruit".into(), Link::Own(category.to_string()), None, None);
        for x in [0.1, 0.2] {
            author.add_pin(Point { x, y: 0. }, None, "Apple".into(), Some(Link::Own(group.to_string())));
        }
        let about = PackInfo { name: "Market".into(), ..PackInfo::default() };
        let export = author.export(&Ref::parse("s:m").unwrap(), "Market", about, PackShare::default());
        let dir = std::env::temp_dir();
        let file = dir.join(format!("impulse-route-{category}.zip"));
        pack::write(&file, &export, &dir).unwrap();
        let pack = pack::read(&file).unwrap();
        std::fs::remove_file(file).unwrap();
        let mut board = Board::new(Paths::new(Default::default()), Default::default());
        let saved = board.saved_mut();
        saved.add_pack(&map, &pack, false).unwrap();
        let pins: Vec<_> = saved.pins().map(|p| p.id.clone()).collect();
        saved.add_pin(origin, None, "Closer but outside the group".into(), None);
        saved.set_original(true);
        saved.set_found_mine(&pins[0], true);
        board.map = Load::Ready(map.into());
        board.recount();
        let current = Pinned::Mine(pins[0].clone());
        let here = board.locate(&current).unwrap();
        assert!(here.found);
        let group = board.group_id(&here);
        let next = board.next_unfound([0.; 3], group.as_ref(), Some(&current));
        assert_eq!(next, Some(Pinned::Mine(pins[1].clone())));
        assert!(board.saved.original());
    }
}
