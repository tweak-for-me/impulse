//! The user's own categories, groups and icons, in `presets/mine.json` beside the pins.

use std::rc::Rc;

use serde::{Deserialize, Serialize};

use super::{
    PinEdit, Saved, UserPin,
    records::{delete, flip, is_on, live, stamp, touch},
};
use crate::storage;

/// From the user's layer: a record of the built-in map of that id, or one of the layer's own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    Map(String),
    Own(String),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct OwnCategory {
    pub id: Rc<str>,
    pub name: String,
    pub color: u32,
    #[serde(default)]
    pub updated: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

/// What a group or a pin of the user's wears: a built-in group's icon by the group's id, or one of My icons.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconRef {
    Group(String),
    Own(Rc<str>),
}

/// An icon the user uploaded: a picture kept by `map::media`.
#[derive(Clone, Serialize, Deserialize)]
pub struct OwnIcon {
    pub id: Rc<str>,
    pub media: Rc<str>,
    #[serde(default)]
    pub updated: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

/// A group of the user's, in a built-in category (one with an id) or one of the user's.
#[derive(Clone, Serialize, Deserialize)]
pub struct OwnGroup {
    pub id: Rc<str>,
    pub category: Link,
    pub name: String,
    /// `None`: its category's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    /// `None`: the default mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconRef>,
    #[serde(default)]
    pub updated: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

impl Saved {
    /// The kept `media` as one of My icons: the same file is one icon.
    pub fn add_icon(&mut self, media: &str) -> IconRef {
        if let Some(icon) = self.my_icons().find(|icon| *icon.media == *media) {
            return IconRef::Own(icon.id.clone());
        }
        let id: Rc<str> = storage::random_hex::<16>().into();
        self.mine.get_mut().icons.push(OwnIcon { id: id.clone(), media: media.into(), updated: stamp(0), deleted: false });
        IconRef::Own(id)
    }

    pub fn add_category(&mut self, name: String, color: u32) -> Rc<str> {
        let id: Rc<str> = storage::random_hex::<16>().into();
        let category = OwnCategory { id: id.clone(), name, color, updated: stamp(0), deleted: false };
        self.mine.get_mut().categories.push(category);
        id
    }

    /// `color`: `None`, its category's.
    pub fn add_group(&mut self, name: String, category: Link, color: Option<u32>, icon: Option<IconRef>) -> Rc<str> {
        let id: Rc<str> = storage::random_hex::<16>().into();
        let group = OwnGroup { id: id.clone(), category, name, color, icon, updated: stamp(0), deleted: false };
        self.mine.get_mut().groups.push(group);
        id
    }

    /// My map's group `id` as the editor left it; `color` `None`, its category's.
    pub fn edit_group(&mut self, id: &str, name: String, category: Link, color: Option<u32>, icon: Option<IconRef>) {
        touch(&mut self.mine.get_mut().groups, id, |group| {
            (group.name, group.category, group.color, group.icon) = (name, category, color, icon)
        });
    }

    /// Deletes My map's group `id`; its pins stay, of no group.
    pub fn delete_group(&mut self, id: &str) {
        let link = Some(Link::Own(id.to_owned()));
        let pins: Vec<Rc<str>> = self.my_pins().filter(|pin| pin.group == link).map(|pin| pin.id.clone()).collect();
        for pin in pins {
            self.edit_pin(&pin, PinEdit::Group(None));
        }
        delete(&mut self.mine.get_mut().groups, id);
    }

    pub fn edit_category(&mut self, id: &str, name: String, color: u32) {
        touch(&mut self.mine.get_mut().categories, id, |category| (category.name, category.color) = (name, color));
    }

    /// Deletes My map's category `id` with its groups; their pins stay, of no group.
    pub fn delete_category(&mut self, id: &str) {
        let home = Link::Own(id.to_owned());
        let groups: Vec<Rc<str>> = live(&self.mine.groups).filter(|group| group.category == home).map(|group| group.id.clone()).collect();
        for group in groups {
            self.delete_group(&group);
        }
        delete(&mut self.mine.get_mut().categories, id);
    }

    /// A copy's is its original's.
    pub fn found_mine(&self, pin: &UserPin) -> bool {
        match pin.stands_for() {
            Some(original) => self.found(original),
            None => is_on(&self.progress.mine, &pin.id),
        }
    }

    /// Marks the user's pin `id` found or not; one already so keeps its stamp. Whether it changed.
    pub fn set_found_mine(&mut self, id: &str, on: bool) -> bool {
        let Some(pin) = self.active_pin(id) else { return false };
        if self.found_mine(pin) == on {
            return false;
        }
        match pin.stands_for().map(str::to_owned) {
            Some(original) => self.toggle_found(&original),
            None => flip(&mut self.progress.get_mut().mine, id),
        }
        true
    }

    pub fn toggle_found_mine(&mut self, id: &str) {
        if let Some(pin) = self.pin(id) {
            let on = !self.found_mine(pin);
            self.set_found_mine(id, on);
        }
    }
}
