//! Membership is independent of folding, sorting, pagination and the camera.

use std::{cell::Cell, rc::Rc};

use client::map::state::{CurrentView, GroupDiff, Tally, pack_of};
use model::Map;
use rustc_hash::{FxHashMap, FxHashSet};
use tweak_ui::widgets::Check;

use crate::map::board::{Board, Place};

type Ids = Rc<[Rc<str>]>;

pub(super) struct PackMatches {
    pub count: Tally,
    pub loose: Ids,
}

pub(super) struct Category {
    pub count: Tally,
    pub visible: Rc<[usize]>,
    pub check: Check,
    pub diff: GroupDiff,
}

pub(super) struct Results {
    pub view: CurrentView,
    pub places: Rc<[Place]>,
    pub progress: Tally,
    pub groups: Vec<Vec<Tally>>,
    pub categories: Vec<Category>,
    pub filtered: bool,
    pub mine: Ids,
    pub packs: FxHashMap<String, PackMatches>,
    pub hidden: Rc<[usize]>,
    pub current: Cell<Option<Option<usize>>>,
}

impl Results {
    pub fn new(map: &Map, board: &Board) -> Self {
        let scoped = board.scope().is_some();
        let mut groups: Vec<_> = board.layers.categories.iter().map(|c| vec![Tally::default(); c.groups.len()]).collect();
        let mut progress = client::map::state::ProgressTally::default();
        let mut places = Vec::new();
        let mut hidden = Vec::new();
        for (i, pin) in map.pins.iter().enumerate() {
            if board.layers.hides(i) {
                hidden.push(i);
                // A pack's replacements remain inspectable, but are never bulk targets.
                if scoped && board.listed(map, i) {
                    places.push(Place::Map(i));
                }
                continue;
            }
            if !board.listed(map, i) {
                continue;
            }
            let found = board.saved.found(&pin.id);
            groups[pin.group.0][pin.group.1].add(found);
            progress.add(Some(&pin.id), found);
            places.push(Place::Map(i));
        }
        let marks = board.marks(map);
        let mut mine = Vec::new();
        let mut packs = FxHashMap::<&str, (Tally, Vec<Rc<str>>)>::default();
        for pin in board.saved.pins().filter(|pin| marks.listed(pin)) {
            let found = board.saved.found_mine(pin);
            progress.add(pin.stands_for(), found);
            let group = board.layers.group_of(pin);
            if let Some((category, slot)) = group {
                groups[category][slot].add(found);
            }
            if let Some(id) = pack_of(&pin.id) {
                let (count, loose) = packs.entry(id).or_default();
                count.add(found);
                if group.is_none() {
                    loose.push(pin.id.clone());
                }
            } else if group.is_none() {
                mine.push(pin.id.clone());
            }
            places.push(Place::Mine(pin.id.clone()));
        }
        let packs = packs.into_iter().map(|(id, (count, loose))| (id.to_owned(), PackMatches { count, loose: loose.into() })).collect();
        let view = board.saved.view();
        let filters = &view.filters;
        let mut filtered = board.searching() || filters.found_only || filters.unfound_only || filters.teleport_only && board.teleports(map);
        let categories = board
            .layers
            .categories
            .iter()
            .zip(&groups)
            .map(|(category, counts)| {
                let shown = category.groups.iter().filter(|group| !view.hides(&group.id)).count();
                filtered |= shown != category.groups.len();
                Category {
                    count: counts.iter().sum(),
                    visible: (0..counts.len()).filter(|&i| counts[i].total > 0).collect(),
                    check: super::tri(shown, category.groups.len()),
                    diff: category.groups.iter().map(|group| &group.diff).sum(),
                }
            })
            .collect();
        Self {
            view: board.saved.current(map, &board.layers, board.teleports(map)),
            places: places.into(),
            progress: progress.tally,
            groups,
            categories,
            filtered,
            mine: mine.into(),
            packs,
            hidden: hidden.into(),
            current: Cell::default(),
        }
    }

    pub fn selected(&self, board: &Board, pins: &Ids) -> Option<usize> {
        let open = board.mark.as_ref()?;
        let at = match self.current.get() {
            Some(at) => at,
            None => {
                let list = match pack_of(open) {
                    Some(pack) => &self.packs.get(pack)?.loose,
                    None => &self.mine,
                };
                let at = list.iter().position(|id| id == open);
                self.current.set(Some(at));
                at
            }
        }?;
        (pins.get(at) == Some(open)).then_some(at)
    }

    /// Copies and their original share a found mark. Deduplicate after filtering, not before.
    pub fn changes(&self, map: &Map, board: &Board, within: Option<(usize, Option<usize>)>, on: bool) -> Vec<Place> {
        let mut seen = FxHashSet::default();
        self.places
            .iter()
            .filter(|place| {
                let (group, original) = match place {
                    Place::Map(i) => {
                        if board.layers.hides(*i) {
                            return false;
                        }
                        let pin = &map.pins[*i];
                        (Some(pin.group), Some(pin.id.as_str()))
                    }
                    Place::Mine(id) => {
                        let Some(pin) = board.saved.pin(id) else { return false };
                        (board.layers.group_of(pin), pin.stands_for())
                    }
                };
                within.is_none_or(|(category, slot)| group.is_some_and(|(c, g)| category == c && slot.is_none_or(|s| s == g)))
                    && board.is_found(map, place) != on
                    && original.is_none_or(|id| seen.insert(id))
            })
            .cloned()
            .collect()
    }
}
