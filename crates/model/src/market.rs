//! What a plugin says of itself before it is installed, and what a repository of plugins lists. A repository's
//! `index.json` is made of these types as they are written here: `plugins/INDEX.md` is the same for its authors.

use std::{cmp::Ordering, fmt};

use semver::Version;
use serde::{Deserialize, Deserializer, Serialize, de::Error};

use crate::{extensions::Slot, looks::Look};

/// A repository's `index.json`, format 1, as it was read: only what passed every check is here. Each URL is whole and
/// https; in the file it may be relative to the file's own address.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    pub name: String,
    pub icon: Option<String>,
    /// Its new address, when the repository moved.
    pub moved: Option<String>,
    pub plugins: Vec<Listed>,
}

/// An index read, and what of it could not be.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub index: Index,
    pub skipped: Vec<Skipped>,
}

/// An entry of an index left out, the rest of it kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Skipped {
    /// The plugin's id, with its version when it is one release; its place in the list when it has no id.
    pub entry: String,
    /// The line of the file.
    pub line: u32,
    /// The field and what is wrong with it.
    pub why: String,
}

/// A plugin in an index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed {
    /// The id in its manifest.
    pub id: String,
    pub name: String,
    pub about: About,
    /// The URL of its `README.md`.
    pub readme: Option<String>,
    /// The URL of its `CHANGELOG.md`: a heading with each version, the newest first.
    pub changelog: Option<String>,
    pub screenshots: Vec<String>,
    /// Its looks, `picture` a URL.
    pub looks: Vec<Look>,
    /// Newest first, at least one.
    pub releases: Vec<Release>,
}

/// Who made a plugin and what it is. Plain text, trusted for nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct About {
    pub author: Option<String>,
    pub author_url: Option<String>,
    /// One line.
    pub description: Option<String>,
    /// A URL in an index, a file's name in a manifest.
    pub icon: Option<String>,
    pub license: Option<String>,
    /// Where its code is.
    pub source: Option<String>,
    /// Where to write to the author or thank them.
    pub support: Vec<String>,
}

/// What a version needs to run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Needs {
    /// The oldest Impulse.
    pub impulse: Option<Version>,
    /// None named: every one.
    pub systems: Vec<System>,
}

/// One version of a plugin in an index.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub date: Option<Day>,
    /// None at a plugin's own address: what is there says nothing of its package.
    pub package: Option<Archive>,
    pub needs: Needs,
    pub adds: Vec<Part>,
    pub access: Access,
    pub withdrawn: Option<Withdrawn>,
}

/// The .zip of a version, as its index pins it.
#[derive(Clone, Debug, PartialEq)]
pub struct Archive {
    pub url: String,
    pub size: u64,
    /// Lower-case hex.
    pub sha256: String,
}

/// Why a version is no longer offered.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Withdrawn {
    pub reason: String,
    pub date: Option<Day>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum System {
    Windows,
    /// The app under Wine or Proton.
    Linux,
    /// One a later Impulse knows.
    #[serde(other)]
    Other,
}

/// What a version may reach. In an index it is what the page shows; the approval is always the package's own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Access {
    /// Hosts it fetches from: `api.example.com`, or `*.example.com` for that domain and below it.
    pub hosts: Vec<String>,
    /// Hosts a link in its texts may open.
    pub links: Vec<String>,
    pub permissions: Vec<String>,
}

/// One line of an [`Access`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grant {
    Permission(String),
    Host(String),
    Link(String),
}

/// One thing beside another: what only the later has, what both have, what only the earlier had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change<T> {
    pub new: Vec<T>,
    pub same: Vec<T>,
    pub gone: Vec<T>,
}

/// A part a plugin adds.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Part {
    pub id: String,
    /// Written `slot` in an index.
    #[serde(rename = "slot")]
    pub place: Place,
    pub title: String,
    /// One line.
    #[serde(default)]
    pub description: Option<String>,
}

/// Where a part goes: a slot of the manifest's `contributes`, or what a plugin adds beside them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Place {
    Maps,
    Look,
    PinStyle,
    /// Impulse searches these files itself. No guest receives the query.
    TablePack,
    #[serde(untagged)]
    Slot(Slot),
    /// One a later Impulse knows.
    #[serde(untagged)]
    Other(String),
}

/// What a plugin is for, in the order its first one is picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Maps,
    Tables,
    Themes,
    Interface,
    Automation,
    Pins,
    Tools,
}

