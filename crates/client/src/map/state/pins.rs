//! The user's own pins, in `presets/mine.json`: made by hand, in place of the map's, or imported.

use std::rc::Rc;

use model::{Map, Pin, Places, Point};
use serde::{Deserialize, Serialize};

use super::{
    IconRef, Link, Saved, pack_of, palette,
    records::{delete, stamp, touch},
};
use crate::{map::plane, storage};

#[derive(Serialize, Deserialize)]
pub(super) struct TiedPosition {
    game: String,
    position: [f64; 3],
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct UserPin {
    pub id: Rc<str>,
    /// The picture point, shared across games.
    pub at: (f64, f64),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) position: Option<[f64; 3]>,
    // Older builds must drop the coordinates along with the game, never keep them as untagged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) tied_position: Option<Rc<TiedPosition>>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Its color without a group; in one, the group's.
    pub color: u32,
    /// `None`, or a group gone: MY PINS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Link>,
    /// `None`: its group's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconRef>,
    /// Its pictures and clips, as `map::media` names them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    /// Imported: its id in the user's account at the map's source. A field of its own, so older builds still read the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// `stamp`s: the order pins show in, and which copy of a pin wins.
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub updated: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

/// Where a user's pin came from, when not made by hand.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// In place of the map's pin of this id: that one is hidden and found through this one. Older builds read `clone`.
    #[serde(rename = "clone")]
    Override(String),
}

impl UserPin {
    pub(super) fn new(at: Point, position: Option<(&Map, [f64; 3])>, color: u32) -> Self {
        let mut pin = Self { color, ..Self::default() };
        pin.place(at, position);
        pin
    }

    pub(super) fn place(&mut self, at: Point, position: Option<(&Map, [f64; 3])>) {
        self.at = (at.x, at.y);
        (self.position, self.tied_position) = match position {
            Some((map, position)) => match &map.tied_to {
                Some(game) => (None, Some(Rc::new(TiedPosition { game: game.clone(), position }))),
                None => (Some(position), None),
            },
            None => (None, None),
        };
    }

    /// Untagged positions predate ties or belong to the map's only game.
    pub fn position_on(&self, map: &Map) -> Option<[f64; 3]> {
        match &self.tied_position {
            Some(tied) => (map.tied_to.as_ref() == Some(&tied.game)).then_some(tied.position),
            None => self.position,
        }
    }

    /// Reimporting a picture cannot replace a position measured in the game.
    pub(super) fn moved_at_source(&self, map: &Map, at: Point, position: Option<[f64; 3]>) -> bool {
        self.tied_position.is_none() && (self.at != (at.x, at.y) || self.position_on(map) != position)
    }

    pub(super) fn valid_location(&self) -> bool {
        let position = match (&self.tied_position, self.position) {
            (Some(tied), None) if !tied.game.is_empty() => Some(tied.position),
            (None, position) => position,
            _ => return false,
        };
        self.at.0.is_finite() && self.at.1.is_finite() && position.into_iter().flatten().all(f64::is_finite)
    }

    /// The map's pin this one stands in for.
    pub fn stands_for(&self) -> Option<&str> {
        match &self.origin {
            Some(Origin::Override(id)) => Some(id),
            None => None,
        }
    }

    /// The map's pin whose picture and clip it shows: the one it stands in for, while it has none of its own.
    pub fn media_from(&self) -> Option<&str> {
        self.stands_for().filter(|_| self.media.is_empty())
    }

    /// Mending a tie moves the drawing, not the place in the game.
    pub fn drawn_on(&self, map: &Map) -> Point {
        let at = plane(self.at);
        match &map.frame {
            Some(frame) if map.places == Places::Camera => frame.lies(at, self.position_on(map)),
            _ => at,
        }
    }
}

/// A change of a user's pin; its id, stamps and tombstone stay `Saved`'s.
pub enum PinEdit {
    Name(String),
    Description(String),
    Color(u32),
    /// A kept `map::media` name, once.
    AddMedia(String),
    RemoveMedia(String),
    /// `None`: MY PINS, the pins of no group.
    Group(Option<Link>),
    /// `None`: its group's.
    Icon(Option<IconRef>),
}

