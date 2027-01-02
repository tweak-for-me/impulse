//! An occurrence in one map, its stable identity and the progress mark it shares with copies.

use std::rc::Rc;

use model::{Map, Pin, Point};
use rustc_hash::FxHashSet;

use super::state::{Layers, Link, Saved, Tally, UserPin};

#[derive(Clone, Copy)]
pub(crate) enum PinRef<'a> {
    Map(&'a model::Pin),
    Mine(&'a UserPin),
}

pub enum Destination {
    Exact([f64; 3]),
    Raised([f64; 3]),
    Plane(Point),
}

impl<'a> PinRef<'a> {
    pub(crate) fn destination(self, map: &Map) -> Option<Destination> {
        let (at, position) = self.geometry(map);
        match (self, position) {
            (Self::Mine(_), None) if map.frame.is_some() => Some(Destination::Plane(at)),
            (_, Some(to)) if to.into_iter().all(f64::is_finite) => Some(match self {
                Self::Map(_) => Destination::Raised(to),
                Self::Mine(_) => Destination::Exact(to),
            }),
            _ => None,
        }
    }

    /// A source place lasts its map copy. A saved place lasts until its next edit.
    pub fn stamp(self) -> u64 {
        match self {
            Self::Map(_) => 0,
            Self::Mine(pin) => pin.updated,
        }
    }

    pub fn progress(self, saved: &Saved) -> (Option<&'a str>, bool) {
        match self {
            Self::Map(pin) => (Some(&pin.id), saved.found(&pin.id)),
            Self::Mine(pin) => (pin.stands_for(), saved.found_mine(pin)),
        }
    }

    fn geometry(self, map: &Map) -> (Point, Option<[f64; 3]>) {
        match self {
            Self::Map(pin) => (pin.at, pin.position),
            Self::Mine(pin) => (pin.drawn_on(map), pin.position_on(map)),
        }
    }
}

/// Source indexes belong to one immutable map. Personal and pack pins can move within it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Map(usize),
    Mine(Rc<str>),
}

/// Identity across revisions. Multiple source occurrences can share an id.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Pinned {
    Map(Rc<str>),
    Mine(Rc<str>),
}

pub struct Located<'a> {
    pub name: &'a str,
    pub at: Point,
    pub position: Option<[f64; 3]>,
    pub found: bool,
    pub group: Option<(usize, usize)>,
    pub place: Place,
    pub original: Option<&'a str>,
}

impl Located<'_> {
    /// Tracking keeps a pack's group id even when the desktop compares the original layers.
    pub fn group_id(&self, saved: &Saved, layers: &Layers) -> Option<Link> {
        if let Place::Mine(id) = &self.place {
            return saved.enabled_pin(id)?.group.clone();
        }
        self.group.map(|at| layers.group(at).id.clone())
    }
}

impl Pinned {
    pub fn source_index(map: &Map, id: &str) -> Option<usize> {
        map.pins.iter().position(|pin| pin.id == id)
    }

    pub fn index(&self, map: &Map) -> Option<usize> {
        match self {
            Pinned::Map(id) => Self::source_index(map, id),
            Pinned::Mine(_) => None,
        }
    }

    /// [`Pinned::index`]; of several pins of its id, the one closest to `at`.
    pub fn index_near(&self, map: &Map, at: Point) -> Option<usize> {
        let Pinned::Map(id) = self else { return None };
        let far = |pin: &Pin| (pin.at.x - at.x).powi(2) + (pin.at.y - at.y).powi(2);
        let same = map.pins.iter().enumerate().filter(|(_, pin)| *pin.id == **id);
        same.min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b))).map(|(index, _)| index)
    }

    pub fn is(&self, map: &Map, place: &Place) -> bool {
        match (self, place) {
            (Pinned::Map(id), Place::Map(index)) => map.pins.get(*index).is_some_and(|pin| *pin.id == **id),
            (Pinned::Mine(id), Place::Mine(mine)) => id == mine,
            _ => false,
        }
    }

    /// Keeps request order and the first occurrence of a repeated source ID, as `place` does.
    pub fn places(pins: &[Self], map: &Map) -> Vec<Place> {
        if pins.len() <= 4 {
            return pins.iter().filter_map(|pin| pin.place(map)).collect();
        }
        let mut wanted: rustc_hash::FxHashMap<&str, Option<usize>> = pins
            .iter()
            .filter_map(|pin| match pin {
                Self::Map(id) => Some((id.as_ref(), None)),
                Self::Mine(_) => None,
            })
            .collect();
        if !wanted.is_empty() {
            for (index, pin) in map.pins.iter().enumerate() {
                if let Some(first) = wanted.get_mut(pin.id.as_str()) {
                    first.get_or_insert(index);
                }
            }
        }
        pins.iter()
            .filter_map(|pin| match pin {
                Self::Map(id) => wanted[id.as_ref()].map(Place::Map),
                Self::Mine(id) => Some(Place::Mine(id.clone())),
            })
            .collect()
    }

    pub fn place(&self, map: &Map) -> Option<Place> {
        match self {
            Pinned::Map(_) => self.index(map).map(Place::Map),
            Pinned::Mine(id) => Some(Place::Mine(id.clone())),
        }
    }
}