/// A date without a time, `2026-12-28`: the same day in every time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Access {
    pub fn is_empty(&self) -> bool {
        self.hosts.is_empty() && self.links.is_empty() && self.permissions.is_empty()
    }

    pub fn grants(&self) -> Vec<Grant> {
        let permissions = self.permissions.iter().cloned().map(Grant::Permission);
        let hosts = self.hosts.iter().cloned().map(Grant::Host);
        permissions.chain(hosts).chain(self.links.iter().cloned().map(Grant::Link)).collect()
    }

    /// This beside what the user approved before. A host the approved patterns take in is not new.
    pub fn since(&self, approved: &Self) -> Change<Grant> {
        let (now, before) = (self.grants(), approved.grants());
        let within = |grant: &Grant, held: &[Grant]| held.iter().any(|held| held.covers(grant));
        let (same, new) = now.iter().cloned().partition(|grant| within(grant, &before));
        let gone = before.iter().filter(|grant| !within(grant, &now)).cloned().collect();
        Change { new, same, gone }
    }
}

impl Grant {
    fn covers(&self, asked: &Self) -> bool {
        match (self, asked) {
            (Self::Host(held), Self::Host(asked)) | (Self::Link(held), Self::Link(asked)) => covers(held, asked),
            _ => self == asked,
        }
    }
}

/// Whether the host pattern `held` (`example.com`, or `*.example.com`) takes in every host `asked` names.
pub fn covers(held: &str, asked: &str) -> bool {
    match held.strip_prefix("*.") {
        Some(domain) => {
            let asked = asked.strip_prefix("*.").unwrap_or(asked);
            asked.strip_suffix(domain).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
        }
        None => held == asked,
    }
}

impl Place {
    /// The switch and order shared by parts that occupy the same slot.
    pub fn slot(&self) -> Option<Slot> {
        match self {
            Self::Slot(slot) => Some(*slot),
            Self::TablePack => Some(Slot::Tables),
            _ => None,
        }
    }
}

impl Part {
    /// `now` beside `before`: a part is the same one while its place and id are.
    pub fn since(now: &[Self], before: &[Self]) -> Change<Self> {
        let within = |part: &Self, held: &[Self]| held.iter().any(|held| held.place == part.place && held.id == part.id);
        let (same, new) = now.iter().cloned().partition(|part| within(part, before));
        Change { new, same, gone: before.iter().filter(|part| !within(part, now)).cloned().collect() }
    }

    /// Whether it is told what the user does without a permission that says so: what is searched for, where the player is.
    pub fn listens(&self) -> bool {
        matches!(self.place, Place::Slot(Slot::Tables | Slot::Autofind | Slot::Search))
    }
}

impl Kind {
    pub const ALL: [Self; 7] = [Self::Themes, Self::Interface, Self::Maps, Self::Tables, Self::Automation, Self::Pins, Self::Tools];

    /// What `parts` make a plugin, the first its main one. A settings page says nothing unless it is all there is.
    pub fn of(parts: &[Part]) -> Vec<Self> {
        let mut kinds: Vec<_> =
            parts.iter().filter(|part| part.place != Place::Slot(Slot::Settings)).map(|part| Self::at(&part.place)).collect();
        if kinds.is_empty() && !parts.is_empty() {
            kinds.push(Self::Interface);
        }
        kinds.sort_unstable();
        kinds.dedup();
        kinds
    }

    fn at(place: &Place) -> Self {
        match place {
            Place::Maps => Self::Maps,
            Place::Look => Self::Themes,
            Place::PinStyle => Self::Pins,
            Place::TablePack | Place::Slot(Slot::Tables) => Self::Tables,
            Place::Slot(Slot::Automation | Slot::Background | Slot::Autofind) => Self::Automation,
            Place::Slot(Slot::Menu | Slot::Command | Slot::Search) | Place::Other(_) => Self::Tools,
            Place::Slot(Slot::Home | Slot::Session | Slot::Panel | Slot::Dock | Slot::Status | Slot::Info | Slot::Settings) => {
                Self::Interface
            }
        }
    }
}

/// A version as people write it: `1.2.3`, or shorter (`1.2`), the numbers it leaves out 0.
pub fn version(text: &str) -> Option<Version> {
    Version::parse(text).ok().or_else(|| {
        let missing = 2usize.checked_sub(text.matches('.').count())?;
        Version::parse(&format!("{text}{}", ".0".repeat(missing))).ok()
    })
}