impl Saved {
    /// A picture point alone, or also the position and the map it was measured on.
    pub fn add_pin(&mut self, at: Point, position: Option<(&Map, [f64; 3])>, name: String, group: Option<Link>) -> Rc<str> {
        let color = palette(self.my_pins().count());
        let group = group.filter(|group| group.pack().is_none());
        self.push(UserPin { name, group, ..UserPin::new(at, position, color) })
    }

    /// The user's pin in place of `map`'s `pin`, which hides: the one there is, else a new one like it in its group. Its id.
    pub fn override_pin(&mut self, map: &Map, pin: &Pin) -> Rc<str> {
        self.set_hidden(&pin.id, true);
        if let Some(mine) = self.override_of(&pin.id) {
            return mine;
        }
        let (name, description, origin) = (pin.name.clone(), pin.description.clone(), Some(Origin::Override(pin.id.clone())));
        let category = &map.categories[pin.group.0];
        let group = Some(Link::Map(category.groups[pin.group.1].id.clone()));
        self.push(UserPin { name, description, group, origin, ..UserPin::new(pin.at, pin.position.map(|p| (map, p)), category.color) })
    }

    pub(super) fn override_of(&self, original: &str) -> Option<Rc<str>> {
        self.my_pins().rev().find(|pin| pin.stands_for() == Some(original)).map(|pin| pin.id.clone())
    }

    pub(super) fn push(&mut self, mut pin: UserPin) -> Rc<str> {
        let id: Rc<str> = storage::random_hex::<16>().into();
        let now = stamp(0);
        (pin.id, pin.created, pin.updated) = (id.clone(), now, now);
        let loose = pin.group.is_none();
        let mine = self.mine.get_mut();
        if let Some(slots) = mine.slots.get_mut() {
            Rc::make_mut(slots).insert(id.clone(), mine.pins.len());
        }
        mine.pins.push(pin);
        // MY PINS shows the new one; a pin in a group shows with it.
        if loose && !self.view.pins_shown() {
            self.view.get_mut().toggle_pins();
        }
        id
    }

    pub fn place_pin(&mut self, id: &str, position: [f64; 3], map: &Map) {
        let Some(frame) = &map.frame else { return };
        self.touch_pin(id, |pin| pin.place(frame.to_map(position), Some((map, position))));
    }

    /// Publish the new state only after the move or deletion reaches disk. A failed draft is retryable.
    pub fn finish_pin(&self, id: &str, map: &Map, position: Option<[f64; 3]>) -> anyhow::Result<Self> {
        anyhow::ensure!(self.mine.slot(id).is_some(), "pin no longer exists");
        let mut next = self.clone();
        if let Some(at) = position {
            anyhow::ensure!(map.frame.is_some() && at.into_iter().all(f64::is_finite), "invalid pin position");
            next.place_pin(id, at, map);
        } else {
            next.delete_pin(id);
        }
        next.mine.try_flush()?;
        Ok(next)
    }

    /// A drag keeps only a height known in this game.
    pub fn move_pin(&mut self, id: &str, at: Point, map: &Map) {
        self.touch_pin(id, |pin| {
            let position = pin.position_on(map).zip(map.frame.as_ref()).map(|(position, frame)| frame.to_game(at, frame.height(position)));
            pin.place(at, position.map(|p| (map, p)));
        });
    }

    /// A pack's group or icon is never one of My map's: a pack may go.
    pub fn edit_pin(&mut self, id: &str, edit: PinEdit) {
        self.touch_pin(id, |pin| match edit {
            PinEdit::Name(name) => pin.name = name,
            PinEdit::Description(text) => pin.description = text,
            PinEdit::Color(color) => pin.color = color,
            PinEdit::AddMedia(name) if !pin.media.contains(&name) => pin.media.push(name),
            PinEdit::AddMedia(_) => {}
            PinEdit::RemoveMedia(name) => pin.media.retain(|kept| *kept != name),
            PinEdit::Group(Some(group)) if group.pack().is_some() => {}
            PinEdit::Icon(Some(IconRef::Own(icon))) if pack_of(&icon).is_some() => {}
            PinEdit::Group(group) => pin.group = group,
            PinEdit::Icon(icon) => pin.icon = icon,
        });
    }

