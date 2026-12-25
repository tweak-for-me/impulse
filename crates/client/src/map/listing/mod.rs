//! One screen's search, group selection and the filters it lists by. A list can inspect places the stage must not show.

mod members;
#[cfg(test)]
mod tests;

use std::{cell::OnceCell, rc::Rc};

use model::Map;
use rustc_hash::FxHashSet;

pub use members::{CategoryMembers, Counts, Members, PackMembers};

use super::{
    Place, plane, route,
    state::{Face, Hide, Layers, Link, Saved, Tally, UserPin, View, pack_of},
};

type Group = (usize, usize);

/// The filters a screen lists by: this device's, kept with the map, or a screen's own (a phone's), never kept.
#[derive(Clone, Default)]
pub enum Lens {
    #[default]
    Kept,
    Own(Rc<View>),
}

impl Lens {
    pub(crate) fn of<'a>(&'a self, saved: &'a Saved) -> &'a View {
        match self {
            Self::Kept => saved.view(),
            Self::Own(view) => view,
        }
    }
}

/// What a search reads of each pin of one map copy, lowercased. Made at the first search, then shared by every screen
/// of the copy (`Content::haystacks`); a screen's query, scope and private matches stay its own.
#[derive(Default)]
pub struct Haystacks(OnceCell<Box<[String]>>);

impl Haystacks {
    fn get(&self, map: &Map) -> &[String] {
        self.0.get_or_init(|| {
            map.pins
                .iter()
                .map(|pin| {
                    let category = &map.categories[pin.group.0];
                    let group = &category.groups[pin.group.1];
                    format!("{}\n{}\n{}\n{}", pin.name, group.name, category.name, pin.description).to_lowercase()
                })
                .collect()
        })
    }

    #[cfg(test)]
    fn made(&self) -> bool {
        self.0.get().is_some()
    }
}

#[derive(Clone, Default)]
pub struct Search {
    query: String,
    haystacks: Rc<Haystacks>,
    matched: Rc<FxHashSet<Rc<str>>>,
    scope: Option<(Link, Group)>,
    packs_only: bool,
    lens: Lens,
}

impl Search {
    /// A screen listing by `view`, its own.
    pub fn own(view: View) -> Self {
        Self { lens: Lens::Own(Rc::new(view)), ..Self::default() }
    }

    pub(crate) fn view<'a>(&'a self, saved: &'a Saved) -> &'a View {
        self.lens.of(saved)
    }

    /// The screen's own filters, to change; `None` for this device's, which `Saved` changes. A frame's `Marks` keep
    /// the filters they were made with.
    pub(crate) fn own_view(&mut self) -> Option<&mut View> {
        match &mut self.lens {
            Lens::Kept => None,
            Lens::Own(view) => Some(Rc::make_mut(view)),
        }
    }

    pub fn searching(&self) -> bool {
        !self.query.is_empty()
    }

    pub fn scope(&self) -> Option<Group> {
        self.scope.as_ref().map(|(_, at)| *at)
    }

    pub fn set_scope(&mut self, at: Option<Group>, layers: &Layers) {
        self.scope = at.map(|at| (layers.group(at).id.clone(), at));
        self.packs_only = false;
    }

    pub fn packs_only(&self, saved: &Saved) -> bool {
        self.packs_only && self.scope.is_some() && !saved.original()
    }

    pub fn set_packs_only(&mut self, on: bool) {
        self.packs_only = on && self.scope.is_some();
    }

    /// The index belongs to one map copy; a query and the group's id may outlive it.
    pub fn unload(&mut self) {
        self.install(Rc::default());
    }

    pub(crate) fn query(&self) -> &str {
        &self.query
    }

    /// Matches case-insensitively, trimmed. The index is made when a list first reads it.
    pub fn set_query(&mut self, query: &str, saved: &Saved, layers: &Layers) {
        self.query = query.trim().to_lowercase();
        self.match_marks(saved, layers);
    }

    /// This copy's index, as `Content` shares it with other screens.
    pub fn haystacks(&self) -> &Rc<Haystacks> {
        &self.haystacks
    }

