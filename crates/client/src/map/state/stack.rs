//! What shows: My map, then each pack that is on, by id. A pack's records are named `<pack id>/<its id>` in memory
//! (their links and its views too), so they sit among My map's under keys of their own; only My map's are ever changed.

use std::rc::Rc;

use model::Map;

use super::{
    Face, IconRef, Layers, Link, OwnCategory, OwnGroup, OwnIcon, Pack, Preset, Saved, SavedView, UserPin,
    records::{flip, is_on, live},
};

/// The pack whose record `id` is, by its id; `None`: My map's.
pub fn pack_of(id: &str) -> Option<&str> {
    id.split_once('/').map(|(pack, _)| pack)
}

/// Pack `pack`'s record `id` as kept in memory.
pub(super) fn key(pack: &str, id: &str) -> String {
    format!("{pack}/{id}")
}

impl Link {
    /// The pack whose group or category it names.
    pub fn pack(&self) -> Option<&str> {
        if let Link::Own(id) = self { pack_of(id) } else { None }
    }

    /// The id of My map's group or category it names.
    pub fn mine(&self) -> Option<&str> {
        match self {
            Link::Own(id) if pack_of(id).is_none() => Some(id),
            _ => None,
        }
    }
}

impl Pack {
    /// Its records under keys of their own (`pack_of` tells them), its badge.
    pub(super) fn scoped(mut self) -> Self {
        let id = self.about.id.clone();
        let key = |own: &str| key(&id, own);
        let link = |link: &mut Link| {
            if let Link::Own(own) = link {
                *own = key(own);
            }
        };
        let icon = |icon: &mut IconRef| {
            if let IconRef::Own(own) = icon {
                *own = key(own).into();
            }
        };
        let layer = &mut self.layer;
        layer.slots.take();
        layer.categories.iter_mut().for_each(|category| category.id = key(&category.id).into());
        layer.icons.iter_mut().for_each(|each| each.id = key(&each.id).into());
        for group in &mut layer.groups {
            group.id = key(&group.id).into();
            link(&mut group.category);
            group.icon.as_mut().map(icon);
        }
        for pin in &mut layer.pins {
            pin.id = key(&pin.id).into();
            pin.group.as_mut().map(link);
            pin.icon.as_mut().map(icon);
        }
        for view in &mut self.views {
            view.id = key(&view.id);
            view.filters.hidden_mine = view.filters.hidden_mine.iter().map(|own| key(own)).collect();
        }
        self.badge = initials(&self.about.name).into();
        self
    }

    /// Its pins, as kept in memory.
    pub fn pins(&self) -> &[UserPin] {
        &self.layer.pins
    }

    /// The author's views, as kept in memory.
    pub fn views(&self) -> &[SavedView] {
        &self.views
    }
}

/// Up to two letters: the first of the first two words.
fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|word| word.chars().next()).take(2).flat_map(char::to_uppercase).collect()
}

impl Preset {
    pub(super) fn slot(&self, id: &str) -> Option<usize> {
        let slots = self.slots.get_or_init(|| {
            Rc::new(self.pins.iter().enumerate().rev().filter(|(_, pin)| !pin.deleted).map(|(at, pin)| (pin.id.clone(), at)).collect())
        });
        let at = *slots.get(id)?;
        self.pins.get(at).filter(|pin| !pin.deleted && &*pin.id == id).map(|_| at)
    }

    fn numbered_pin(&self, id: &str) -> Option<(usize, &UserPin)> {
        let at = self.slot(id)?;
        Some((at + 1, &self.pins[at]))
    }
}

impl Saved {
    /// Every pack taken in, on or off, by id.
    pub fn packs(&self) -> &[Rc<Pack>] {
        &self.packs
    }

    pub fn pack(&self, id: &str) -> Option<&Rc<Pack>> {
        let at = self.packs.binary_search_by(|pack| pack.about.id.as_str().cmp(id)).ok()?;
        self.packs.get(at)
    }

    /// The packs that are on, by id; none while ORIGINAL.
    pub fn packs_on(&self) -> impl DoubleEndedIterator<Item = &Pack> {
        self.packs.iter().filter(|pack| !self.original && self.pack_on(&pack.about.id)).map(|pack| &**pack)
    }

    /// ORIGINAL while comparing: the map as no pack changes it, the packs' switches as they were.
    pub fn set_original(&mut self, original: bool) {
        self.original = original;
    }

    pub fn original(&self) -> bool {
        self.original
    }

    /// Other views follow the enabled packs even during a desktop comparison.
    pub fn effective(mut self: Rc<Self>) -> Rc<Self> {
        if self.original {
            Rc::make_mut(&mut self).original = false;
        }
        self
    }

    /// On this device.
    pub fn pack_on(&self, id: &str) -> bool {
        !self.view.hidden_presets.contains(id)
    }

    /// Turned off, a view of its own on is no longer on; the filters stay.
    pub fn toggle_pack(&mut self, id: &str) {
        let view = self.view.get_mut();
        if !view.hidden_presets.remove(id) {
            view.hidden_presets.insert(id.to_owned());
            if view.active.as_deref().and_then(pack_of) == Some(id) {
                view.active = None;
            }
        }
    }

    /// The pins that show, bottom to top: the packs', by pack, then My map's; each oldest first.
    pub fn pins(&self) -> impl DoubleEndedIterator<Item = &UserPin> {
        self.stacked(self.packs_on())
    }

