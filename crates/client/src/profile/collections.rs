//! Collections as kept: the user's sets of mods with their values, and which one a run left on.

use std::collections::BTreeSet;

use model::Chord;
use serde::{Deserialize, Deserializer, Serialize};

use super::{TrainerProfile, Values};

/// A collection name's most characters.
pub const NAME_LENGTH: usize = 24;
/// Most collections kept per trainer so `games.json` and remote views stay bounded.
pub const COLLECTIONS_LIMIT: usize = 32;
/// The colors in the order new collections take them: each far from the ones before.
const COLORS: [u8; 10] = [0, 4, 8, 2, 6, 9, 1, 5, 7, 3];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Collection {
    /// Its own within the trainer; 0 only in a file from before ids.
    pub id: u32,
    pub name: String,
    /// A key of `collections::ICONS`.
    pub icon: String,
    /// A place in the theme's hues.
    pub color: u8,
    /// What turning it on sets.
    pub mods: Values,
    /// The members with no value. Apart, so an earlier version still reads `mods`.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub bare: BTreeSet<String>,
    /// Its hotkey, as virtual keys. Not in `bindings.json`: that one syncs, and an id is this PC's alone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) keys: Vec<u16>,
    /// The hotkey's press is hidden from the game.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub block: bool,
}

/// The collection that is on, and the mods it turned on itself: turning it off leaves the others.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Active {
    pub collection: u32,
    pub mods: BTreeSet<String>,
}

impl Collection {
    pub fn chord(&self) -> Option<Chord> {
        Chord::from_vks(&self.keys)
    }

    pub fn bind(&mut self, chord: Option<Chord>) {
        self.keys = chord.into_iter().flat_map(|chord| chord.vks().map(u16::from)).collect();
    }

    pub fn members(&self) -> impl Iterator<Item = &str> {
        self.mods.keys().chain(&self.bare).map(String::as_str)
    }

    pub fn has(&self, id: &str) -> bool {
        self.mods.contains_key(id) || self.bare.contains(id)
    }

    pub(crate) fn keep_mod(&mut self, id: &str, value: Option<f64>) {
        self.drop_mod(id);
        match value {
            Some(value) => drop(self.mods.insert(id.to_owned(), value)),
            None => drop(self.bare.insert(id.to_owned())),
        }
    }

    pub(crate) fn drop_mod(&mut self, id: &str) {
        self.mods.remove(id);
        self.bare.remove(id);
    }

    /// A blank name leaves the one it has.
    pub fn rename(&mut self, name: &str) {
        let name = name.trim();
        if !name.is_empty() {
            self.name = name.chars().take(NAME_LENGTH).collect();
        }
    }
}

impl TrainerProfile {
    pub fn collection(&self, id: u32) -> Option<&Collection> {
        self.collections.iter().find(|collection| collection.id == id)
    }

    pub fn collection_mut(&mut self, id: u32) -> Option<&mut Collection> {
        self.collections.iter_mut().find(|collection| collection.id == id)
    }

    /// The collections with a hotkey.
    pub fn keyed(&self) -> impl Iterator<Item = (&Collection, Chord)> {
        self.collections.iter().filter_map(|collection| Some((collection, collection.chord()?)))
    }

    /// Takes every collection's hotkey off.
    pub fn unkey(&mut self) {
        for collection in &mut self.collections {
            (collection.keys, collection.block) = (Vec::new(), false);
        }
    }

    /// Adds an empty one; `None` without a name or past `COLLECTIONS_LIMIT`.
    pub fn collect(&mut self, name: &str, icon: &str, color: u8) -> Option<&mut Collection> {
        let mut collection = Collection { id: free_id(&self.collections), icon: icon.to_owned(), color, ..Collection::default() };
        collection.rename(name);
        if collection.name.is_empty() || self.collections.len() >= COLLECTIONS_LIMIT {
            return None;
        }
        self.collections.push(collection);
        self.collections.last_mut()
    }

