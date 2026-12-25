//! The user's own pins, in `presets/mine.json`: made by hand, copied from the map's, or imported.

use std::rc::Rc;

use model::{Frame, Map, Pin, Point};
use serde::{Deserialize, Serialize};

use super::{
    IconRef, Link, Saved, pack_of, palette,
    records::{delete, stamp, touch},
};
use crate::storage;

/// A pin of the user's own. One with a game `position` is there and `at` shows it; one without is at `at`.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct UserPin {
    pub id: Rc<str>,
    /// A plane point.
    pub at: (f64, f64),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f64; 3]>,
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
    /// A copy of the map's pin of this id, which it stands in for: that one is hidden and found through this one.
    Clone(String),
}

impl UserPin {
    pub(super) fn new(at: Point, position: Option<[f64; 3]>, color: u32) -> Self {
        let (id, now) = (storage::random_hex::<16>().into(), stamp(0));
        Self { id, at: (at.x, at.y), position, color, created: now, updated: now, ..Self::default() }
    }

    /// The map's pin this one stands in for.
    pub fn stands_for(&self) -> Option<&str> {
        match &self.origin {
            Some(Origin::Clone(id)) => Some(id),
            None => None,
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
    /// A pin of the user's at `at`, of the player's game `position` if given, shown with the rest; its id.
    /// In `group`, or of none (MY PINS).
    pub fn add_pin(&mut self, at: Point, position: Option<[f64; 3]>, name: String, group: Option<Link>) -> Rc<str> {
        let color = palette(self.my_pins().count());
        let group = group.filter(|group| group.pack().is_none());
        self.push(UserPin { name, group, ..UserPin::new(at, position, color) })
    }

    /// `map`'s `pin` as one of the user's in its group, standing in for it: the original hides. Its id.
    pub fn clone_pin(&mut self, map: &Map, pin: &Pin) -> Rc<str> {
        let (name, description, origin) = (pin.name.clone(), pin.description.clone(), Some(Origin::Clone(pin.id.clone())));
        let category = &map.categories[pin.group.0];
        let group = Some(Link::Map(category.groups[pin.group.1].id.clone()));
        self.set_hidden(&pin.id, true);
        self.push(UserPin { name, description, group, origin, ..UserPin::new(pin.at, pin.position, category.color) })
    }

    pub(super) fn push(&mut self, pin: UserPin) -> Rc<str> {
        let id = pin.id.clone();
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

    /// Puts pin `id` at the game `position`: the one way its height changes.
    pub fn place_pin(&mut self, id: &str, position: [f64; 3], frame: &Frame) {
        let at = frame.to_map(position);
        self.touch_pin(id, |pin| (pin.at, pin.position) = ((at.x, at.y), Some(position)));
    }

    /// Moves pin `id` to `at` on the plane: its game position keeps its height, and needs `frame` for the rest.
    pub fn move_pin(&mut self, id: &str, at: Point, frame: Option<&Frame>) {
        self.touch_pin(id, |pin| {
            pin.at = (at.x, at.y);
            pin.position = pin.position.zip(frame).map(|(position, frame)| frame.to_game(at, frame.height(position)));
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