    fn stacked<'a>(&'a self, packs: impl DoubleEndedIterator<Item = &'a Pack>) -> impl DoubleEndedIterator<Item = &'a UserPin> {
        packs.flat_map(Pack::pins).chain(self.my_pins())
    }

    pub(in crate::map) fn inventory(&self, map: &Map, layers: &Rc<Layers>) -> impl Iterator<Item = (&UserPin, u32, Option<Face>, bool)> {
        let layers = if self.packs.iter().any(|pack| self.original || !self.pack_on(&pack.about.id)) {
            let mut all = self.clone();
            all.original = false;
            all.view.get_mut().hidden_presets.clear();
            Rc::new(Layers::layout(map, &all))
        } else {
            layers.clone()
        };
        self.stacked(self.packs.iter().map(AsRef::as_ref))
            .map(move |pin| (pin, layers.color_of(pin), layers.face_of(pin).cloned(), self.found_mine(pin)))
    }

    pub fn pin(&self, id: &str) -> Option<&UserPin> {
        self.numbered_pin(id).map(|(_, pin)| pin)
    }

    /// Deleted pins keep their slots when another is appended.
    pub fn next_pin_number(&self) -> usize {
        self.mine.pins.len() + 1
    }

    /// The pin's number in its own layer, independent of search, groups and distance.
    pub fn numbered_pin(&self, id: &str) -> Option<(usize, &UserPin)> {
        if self.original { self.mine.numbered_pin(id) } else { self.enabled_layer(id)?.numbered_pin(id) }
    }

    /// A comparison changes what the desktop shows, not the places other screens can act on.
    pub(in crate::map) fn enabled_pin(&self, id: &str) -> Option<&UserPin> {
        self.enabled_layer(id)?.numbered_pin(id).map(|(_, pin)| pin)
    }

    fn enabled_layer(&self, id: &str) -> Option<&Preset> {
        match pack_of(id) {
            None => Some(&self.mine),
            Some(pack) if self.pack_on(pack) => Some(&self.pack(pack)?.layer),
            Some(_) => None,
        }
    }

    /// My map's pins, oldest first.
    pub fn my_pins(&self) -> impl DoubleEndedIterator<Item = &UserPin> {
        live(&self.mine.pins)
    }

    pub fn categories(&self) -> impl Iterator<Item = &OwnCategory> {
        live(&self.mine.categories).chain(self.packs_on().flat_map(|pack| &pack.layer.categories))
    }

    pub fn groups(&self) -> impl Iterator<Item = &OwnGroup> {
        live(&self.mine.groups).chain(self.packs_on().flat_map(|pack| &pack.layer.groups))
    }

    pub fn icons(&self) -> impl Iterator<Item = &OwnIcon> {
        self.my_icons().chain(self.packs_on().flat_map(|pack| &pack.layer.icons))
    }

    /// Oldest first.
    pub fn my_icons(&self) -> impl Iterator<Item = &OwnIcon> {
        live(&self.mine.icons)
    }

    /// The packs on that hide the map's pin `id`.
    pub fn hidden_by(&self, id: &str) -> impl Iterator<Item = &Pack> {
        self.packs_on().filter(move |pack| pack.hidden.contains(id))
    }

    /// Whether the map's pin `id` is hidden: by the user, or by a pack on unless the user shows it anyway.
    pub fn hides(&self, id: &str) -> bool {
        self.hidden(id) || self.pack_hides(id)
    }

    /// Whether a pack on hides the map's pin `id` and the user does not show it anyway.
    pub fn pack_hides(&self, id: &str) -> bool {
        !is_on(&self.progress.shown, id) && self.hidden_by(id).next().is_some()
    }

    /// SHOW ANYWAY: the map's pin `id` shows, whoever hides it; the user's own HIDE hides it again.
    pub fn show_anyway(&mut self, id: &str) {
        self.set_hidden(id, false);
        if !is_on(&self.progress.shown, id) {
            flip(&mut self.progress.get_mut().shown, id);
        }
    }

    /// MAKE MY OWN COPY of a pack's pin `id`: one of My map's, in the map's group it is in (a pack's group stays the
    /// pack's), looking as it does (a pack's icon becomes one of My icons). In place of the map's pin, it is so for the
    /// user too, who hides that one: the user's own there already is kept. Its id.
    pub fn adopt(&mut self, map: &Map, layers: &Layers, id: &str) -> Option<Rc<str>> {
        let pin = self.pin(id).filter(|_| pack_of(id).is_some())?.clone();
        if let Some(original) = pin.stands_for() {
            if map.pins.iter().any(|pin| pin.id == original) {
                self.set_hidden(original, true);
            }
            if let Some(mine) = self.override_of(original) {
                return Some(mine);
            }
        }
        let icon = match layers.face_of(&pin) {
            Some(Face::Mine(media)) => Some(self.add_icon(&media.clone())),
            Some(&Face::Map(at)) => match &layers.group(at).id {
                Link::Map(group) => Some(IconRef::Group(group.clone())),
                Link::Own(_) => None,
            },
            None => None,
        };
        let color = layers.color_of(&pin);
        let group = pin.group.filter(|group| matches!(group, Link::Map(_)));
        Some(self.push(UserPin { color, group, icon, ..pin }))
    }
}