/// Which of two versions is the later; one that is not a version is before any that is.
pub fn later(a: &str, b: &str) -> Ordering {
    version(a).cmp(&version(b))
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let read = || {
            let [year, month, day] = text.split('-').collect::<Vec<_>>()[..] else { return None };
            let day = Self { year: year.parse().ok()?, month: month.parse().ok()?, day: day.parse().ok()? };
            (day.to_string() == text && (1..=12).contains(&day.month) && (1..=31).contains(&day.day)).then_some(day)
        };
        read().ok_or_else(|| D::Error::custom("not a date as 2026-12-28"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(json: &str) -> Part {
        serde_json::from_str(json).unwrap()
    }

    fn access(hosts: &[&str], permissions: &[&str]) -> Access {
        let owned = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
        Access { hosts: owned(hosts), links: Vec::new(), permissions: owned(permissions) }
    }

    #[test]
    fn a_place_is_a_slot_or_one_of_the_rest_and_an_unknown_one_keeps_its_name() {
        let place = |slot: &str| part(&format!(r#"{{"id":"a","slot":"{slot}","title":"A"}}"#)).place;
        assert_eq!(place("pin-style"), Place::PinStyle);
        assert_eq!(place("dock"), Place::Slot(Slot::Dock));
        assert_eq!(place("hologram"), Place::Other("hologram".into()));
        assert!(serde_json::from_str::<crate::extensions::Item>(r#"{"id":"a","slot":"look","title":"A"}"#).is_err());
    }

    #[test]
    fn the_main_kind_is_the_weightiest_and_settings_count_only_alone() {
        let kinds = |slots: &[&str]| {
            Kind::of(&slots.iter().map(|slot| part(&format!(r#"{{"id":"a","slot":"{slot}","title":"A"}}"#))).collect::<Vec<_>>())
        };
        assert_eq!(kinds(&["command", "settings", "maps"]), [Kind::Maps, Kind::Tools]);
        assert_eq!(kinds(&["settings", "automation"]), [Kind::Automation]);
        assert_eq!(kinds(&["settings"]), [Kind::Interface]);
        assert_eq!(kinds(&[]), []);
    }

    #[test]
    fn a_narrower_host_is_not_new_and_a_wider_one_is() {
        let before = access(&["api.example.com", "*.cdn.net"], &["storage", "read.games"]);
        let change = access(&["a.cdn.net", "*.b.cdn.net", "*.api.example.com", "evilcdn.net"], &["storage"]).since(&before);
        assert_eq!(change.new, [Grant::Host("*.api.example.com".into()), Grant::Host("evilcdn.net".into())]);
        assert_eq!(change.same.len(), 3);
        assert_eq!(change.gone, [Grant::Permission("read.games".into()), Grant::Host("*.cdn.net".into())]);
    }

    #[test]
    fn a_link_host_does_not_allow_fetching_from_it() {
        let before = Access { links: vec!["a.test".into()], ..Access::default() };
        assert_eq!(access(&["a.test"], &[]).since(&before).new, [Grant::Host("a.test".into())]);
    }

    #[test]
    fn a_moved_part_is_a_new_one_and_a_renamed_one_is_not() {
        let before = [part(r#"{"id":"a","slot":"dock","title":"A"}"#), part(r#"{"id":"b","slot":"dock","title":"B"}"#)];
        let now = [part(r#"{"id":"a","slot":"home","title":"A"}"#), part(r#"{"id":"b","slot":"dock","title":"Better"}"#)];
        let change = Part::since(&now, &before);
        assert_eq!((change.new, change.same, change.gone), (vec![now[0].clone()], vec![now[1].clone()], vec![before[0].clone()]));
    }

    #[test]
    fn a_short_version_is_filled_and_a_word_is_before_every_version() {
        assert_eq!(version("1.2"), Version::parse("1.2.0").ok());
        assert_eq!(version("2"), Version::parse("2.0.0").ok());
        assert_eq!(version("1.2.3.4"), None);
        assert_eq!(later("1.10.0", "1.9"), Ordering::Greater);
        assert_eq!(later("latest", "0.0.1"), Ordering::Less);
        assert_eq!(later("2.0.0-beta.1", "2.0.0"), Ordering::Less);
    }

    #[test]
    fn a_day_is_read_only_as_it_is_written() {
        let day = |text: &str| serde_json::from_value::<Day>(text.into());
        assert_eq!(day("2026-12-28").unwrap(), Day { year: 2026, month: 12, day: 28 });
        for bad in ["2026-13-01", "2026-1-1", "28.12.2026", "+026-12-28", "2026-12-28T00:00", ""] {
            assert!(day(bad).is_err(), "{bad}");
        }
    }
}