    /// Starts over on a map copy, whose `haystacks` its other screens share; the query and the group's id stay.
    pub fn install(&mut self, haystacks: Rc<Haystacks>) {
        self.haystacks = haystacks;
        self.matched = Rc::default();
    }

    pub fn recount(&mut self, saved: &Saved, layers: &Layers) {
        self.scope = self.scope.take().and_then(|(id, _)| layers.at(&id).map(|at| (id, at)));
        self.match_marks(saved, layers);
    }

    pub fn match_marks(&mut self, saved: &Saved, layers: &Layers) {
        if !self.searching() {
            self.matched = Rc::default();
            return;
        }
        let finds = |pin: &&UserPin| {
            let (group, category) = match layers.group_of(pin) {
                Some((category, group)) => {
                    let category = &layers.categories[category];
                    (category.groups[group].name.as_str(), category.name.as_str())
                }
                None => ("", ""),
            };
            [pin.name.as_str(), group, category, &pin.description].iter().any(|words| words.to_lowercase().contains(&self.query))
        };
        self.matched = Rc::new(saved.pins().filter(finds).map(|pin| pin.id.clone()).collect());
    }

    pub fn named(&self, place: &Place, map: &Map, saved: &Saved) -> bool {
        match place {
            Place::Map(index) => {
                self.haystacks.get(map).get(*index).and_then(|text| text.lines().next()).is_some_and(|name| name.contains(&self.query))
            }
            Place::Mine(id) => saved.pin(id).is_some_and(|pin| pin.name.to_lowercase().contains(&self.query)),
        }
    }

    pub fn listing<'a>(&'a self, map: &'a Map, saved: &'a Rc<Saved>, layers: &'a Rc<Layers>, teleports: bool) -> Listing<'a> {
        let haystacks = if self.searching() { self.haystacks.get(map) } else { &[] };
        Listing { search: self, map, haystacks, saved, layers, teleports }
    }
}

pub struct Listing<'a> {
    search: &'a Search,
    map: &'a Map,
    /// Read only while searching.
    haystacks: &'a [String],
    saved: &'a Rc<Saved>,
    layers: &'a Rc<Layers>,
    teleports: bool,
}

impl Listing<'_> {
    pub(crate) fn view(&self) -> &View {
        self.search.view(self.saved)
    }

    /// Built-in views replace the filters but keep the search, scope and My pins switch.
    pub fn available(&self) -> Tally {
        let marks = self.marks();
        let pins = self
            .map
            .pins
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.layers.hides(*i) && self.matches(*i))
            .map(|(_, pin)| self.saved.found(&pin.id));
        let mine = self.saved.pins().filter(|pin| marks.matches(pin)).map(|pin| self.saved.found_mine(pin));
        pins.chain(mine).fold(Tally::default(), |mut tally, found| {
            tally.add(found);
            tally
        })
    }

    fn matches(&self, index: usize) -> bool {
        let pin = &self.map.pins[index];
        let seen = match self.layers.hider(index) {
            Hide::No => !self.search.packs_only(self.saved),
            Hide::Packs => self.search.scope.is_some(),
            Hide::User => false,
        };
        seen && self.search.scope().is_none_or(|scope| pin.group == scope)
            && (!self.search.searching() || self.haystacks.get(index).is_some_and(|text| text.contains(&self.search.query)))
    }

    pub fn shows(&self, index: usize) -> bool {
        !self.layers.hides(index) && self.matches(index) && self.passes(index, self.saved.found(&self.map.pins[index].id), false)
    }

    fn passes(&self, index: usize, found: bool, inspect: bool) -> bool {
        let pin = &self.map.pins[index];
        !filtered(self.view(), found, pin.position.is_some(), self.teleports)
            && (inspect || !self.view().hides(&self.layers.group(pin.group).id))
    }

    /// The shared route advances through enabled packs even during a desktop comparison.
    pub fn next_unfound(&self, player: [f64; 3], group: Option<&Link>, current: Option<&Place>) -> Option<Place> {
        let frame = self.map.frame.as_ref()?;
        if self.saved.original() {
            let saved = self.saved.clone().effective();
            let layers = Rc::new(Layers::for_listing(self.map, &saved));
            let mut search = self.search.clone();
            search.recount(&saved, &layers);
            return search.listing(self.map, &saved, &layers, self.teleports).next_unfound(player, group, current);
        }
        let group = group.and_then(|link| self.layers.at(link));
        let marks = self.marks();
        let away = |at| route::course(frame, player, false, at, None).distance;
        let pins = self.map.pins.iter().enumerate().filter(|(index, pin)| {
            !self.saved.found(&pin.id)
                && match group {
                    Some(group) => pin.group == group && !self.layers.hides(*index),
                    None => self.shows(*index),
                }
        });
        let pins = pins.map(|(index, pin)| (away(pin.at), Place::Map(index)));
        let mine = self.saved.pins().filter(|pin| {
            !self.saved.found_mine(pin)
                && match group {
                    Some(group) => self.layers.group_of(pin) == Some(group),
                    None => marks.shows(pin),
                }
        });
        let mine = mine.map(|pin| (away(plane(pin.at)), Place::Mine(pin.id.clone())));
        route::next(pins.chain(mine).collect(), current)
    }

    /// A nearby scan tests many candidates against the same filters.
    pub fn unfound(&self) -> impl Fn(&Place) -> bool + '_ {
        let marks = self.marks();
        move |place| match place {
            Place::Map(i) => !self.saved.found(&self.map.pins[*i].id) && self.shows(*i),
            Place::Mine(id) => self.saved.pin(id).is_some_and(|pin| !self.saved.found_mine(pin) && marks.shows(pin)),
        }
    }

    pub fn marks(&self) -> Marks {
        Marks {
            saved: self.saved.clone(),
            layers: self.layers.clone(),
            lens: self.search.lens.clone(),
            scope: self.search.scope(),
            matched: self.search.searching().then(|| self.search.matched.clone()),
            teleports: self.teleports,
            packs_only: self.search.packs_only(self.saved),
        }
    }
}

