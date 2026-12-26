//! The map's categories and groups with the user's own and the packs' among them, counted: what the tree, the lists and
//! the stage show. The map's keep their indexes, My map's come after them, then the packs'; made again on every change
//! of the state.

use std::{collections::hash_map::Entry, iter::Sum, rc::Rc};

use model::Map;
use rustc_hash::FxHashMap as HashMap;

use super::{IconRef, Link, OwnCategory, Saved, UserPin, pack_of};

#[derive(Default)]
pub struct Layers {
    pub categories: Vec<Category>,
    /// Every group by its link.
    at: HashMap<Link, (usize, usize)>,
    faces: HashMap<IconRef, Face>,
    /// Each pack's pins as counted, and the map's it hides now, by pack id.
    pub packs: HashMap<Rc<str>, Tally>,
    pub pack_hides: HashMap<Rc<str>, usize>,
    /// Who hides each of the map's pins (`Saved::hides`), by index.
    hidden: Vec<Hide>,
}

/// Who hides a map's pin: the user, whoever else does, else a pack on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hide {
    No,
    User,
    Packs,
}

/// What the packs on change of a group: their pins in it, and its own pins they hide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupDiff {
    pub added: usize,
    pub hidden: usize,
}

impl<'a> Sum<&'a GroupDiff> for GroupDiff {
    fn sum<I: Iterator<Item = &'a GroupDiff>>(diffs: I) -> Self {
        diffs.fold(GroupDiff::default(), |sum, diff| GroupDiff { added: sum.added + diff.added, hidden: sum.hidden + diff.hidden })
    }
}

/// A group's pins as counted, and those found.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Tally {
    pub found: usize,
    pub total: usize,
}

impl Tally {
    pub(crate) fn add(&mut self, found: bool) {
        self.total += 1;
        self.found += usize::from(found);
    }
}

impl<'a> Sum<&'a Tally> for Tally {
    fn sum<I: Iterator<Item = &'a Tally>>(tallies: I) -> Self {
        tallies.fold(Self::default(), |sum, tally| Self { found: sum.found + tally.found, total: sum.total + tally.total })
    }
}

/// What a group or a pin wears: a built-in group's icon by the group's place, or one of My icons by its file's name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Map((usize, usize)),
    Mine(Rc<str>),
}

pub struct Category {
    /// A map's category without an id holds no group of the user's.
    pub id: Link,
    pub name: String,
    pub color: u32,
    pub groups: Vec<Group>,
}

pub struct Group {
    pub id: Link,
    pub name: String,
    pub color: u32,
    pub tally: Tally,
    /// Holds a pin of My map's.
    pub mine: bool,
    /// `None`: the default mark.
    pub face: Option<Face>,
    pub diff: GroupDiff,
}

impl Group {
    fn new(id: Link, name: &str, color: u32, face: Option<Face>) -> Self {
        Self { id, name: name.to_owned(), color, tally: Tally::default(), mine: false, face, diff: GroupDiff::default() }
    }
}

impl Category {
    fn of_map(index: usize, category: &model::Category) -> Self {
        let groups = category.groups.iter().enumerate().map(|(slot, group)| {
            let face = group.icon.as_ref().map(|_| Face::Map((index, slot)));
            Group::new(Link::Map(group.id.clone()), &group.name, category.color, face)
        });
        Self { id: Link::Map(category.id.clone()), name: category.name.clone(), color: category.color, groups: groups.collect() }
    }

    /// One of the user's or a pack's: its groups come after (`Layers::add_groups`).
    fn own(category: &OwnCategory) -> Self {
        Self { id: Link::Own(category.id.to_string()), name: category.name.clone(), color: category.color, groups: Vec::new() }
    }

    /// My map's, or the map's with an id: one without has nothing a group of the user's could keep pointing at; a
    /// pack's is the pack's.
    pub fn takes_groups(&self) -> bool {
        self.id.pack().is_none() && self.id != Link::Map(String::new())
    }
}

impl Layers {
    pub fn new(map: &Map, saved: &Saved) -> Self {
        let mut layers = Self::for_listing(map, saved);
        layers.count(map, saved);
        layers
    }

    /// A screen which counts its own results needs no desktop totals or pack differences.
    pub(crate) fn for_listing(map: &Map, saved: &Saved) -> Self {
        let mut layers = Self::layout(map, saved);
        layers.hidden = map
            .pins
            .iter()
            .map(|pin| match (saved.hidden(&pin.id), saved.pack_hides(&pin.id)) {
                (true, _) => Hide::User,
                (false, true) => Hide::Packs,
                (false, false) => Hide::No,
            })
            .collect();
        layers
    }

    pub(super) fn layout(map: &Map, saved: &Saved) -> Self {
        let mapped = map.categories.iter().enumerate().map(|(index, category)| Category::of_map(index, category));
        let categories: Vec<Category> = mapped.chain(saved.categories().map(Category::own)).collect();
        let at = categories
            .iter()
            .enumerate()
            .flat_map(|(index, category)| category.groups.iter().enumerate().map(move |(slot, group)| (group.id.clone(), (index, slot))))
            .collect();
        let mut layers = Self { categories, at, ..Self::default() };
        layers.add_faces(saved);
        layers.add_groups(saved);
        layers
    }

