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

    fn pin(&self, id: &str) -> Option<&UserPin> {
        Some(&self.pins[self.slot(id)?])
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
        self.packs_on().flat_map(|pack| &pack.layer.pins).chain(self.my_pins())
    }

    pub fn pin(&self, id: &str) -> Option<&UserPin> {
        self.lookup_pin(id, !self.original)
    }

    /// Shared actions follow enabled packs, not this screen's temporary comparison.
    pub fn active_pin(&self, id: &str) -> Option<&UserPin> {
        self.lookup_pin(id, true)
    }

    fn lookup_pin(&self, id: &str, packs: bool) -> Option<&UserPin> {
        match pack_of(id) {
            None => self.mine.pin(id),
            Some(pack) if packs && self.pack_on(pack) => self.pack(pack)?.layer.pin(id),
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
    /// pack's), looking as it does (a pack's icon becomes one of My icons); a copy of the map's pin stands in for it too,
    /// and the user hides that one. Its id.
    pub fn adopt(&mut self, map: &Map, layers: &Layers, id: &str) -> Option<Rc<str>> {
        let pin = self.pin(id).filter(|_| pack_of(id).is_some())?.clone();
        let icon = match layers.face_of(&pin) {
            Some(Face::Mine(media)) => Some(self.add_icon(&media.clone())),
            Some(&Face::Map(at)) => match &layers.group(at).id {
                Link::Map(group) => Some(IconRef::Group(group.clone())),
                Link::Own(_) => None,
            },
            None => None,
        };
        if let Some(original) = pin.stands_for().filter(|original| map.pins.iter().any(|pin| pin.id == *original)) {
            self.set_hidden(original, true);
        }
        let group = pin.group.clone().filter(|group| matches!(group, Link::Map(_)));
        let at = model::Point { x: pin.at.0, y: pin.at.1 };
        let fresh = UserPin::new(at, pin.position, layers.color_of(&pin));
        let (name, description, media, origin) = (pin.name, pin.description, pin.media, pin.origin);
        Some(self.push(UserPin { name, description, group, icon, media, origin, ..fresh }))
    }
}

#[cfg(test)]
mod tests {
    use crate::map::state::{
        Layers, PackFile, PackInfo, PackShare, Saved, Tally,
        tests::{id, map, pin},
    };
    use model::Map;

    #[test]
    fn a_second_screen_can_pin_without_revealing_my_pins() {
        let mut saved = Saved::default();
        if saved.view().pins_shown() {
            saved.view_mut().toggle_pins();
        }
        let at = model::Point { x: 0.1, y: 0.8 };
        let id = saved.pin_quietly(at, Some([1., 2., 3.]), "Here".into());
        assert!(!saved.view().pins_shown());
        assert_eq!(saved.pin(&id).unwrap().position, Some([1., 2., 3.]));
        saved.add_pin(at, None, "Desktop".into(), None);
        assert!(saved.view().pins_shown());
    }

    #[test]
    fn marking_an_enabled_replacement_during_compare_survives_disabling_its_pack() {
        let map = Map { pins: vec![pin("chest")], ..map() };
        let mut author = Saved::default();
        author.clone_pin(&map, &map.pins[0]);
        let about = PackInfo { name: "Loot".into(), ..PackInfo::default() };
        let export = author.export(&id("m"), "Rivers", about, PackShare::default());
        let pack = PackFile::new(Default::default(), export.json, None, |_| None).unwrap();
        let mut saved = Saved::default();
        saved.add_pack(&map, &pack, false).unwrap();
        let copy = saved.pins().next().unwrap().id.clone();
        saved.set_original(true);
        assert!(saved.pin(&copy).is_none());
        assert!(saved.active_pin(&copy).is_some());
        assert!(saved.set_found_mine(&copy, true));
        assert!(!saved.set_found_mine(&copy, true));
        saved.set_original(false);
        saved.toggle_pack(&pack.about.id);
        assert!(saved.active_pin(&copy).is_none());
        assert!(!saved.set_found_mine(&copy, false));
        assert!(saved.found("chest"));
        assert_eq!(Layers::new(&map, &saved).total(), Tally { found: 1, total: 1 });
    }
}
