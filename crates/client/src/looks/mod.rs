//! The user's look, seasonal alternatives, and the looks saved by name.

mod layers;
mod theme;

pub use layers::{Layer, Selected};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
pub use theme::Theme;

/// A theme patch as the kit writes it: read and checked by the kit, kept whole here.
pub type Patch = Map<String, Value>;

/// At most this many saved looks, names this long and all of them this many bytes: the file is rewritten whole on a click.
pub(crate) const MOST: usize = 16;
pub(crate) const NAME_LENGTH: usize = 40;
pub(crate) const BUDGET: usize = 32 * 1024;

#[derive(Clone, Serialize, Deserialize)]
pub struct Saved {
    /// What tells a look from the others: two may share a name. 0 is none yet (a file from before ids).
    #[serde(default)]
    pub id: u32,
    pub name: String,
    pub look: Patch,
}

/// `looks.json`: the looks the user saved, in the order saved. A bad entry is dropped as it is read.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Looks {
    #[serde(deserialize_with = "kept")]
    looks: Vec<Saved>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Empty or with a control character.
    Name,
    /// `MOST` saved already.
    Full,
    /// Over `BUDGET` with the others.
    TooBig,
}

impl Looks {
    pub fn list(&self) -> &[Saved] {
        &self.looks
    }

    pub fn get(&self, id: u32) -> Option<&Patch> {
        self.looks.iter().find(|saved| saved.id == id).map(|saved| &saved.look)
    }

    /// Saves `look` as a new one named `name`, trimmed and cut at `NAME_LENGTH`.
    pub fn save(&mut self, name: &str, look: Patch) -> Result<(), Refused> {
        self.add(0, name, look)
    }

    pub fn remove(&mut self, id: u32) {
        self.looks.retain(|saved| saved.id != id);
    }

    /// The look `id` takes the name `name` (trimmed and cut), keeping its place.
    pub fn rename(&mut self, id: u32, name: &str) -> Result<(), Refused> {
        let name = named(name).ok_or(Refused::Name)?;
        let Some(at) = self.looks.iter().position(|saved| saved.id == id) else { return Ok(()) };
        let total: usize = self.looks.iter().map(size).sum();
        if total - self.looks[at].name.len() + name.len() > BUDGET {
            return Err(Refused::TooBig);
        }
        self.looks[at].name = name;
        Ok(())
    }

    /// Under `id`, or the next free one when it is 0 or another look's.
    fn add(&mut self, id: u32, name: &str, look: Patch) -> Result<(), Refused> {
        let name = named(name).ok_or(Refused::Name)?;
        if self.looks.len() >= MOST {
            return Err(Refused::Full);
        }
        let id = if id == 0 || self.looks.iter().any(|saved| saved.id == id) {
            self.looks.iter().map(|saved| saved.id).max().map_or(Some(1), |last| last.checked_add(1)).ok_or(Refused::Full)?
        } else {
            id
        };
        let saved = Saved { id, name, look };
        if self.looks.iter().map(size).sum::<usize>() + size(&saved) > BUDGET {
            return Err(Refused::TooBig);
        }
        self.looks.push(saved);
        Ok(())
    }
}

/// `name` trimmed and cut, `None` when nothing is left or it holds a control character.
fn named(name: &str) -> Option<String> {
    let cut: String = name.trim().chars().take(NAME_LENGTH).collect();
    let name = cut.trim_end();
    (!name.is_empty() && !name.chars().any(char::is_control)).then(|| name.to_owned())
}

fn size(saved: &Saved) -> usize {
    saved.name.len() + serde_json::to_vec(&saved.look).map_or(usize::MAX / 2, |json| json.len())
}

/// The entries that follow the same rules as `save`, within `MOST` and `BUDGET`; each keeps its id if it has a free one.
fn kept<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Saved>, D::Error> {
    let mut looks = Looks::default();
    for entry in Vec::<Value>::deserialize(deserializer)? {
        match serde_json::from_value::<Saved>(entry) {
            Ok(saved) => {
                if let Err(refused) = looks.add(saved.id, &saved.name, saved.look) {
                    log::warn!("a saved look skipped: {refused:?}");
                }
            }
            Err(error) => log::warn!("a saved look skipped: {error}"),
        }
    }
    Ok(looks.looks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(json: &str) -> Patch {
        serde_json::from_str(json).unwrap()
    }

    fn names(looks: &Looks) -> Vec<&str> {
        looks.list().iter().map(|saved| saved.name.as_str()).collect()
    }

    #[test]
    fn a_name_is_trimmed_and_cut_and_two_looks_may_share_one() {
        let mut looks = Looks::default();
        looks.save("  Night  ", look(r#"{"mode":"dark"}"#)).unwrap();
        looks.save("Night", look(r#"{"mode":"light"}"#)).unwrap();
        assert_eq!(names(&looks), ["Night", "Night"]);
        let (first, second) = (looks.list()[0].id, looks.list()[1].id);
        assert_ne!(first, second);
        assert_eq!(looks.get(second).unwrap()["mode"], "light");
        assert_eq!(looks.save("   ", Patch::new()), Err(Refused::Name));
        assert_eq!(looks.save("a\u{7}b", Patch::new()), Err(Refused::Name));
        looks.save(&"x".repeat(60), Patch::new()).unwrap();
        assert!(looks.list().iter().any(|saved| saved.name.chars().count() == NAME_LENGTH));
        looks.remove(first);
        assert!(looks.get(first).is_none() && looks.get(second).is_some());
    }

    #[test]
    fn a_renamed_look_keeps_its_place_and_its_look() {
        let mut looks = Looks::default();
        for name in ["Day", "Night", "Dim"] {
            looks.save(name, look(&format!(r#"{{"name":"{name}"}}"#))).unwrap();
        }
        let night = looks.list()[1].id;
        looks.rename(night, "  Dusk ").unwrap();
        assert_eq!(names(&looks), ["Day", "Dusk", "Dim"]);
        assert_eq!(looks.get(night).unwrap()["name"], "Night");
        looks.rename(night, "Day").unwrap();
        assert_eq!(names(&looks), ["Day", "Day", "Dim"]);
        assert_eq!(looks.rename(night, "  "), Err(Refused::Name));
        assert_eq!(looks.rename(99, "Anything"), Ok(()));
        assert_eq!(names(&looks), ["Day", "Day", "Dim"]);
    }

    #[test]
    fn the_count_and_the_size_are_bounded() {
        let mut looks = Looks::default();
        for at in 0..MOST {
            looks.save(&format!("look {at}"), Patch::new()).unwrap();
        }
        assert_eq!(looks.save("one more", Patch::new()), Err(Refused::Full));
        let huge = look(&format!(r#"{{"font":"{}"}}"#, "f".repeat(BUDGET)));
        assert_eq!(Looks::default().save("huge", huge), Err(Refused::TooBig));
    }

    #[test]
    fn a_damaged_entry_is_dropped_and_the_rest_kept_with_ids_a_file_from_before_them_gets() {
        let json = r#"{"looks":[{"name":"Day","look":{"mode":"light"}},{"name":"","look":{}},{"id":1,"name":"day","look":{}},{"look":3},{"id":7,"name":"Dim","look":{}}]}"#;
        let looks: Looks = serde_json::from_str(json).unwrap();
        assert_eq!(names(&looks), ["Day", "day", "Dim"]);
        let ids: Vec<_> = looks.list().iter().map(|saved| saved.id).collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.iter().all(|&id| id != 0), "{ids:?}");
        assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), 3, "{ids:?}");
        assert_eq!(ids[2], 7, "an id that is free stays");
    }
}