    /// What a group or a pin can wear: the icons of the map's groups, then the user's and the packs'.
    fn add_faces(&mut self, saved: &Saved) {
        for (id, &at) in &self.at {
            if let (Link::Map(id), Some(face)) = (id, &self.group(at).face) {
                self.faces.insert(IconRef::Group(id.clone()), face.clone());
            }
        }
        for icon in saved.icons() {
            self.faces.entry(IconRef::Own(icon.id.clone())).or_insert_with(|| Face::Mine(icon.media.clone()));
        }
    }

    /// The user's groups and the packs', each in its category. One whose category is gone waits, its pins among the
    /// ungrouped, for a copy of the map that has it again.
    fn add_groups(&mut self, saved: &Saved) {
        // A pack's group keys only its own pack's categories.
        let homes: HashMap<Link, usize> = (self.categories.iter().enumerate())
            .filter(|(_, category)| category.id != Link::Map(String::new()))
            .map(|(index, category)| (category.id.clone(), index))
            .collect();
        for own in saved.groups() {
            let Some(&home) = homes.get(&own.category) else { continue };
            let category = &mut self.categories[home];
            let face = own.icon.as_ref().and_then(|icon| self.faces.get(icon)).cloned();
            let id = Link::Own(own.id.to_string());
            self.at.insert(id.clone(), (home, category.groups.len()));
            category.groups.push(Group::new(id, &own.name, own.color.unwrap_or(category.color), face));
        }
    }

    /// An editor can preview an upload before the next recount.
    pub fn resolve(&self, icon: &IconRef, saved: &Saved) -> Option<Face> {
        self.faces.get(icon).cloned().or_else(|| {
            let IconRef::Own(id) = icon else { return None };
            saved.icons().find(|icon| icon.id == *id).map(|icon| Face::Mine(icon.media.clone()))
        })
    }

    /// A place counts once: a copy in a group there, in place of its original, shown again or not; a copy of no group
    /// (or of one gone) through its original, hidden too; any other hidden pin of the map not at all. Of copies of one
    /// pin, the one drawn on top counts.
    fn count(&mut self, map: &Map, saved: &Saved) {
        self.packs = saved.packs_on().map(|pack| (pack.about.id.as_str().into(), Tally::default())).collect();
        self.pack_hides = self.packs.keys().map(|id| (id.clone(), 0)).collect();
        let copied = self.count_own(saved);
        for (index, pin) in map.pins.iter().enumerate() {
            if self.hidden[index] == Hide::Packs {
                self.group_mut(pin.group).diff.hidden += 1;
                for pack in saved.hidden_by(&pin.id) {
                    if let Some(count) = self.pack_hides.get_mut(pack.about.id.as_str()) {
                        *count += 1;
                    }
                }
            }
            if copied.get(pin.id.as_str()).map_or(self.hidden[index] == Hide::No, |&grouped| !grouped) {
                self.group_mut(pin.group).tally.add(saved.found(&pin.id));
            }
        }
    }

    /// The user's pins and the packs'. Each original with a copy: whether the copy on top is in a group.
    fn count_own<'a>(&mut self, saved: &'a Saved) -> HashMap<&'a str, bool> {
        let mut copied = HashMap::default();
        for pin in saved.pins().rev() {
            let (at, found, pack) = (self.group_of(pin), saved.found_mine(pin), pack_of(&pin.id));
            if let Some(tally) = pack.and_then(|pack| self.packs.get_mut(pack)) {
                tally.add(found);
                if let Some(at) = at {
                    self.group_mut(at).diff.added += 1;
                }
            }
            if let Some(original) = pin.stands_for() {
                let Entry::Vacant(slot) = copied.entry(original) else { continue };
                slot.insert(at.is_some());
            }
            if let Some(at) = at {
                let group = self.group_mut(at);
                group.tally.add(found);
                group.mine |= pack.is_none();
            }
        }
        copied
    }

    pub fn group(&self, (category, slot): (usize, usize)) -> &Group {
        &self.categories[category].groups[slot]
    }

    fn group_mut(&mut self, (category, slot): (usize, usize)) -> &mut Group {
        &mut self.categories[category].groups[slot]
    }

    /// Every group, the map's and the user's.
    pub fn groups(&self) -> impl Iterator<Item = &Group> {
        self.categories.iter().flat_map(|category| &category.groups)
    }

    /// Group `id`'s category and place in it.
    pub fn at(&self, id: &Link) -> Option<(usize, usize)> {
        self.at.get(id).copied()
    }

    /// The group a pin of the user's is in; `None`: of no group, or of one gone.
    pub fn group_of(&self, pin: &UserPin) -> Option<(usize, usize)> {
        self.at(pin.group.as_ref()?)
    }

    /// Whether the map's pin `index` is hidden, by the user or a pack.
    pub fn hides(&self, index: usize) -> bool {
        self.hidden[index] != Hide::No
    }

    pub fn hider(&self, index: usize) -> Hide {
        self.hidden[index]
    }

    /// A pin of the user's wears its own icon, else its group's.
    pub fn face_of(&self, pin: &UserPin) -> Option<&Face> {
        pin.icon.as_ref().and_then(|icon| self.faces.get(icon)).or_else(|| self.group(self.group_of(pin)?).face.as_ref())
    }

    /// A pin of the user's in a group takes its color.
    pub fn color_of(&self, pin: &UserPin) -> u32 {
        self.group_of(pin).map_or(pin.color, |at| self.group(at).color)
    }
}