fn filtered(view: &View, found: bool, placed: bool, teleports: bool) -> bool {
    view.filters.unfound_only && found || view.filters.found_only && !found || view.filters.teleport_only && teleports && !placed
}

/// Held by a frame even after the next change to the board.
#[derive(Clone)]
pub struct Marks {
    saved: Rc<Saved>,
    layers: Rc<Layers>,
    lens: Lens,
    scope: Option<Group>,
    matched: Option<Rc<FxHashSet<Rc<str>>>>,
    teleports: bool,
    packs_only: bool,
}

impl Marks {
    pub fn appearance(&self, pin: &UserPin) -> (u32, Option<&Face>, bool) {
        (self.layers.color_of(pin), self.layers.face_of(pin), self.saved.found_mine(pin))
    }

    fn view(&self) -> &View {
        self.lens.of(&self.saved)
    }

    fn matches(&self, pin: &UserPin) -> bool {
        (!self.packs_only || pack_of(&pin.id).is_some())
            && self.scope.is_none_or(|scope| Some(scope) == self.layers.group_of(pin))
            && self.matched.as_ref().is_none_or(|matched| matched.contains(&pin.id))
            && (self.view().pins_shown() || pack_of(&pin.id).is_some() || self.layers.group_of(pin).is_some())
    }

    fn passes(&self, pin: &UserPin, found: bool, inspect: bool) -> bool {
        !filtered(self.view(), found, pin.position.is_some(), self.teleports)
            && (inspect || self.layers.group_of(pin).is_none_or(|at| !self.view().hides(&self.layers.group(at).id)))
    }

    pub(crate) fn shows(&self, pin: &UserPin) -> bool {
        self.matches(pin) && self.passes(pin, self.saved.found_mine(pin), false)
    }

    /// Snapshot in paint order before filtering, including packs that may be switched on later.
    pub fn inventory(&self, map: &Map) -> impl Iterator<Item = (&UserPin, u32, Option<Face>, bool)> {
        self.saved.inventory(map, &self.layers)
    }

    /// The selected mark draws last, regardless of its filters.
    pub fn order<'a>(&'a self, open: Option<&'a str>) -> impl DoubleEndedIterator<Item = &'a UserPin> {
        let saved = &self.saved;
        saved.pins().filter(move |pin| Some(&*pin.id) != open && self.shows(pin)).chain(open.and_then(|id| saved.pin(id)))
    }
}