impl Place {
    pub fn pinned(&self, map: &Map) -> Pinned {
        match self {
            Place::Map(index) => Pinned::Map(map.pins[*index].id.as_str().into()),
            Place::Mine(id) => Pinned::Mine(id.clone()),
        }
    }

    /// This place of `shown` in `map`, a new copy of it.
    pub fn carried(&self, shown: &Map, map: &Map) -> Option<Place> {
        match self {
            Place::Map(index) => self.pinned(shown).index_near(map, shown.pins[*index].at).map(Place::Map),
            Place::Mine(_) => Some(self.clone()),
        }
    }

    pub(super) fn resolve<'a>(&self, map: &'a Map, saved: &'a Saved) -> Option<PinRef<'a>> {
        match self {
            Place::Map(index) => map.pins.get(*index).map(PinRef::Map),
            Place::Mine(id) => saved.enabled_pin(id).map(PinRef::Mine),
        }
    }

    pub fn destination(&self, map: &Map, saved: &Saved) -> Option<Destination> {
        self.resolve(map, saved)?.destination(map)
    }

    /// Distance changes with every fix, independently of Found and group membership.
    pub fn geometry(&self, map: &Map, saved: &Saved) -> Option<(Point, Option<[f64; 3]>)> {
        Some(self.resolve(map, saved)?.geometry(map))
    }

    /// Resolves even a hidden original for desktop inspection. Visibility belongs to the caller.
    pub fn locate<'a>(&self, map: &'a Map, saved: &'a Saved, layers: &Layers) -> Option<Located<'a>> {
        let entry = self.resolve(map, saved)?;
        let (name, group) = match entry {
            PinRef::Map(pin) => (&pin.name, Some(pin.group)),
            PinRef::Mine(pin) => (&pin.name, layers.group_of(pin)),
        };
        let (at, position) = entry.geometry(map);
        let (original, found) = entry.progress(saved);
        Some(Located { name, at, position, found, group, place: self.clone(), original })
    }

    pub fn set_found(&self, map: &Map, saved: &mut Saved, on: bool) -> bool {
        match self {
            Place::Map(index) => map.pins.get(*index).is_some_and(|pin| saved.set_found(&pin.id, on)),
            Place::Mine(id) => saved.set_found_mine(id, on),
        }
    }
}

/// Count after filtering: a copy and its source share one mark, loose pins count individually.
#[derive(Default)]
pub struct ProgressTally<'a> {
    seen: FxHashSet<&'a str>,
    pub tally: Tally,
}

impl<'a> ProgressTally<'a> {
    pub fn first(&mut self, original: Option<&'a str>) -> bool {
        original.is_none_or(|id| self.seen.insert(id))
    }

    pub(crate) fn add(&mut self, original: Option<&'a str>, found: bool) {
        if self.first(original) {
            self.tally.add(found);
        }
    }
}

pub fn plane((x, y): (f64, f64)) -> Point {
    Point { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::state::tests::{map, pin};

    #[test]
    fn a_batch_resolves_first_occurrences_without_reordering_or_filling_missing_ids() {
        let mut map = map();
        map.pins = (0..4000).map(|i| pin(&i.to_string())).collect();
        map.pins.push(pin("2"));
        let mut pins: Vec<_> = (0..4001).rev().map(|i| Pinned::Map(i.to_string().into())).collect();
        pins.push(Pinned::Mine("mine".into()));
        pins.push(Pinned::Map("2".into()));
        let expected: Vec<_> = (0..4000).rev().map(Place::Map).chain([Place::Mine("mine".into()), Place::Map(2)]).collect();
        assert_eq!(Pinned::places(&pins, &map), expected);
    }

    #[test]
    fn a_new_copy_tells_pins_of_one_id_apart_by_where_they_are() {
        let (mut shown, mut fresh) = (map(), map());
        shown.pins = vec![pin("b"), pin("a"), pin("a")];
        shown.pins[2].at.x = 0.8;
        fresh.pins = vec![pin("a"), pin("a")];
        fresh.pins[1].at.x = 0.81;
        let carried = |index| Place::Map(index).carried(&shown, &fresh);
        assert_eq!([carried(0), carried(1), carried(2)], [None, Some(Place::Map(0)), Some(Place::Map(1))]);
    }
}
