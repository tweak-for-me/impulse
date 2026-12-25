//! What a screen's list holds and counts: independent of folding, sorting, pagination and the camera.

use std::rc::Rc;

use rustc_hash::FxHashMap;

use super::Listing;
use crate::map::{
    Place, ProgressTally,
    state::{CurrentView, GroupDiff, Tally, UserPin, pack_of},
};

type Ids = Rc<[Rc<str>]>;

pub struct PackMembers {
    pub count: Tally,
    /// Its pins in no group.
    pub loose: Ids,
}

pub struct CategoryMembers {
    pub count: Tally,
    /// Its groups with a place in the list.
    pub visible: Rc<[usize]>,
    /// How many of its groups the filters show.
    pub shown: usize,
    pub diff: GroupDiff,
}

/// The listed places and what they count, by the rules every screen shares.
pub struct Counts {
    pub places: Vec<Place>,
    pub available: Tally,
    pub progress: Tally,
    pub groups: Vec<Vec<Tally>>,
}

pub struct Members {
    pub view: CurrentView,
    pub places: Rc<[Place]>,
    pub progress: Tally,
    pub groups: Vec<Vec<Tally>>,
    pub categories: Vec<CategoryMembers>,
    pub filtered: bool,
    /// The user's pins in no group.
    pub mine: Ids,
    pub packs: FxHashMap<String, PackMembers>,
    /// The map's places a pack or the user hides.
    pub hidden: Rc<[usize]>,
}

/// What only the desktop's sidebar breaks the list down by.
#[derive(Default)]
struct Detail<'a> {
    hidden: Vec<usize>,
    mine: Vec<Rc<str>>,
    packs: FxHashMap<&'a str, (Tally, Vec<Rc<str>>)>,
}

impl<'a> Detail<'a> {
    fn add(&mut self, pin: &'a UserPin, found: bool, grouped: bool) {
        let loose = match pack_of(&pin.id) {
            Some(pack) => {
                let (count, loose) = self.packs.entry(pack).or_default();
                count.add(found);
                loose
            }
            None => &mut self.mine,
        };
        if !grouped {
            loose.push(pin.id.clone());
        }
    }
}

impl<'a> Listing<'a> {
    /// A pass over every pin: all a phone's list needs of it.
    pub(crate) fn counts(&self) -> Counts {
        self.walk(None)
    }

    pub fn members(&self) -> Members {
        let (map, saved, layers) = (self.map, self.saved, self.layers);
        let mut detail = Detail::default();
        let counts = self.walk(Some(&mut detail));
        let view = self.view();
        let categories = layers
            .categories
            .iter()
            .zip(&counts.groups)
            .map(|(category, counts)| CategoryMembers {
                count: counts.iter().sum(),
                visible: (0..counts.len()).filter(|&i| counts[i].total > 0).collect(),
                shown: category.groups.iter().filter(|group| !view.hides(&group.id)).count(),
                diff: category.groups.iter().map(|group| &group.diff).sum(),
            })
            .collect();
        let packs =
            detail.packs.into_iter().map(|(id, (count, loose))| (id.to_owned(), PackMembers { count, loose: loose.into() })).collect();
        Members {
            view: saved.current_of(view, map, layers, self.teleports),
            places: counts.places.into(),
            progress: counts.progress,
            groups: counts.groups,
            categories,
            filtered: self.search.searching()
                || view.filters.found_only
                || view.filters.unfound_only
                || view.filters.teleport_only && self.teleports
                || layers.groups().any(|group| view.hides(&group.id)),
            mine: detail.mine.into(),
            packs,
            hidden: detail.hidden.into(),
        }
    }

    fn walk(&self, mut detail: Option<&mut Detail<'a>>) -> Counts {
        let groups = self.layers.categories.iter().map(|category| vec![Tally::default(); category.groups.len()]).collect();
        let mut counts = Counts { places: Vec::new(), available: Tally::default(), progress: Tally::default(), groups };
        let mut progress = ProgressTally::default();
        self.walk_map(&mut counts, &mut progress, detail.as_deref_mut());
        self.walk_own(&mut counts, &mut progress, detail);
        counts.progress = progress.tally;
        counts
    }

    fn walk_map(&self, counts: &mut Counts, progress: &mut ProgressTally<'a>, mut detail: Option<&mut Detail<'a>>) {
        let inspect = self.search.scope.is_some();
        for (index, pin) in self.map.pins.iter().enumerate() {
            let hides = self.layers.hides(index);
            if let Some(detail) = detail.as_deref_mut().filter(|_| hides) {
                detail.hidden.push(index);
            }
            if !self.matches(index) {
                continue;
            }
            let found = self.saved.found(&pin.id);
            if !hides {
                counts.available.add(found);
            }
            if !self.passes(index, found, inspect) {
                continue;
            }
            // A scoped desktop list can inspect a replaced pin, but never counts it.
            if !hides {
                counts.groups[pin.group.0][pin.group.1].add(found);
                progress.add(Some(&pin.id), found);
            }
            counts.places.push(Place::Map(index));
        }
    }

    /// The user's pins and the packs'.
    fn walk_own(&self, counts: &mut Counts, progress: &mut ProgressTally<'a>, mut detail: Option<&mut Detail<'a>>) {
        let (marks, inspect) = (self.marks(), self.search.scope.is_some());
        for pin in self.saved.pins().filter(|pin| marks.matches(pin)) {
            let found = self.saved.found_mine(pin);
            counts.available.add(found);
            if !marks.passes(pin, found, inspect) {
                continue;
            }
            progress.add(pin.stands_for(), found);
            let group = self.layers.group_of(pin);
            if let Some((category, slot)) = group {
                counts.groups[category][slot].add(found);
            }
            if let Some(detail) = detail.as_deref_mut() {
                detail.add(pin, found, group.is_some());
            }
            counts.places.push(Place::Mine(pin.id.clone()));
        }
    }
}