    pub fn delete_pin(&mut self, id: &str) {
        if let Some(at) = self.mine.slot(id) {
            let mine = self.mine.get_mut();
            delete(&mut mine.pins[at..=at], id);
            mine.slots.take();
        }
    }

    pub(super) fn touch_pin(&mut self, id: &str, change: impl FnOnce(&mut UserPin)) {
        if let Some(at) = self.mine.slot(id) {
            touch(&mut self.mine.get_mut().pins[at..=at], id, change);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{
        Destination, Place, route,
        state::{
            Layers, PackFile, PackInfo, PackShare,
            tests::{id, map, tied},
        },
    };

    const CENTER: Point = Point { x: 0.5, y: 0.5 };
    const HERE: [f64; 3] = [0., 0., 7.];

    #[test]
    fn a_pin_in_place_of_another_is_written_as_older_builds_read_it() {
        assert_eq!(serde_json::to_string(&Origin::Override("a".into())).unwrap(), r#"{"clone":"a"}"#);
    }

    #[test]
    fn new_pin_numbers_do_not_repeat_after_deletion() {
        let mut saved = Saved::default();
        let [first, second] = [(); 2].map(|_| saved.add_pin(CENTER, None, String::new(), None));
        saved.delete_pin(&first);
        assert_eq!(saved.numbered_pin(&second).unwrap().0, 2);
        let next = saved.next_pin_number();
        let third = saved.add_pin(CENTER, None, String::new(), None);
        assert_eq!(next, 3);
        assert_eq!(saved.numbered_pin(&third).unwrap().0, next);
    }

    #[test]
    fn only_the_originating_game_can_project_a_pin_or_use_its_height() {
        let (a, b) = (tied("a", 0.5), tied("b", -0.5));
        let mut saved = Saved::default();
        let place = Place::Mine(saved.add_pin(CENTER, Some((&a, HERE)), String::new(), None));
        let mended = tied("a", 0.75);
        assert_eq!(place.geometry(&mended, &saved), Some((Point { x: 0.75, y: 0.5 }, Some(HERE))));
        assert!(matches!(place.destination(&a, &saved), Some(Destination::Exact(position)) if position == HERE));
        assert_eq!(place.geometry(&map(), &saved), Some((CENTER, None)));
        assert!(matches!(place.destination(&b, &saved), Some(Destination::Plane(at)) if at == CENTER));
        let pin = place.locate(&b, &saved, &Layers::new(&b, &saved)).unwrap();
        let course = route::course(b.frame.as_ref().unwrap(), [1021., 4., 9.], true, pin.at, pin.position);
        assert_eq!((course.distance, course.rise), (5., None));
    }

    #[test]
    fn dragging_in_another_game_drops_the_old_height_and_placing_there_sets_a_new_one() {
        let (a, b) = (tied("a", 0.5), tied("b", -0.5));
        let mut saved = Saved::default();
        let id = saved.add_pin(CENTER, Some((&a, HERE)), String::new(), None);
        let at = Point { x: 0.75, y: 0.25 };
        let place = Place::Mine(id.clone());
        saved.move_pin(&id, at, &b);
        assert_eq!(place.geometry(&b, &saved), Some((at, None)));
        assert_eq!(place.geometry(&a, &saved), Some((at, None)));
        saved.place_pin(&id, [1024., 0., 3.], &b);
        assert_eq!(place.geometry(&a, &saved), Some((CENTER, None)));
        saved.move_pin(&id, at, &b);
        assert_eq!(place.geometry(&b, &saved), Some((at, Some([1280., -256., 3.]))));
        assert_eq!(place.geometry(&a, &saved), Some((at, None)));
    }

    #[test]
    fn a_failed_move_or_deletion_never_publishes_the_draft() {
        use std::fs;

        let (paths, map, tab) = (storage::temp_paths(), tied("a", 0.5), id("cave"));
        let mut saved = Saved::load(&paths, &tab, &map);
        let pin = saved.add_pin(CENTER, Some((&map, HERE)), "Camp".into(), None);
        saved.commit().unwrap();
        let file = paths.map_files(&tab).preset(super::super::MINE);
        let moved = [2., 3., 4.];
        for position in [Some(moved), None] {
            let before = saved.pin(&pin).unwrap().updated;
            let backup = file.with_extension("bak");
            fs::rename(&file, &backup).unwrap();
            fs::create_dir(&file).unwrap();
            assert!(saved.finish_pin(&pin, &map, position).is_err());
            assert_eq!(saved.pin(&pin).unwrap().updated, before);
            assert!(!saved.unsaved());
            fs::remove_dir(&file).unwrap();
            fs::rename(backup, &file).unwrap();
            saved = saved.finish_pin(&pin, &map, position).unwrap();
            let reopened = Saved::load(&paths, &tab, &map);
            assert_eq!(reopened.pin(&pin).and_then(|pin| pin.position_on(&map)), position);
            assert_eq!(reopened.pin(&pin).is_some(), position.is_some());
        }
        assert!(saved.finish_pin(&pin, &map, None).is_err());
    }

    #[test]
    fn a_legacy_position_still_follows_the_frame() {
        let pin: UserPin = serde_json::from_str(r#"{"id":"x","at":[0.5,0.5],"position":[0,0,7],"color":0}"#).unwrap();
        let a = tied("a", 0.25);
        assert_eq!(pin.position_on(&a), Some(HERE));
        assert_eq!(pin.drawn_on(&a), Point { x: 0.25, y: 0.5 });
    }

    #[test]
    fn an_account_knows_the_picture_but_not_the_users_camera_tie() {
        let (a, b) = (tied("a", 0.5), tied("b", -0.5));
        let pin = |id: &str, at| model::AccountPin {
            id: id.into(),
            at,
            position: Some([10., 20., 30.]),
            name: String::new(),
            description: String::new(),
            color: None,
            found: false,
        };
        let mut account = model::AccountMap { found: vec![], pins: vec![pin("x", Some(CENTER)), pin("y", None)] };
        let mut saved = Saved::default();
        assert_eq!(saved.import(&a, &account).added, 1);
        let pin = saved.my_pins().next().unwrap();
        assert_eq!((pin.drawn_on(&a), pin.position_on(&a)), (CENTER, None));
        let id = pin.id.clone();
        saved.place_pin(&id, HERE, &a);
        account.pins[0].name = "Gate".into();
        assert_eq!(saved.import(&b, &account).updated, 1);
        let pin = saved.pin(&id).unwrap();
        assert_eq!((pin.name.as_str(), pin.position_on(&a), pin.position_on(&b)), ("Gate", Some(HERE), None));
        assert_eq!(saved.import(&b, &account).updated, 0);
    }

    #[test]
    fn adopting_a_pack_pin_preserves_its_game() {
        let (a, b) = (tied("a", 0.5), tied("b", -0.5));
        let mut author = Saved::default();
        author.add_pin(CENTER, Some((&a, HERE)), String::new(), None);
        let export = author.export(&id("bay"), "Bay", PackInfo::default(), PackShare::default());
        let file = PackFile::new(Default::default(), export.json, None, |_| None).unwrap();
        let mut saved = Saved::default();
        saved.add_pack(&b, &file, false).unwrap();
        let packed = saved.pins().next().unwrap().id.clone();
        let copy = saved.adopt(&b, &Layers::new(&b, &saved), &packed).unwrap();
        assert_ne!(copy, packed);
        for place in [packed, copy].map(Place::Mine) {
            assert_eq!(place.geometry(&a, &saved), Some((CENTER, Some(HERE))));
            assert_eq!(place.geometry(&b, &saved), Some((CENTER, None)));
        }
    }
}