    pub fn delete_collection(&mut self, id: u32) {
        self.collections.retain(|collection| collection.id != id);
        self.active.take_if(|active| active.collection == id);
    }

    /// The color a new collection starts with.
    pub fn free_color(&self) -> u8 {
        free_color(&self.collections)
    }
}

fn free_id(collections: &[Collection]) -> u32 {
    collections.iter().map(|collection| collection.id).max().unwrap_or(0) + 1
}

fn free_color(taken: &[Collection]) -> u8 {
    let free = COLORS.into_iter().find(|color| taken.iter().all(|collection| collection.color != *color));
    free.unwrap_or(COLORS[taken.len() % COLORS.len()])
}

/// Those from before ids take an id and a color in order, the same at each load until saved.
pub(super) fn numbered<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Collection>, D::Error> {
    let mut collections = Vec::<Collection>::deserialize(from)?;
    for at in 0..collections.len() {
        if collections[at].id == 0 {
            (collections[at].id, collections[at].color) = (free_id(&collections), free_color(&collections[..at]));
        }
    }
    Ok(collections)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collections_from_before_ids_get_an_id_and_a_color_each() {
        let old = r#"{"collections":[{"name":"Boss","icon":"skull","mods":{"a":1.0}},{"name":"Farm","icon":"gem","mods":{"b":2.0}}]}"#;
        let profile: TrainerProfile = serde_json::from_str(old).unwrap();
        let looks: Vec<_> = profile.collections.iter().map(|kept| (kept.id, kept.color, kept.mods.len())).collect();
        assert_eq!(looks, [(1, COLORS[0], 1), (2, COLORS[1], 1)]);
        let back: TrainerProfile = serde_json::from_str(&serde_json::to_string(&profile).unwrap()).unwrap();
        assert_eq!(back.collections, profile.collections);
    }

    #[test]
    fn a_hotkey_stays_with_its_collection_until_all_are_unset() {
        let mut profile = TrainerProfile::default();
        for name in ["a", "b"] {
            profile.collect(name, "gem", 0).unwrap();
        }
        let plain = serde_json::to_string(&profile.collections).unwrap();
        let f1 = Chord::from_vks(&[0xA2, 0x70]);
        profile.collections[1].bind(f1);
        profile.collections[1].block = true;
        let mut back: TrainerProfile = serde_json::from_str(&serde_json::to_string(&profile).unwrap()).unwrap();
        let keyed: Vec<_> = back.keyed().map(|(of, chord)| (of.id, Some(chord), of.block)).collect();
        assert_eq!(keyed, [(2, f1, true)]);
        back.unkey();
        assert_eq!(serde_json::to_string(&back.collections).unwrap(), plain, "nothing of it is left in the file");
    }

    #[test]
    fn a_collection_needs_a_name_and_the_limit_holds() {
        let mut profile = TrainerProfile::default();
        assert!(profile.collect("  ", "gem", 0).is_none());
        for at in 0..COLLECTIONS_LIMIT {
            let color = profile.free_color();
            assert!(at >= COLORS.len() || profile.collections.iter().all(|kept| kept.color != color));
            profile.collect(&format!(" c{at} "), "gem", color).unwrap();
        }
        assert!(profile.collect("extra", "gem", 0).is_none());
        profile.collections[0].rename(" ");
        assert_eq!(profile.collections[0].name, "c0");
        let last = profile.collections.last().unwrap().id;
        profile.active = Some(Active { collection: last, ..Active::default() });
        profile.delete_collection(last);
        assert!(profile.collection(last).is_none() && profile.active.is_none());
    }

    #[test]
    fn a_member_has_a_value_or_none_but_not_both() {
        let mut kept = Collection::default();
        kept.keep_mod("a", None);
        kept.keep_mod("a", Some(2.));
        assert_eq!((kept.members().count(), kept.has("a"), kept.mods["a"]), (1, true, 2.));
        kept.keep_mod("a", None);
        assert!(kept.mods.is_empty() && kept.has("a"));
        kept.drop_mod("a");
        assert!(!kept.has("a"));
    }
}
