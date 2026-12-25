//! The catalog as the CDN spells it.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Deserializer};
use serde_json::{Value, value::RawValue};

#[derive(Deserialize)]
pub struct Catalog<'a> {
    /// Ordered, so a title's releases list the same way at every start.
    #[serde(borrow)]
    pub games: BTreeMap<String, &'a RawValue>,
    #[serde(borrow)]
    pub titles: HashMap<String, &'a RawValue>,
    #[serde(borrow)]
    pub platforms: Platforms<'a>,
    #[serde(borrow, default)]
    pub maps: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub title_id: String,
    #[serde(default, deserialize_with = "strings")]
    pub correlation_ids: Vec<String>,
    pub version_path: Option<String>,
    /// Any value: a bad one names no edition.
    #[serde(default)]
    pub edition: Value,
    #[serde(default, deserialize_with = "strings")]
    pub purchase_uris: Vec<String>,
    pub trainer: Option<Trainer>,
    #[serde(default, deserialize_with = "flags")]
    pub flags: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trainer {
    #[serde(default)]
    pub cheat_count: u32,
    #[serde(default)]
    pub supported_versions: Vec<u32>,
    pub updated_at: Option<String>,
}

#[derive(Deserialize)]
pub struct Title {
    pub name: String,
    #[serde(default, deserialize_with = "strings")]
    pub terms: Vec<String>,
    /// CDN path with a `{size}` placeholder.
    pub thumbnail: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Map {
    pub title_id: String,
    pub external_id: String,
    pub name: String,
    /// CDN path.
    pub thumbnail: Option<String>,
    pub updated_at: Option<String>,
    #[serde(default, deserialize_with = "flags")]
    pub flags: u64,
    /// Any value: a bad one leaves it to the flags.
    #[serde(default)]
    pub supports_teleport: Value,
}

#[derive(Deserialize)]
pub struct Platforms<'a> {
    #[serde(borrow)]
    pub standalone: StandaloneApps<'a>,
    /// `containers`: the application to start by package family (Halo MCC's without its anti-cheat). Any value: a bad one
    /// is skipped.
    #[serde(default)]
    pub uwp: Value,
}

#[derive(Deserialize)]
pub struct StandaloneApps<'a> {
    #[serde(borrow)]
    pub apps: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
pub struct StandaloneApp {
    pub id: String,
    pub launcher: String,
    pub locators: Vec<RawLocator>,
}

#[derive(Deserialize)]
pub struct RawLocator {
    #[serde(rename = "type")]
    pub kind: LocatorKind,
    pub value: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocatorKind {
    Directory,
    RegistryValue,
    UninstallKey,
    #[serde(other)]
    Unknown,
}

/// A record; `None` for one of another shape, so that it is skipped and the catalog still read.
pub fn read<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    serde_json::from_str(raw.get()).ok()
}

/// A bad value means no flags for that record, not an unreadable one.
fn flags<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    Ok(Value::deserialize(deserializer)?.as_u64().unwrap_or_default())
}

/// The strings of a list; anything else, a null or an item of another kind, is skipped. Read as raw text first: no
/// value is parsed before it is known to be a string.
fn strings<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let raw = Box::<RawValue>::deserialize(deserializer)?;
    let items: Vec<Box<RawValue>> = serde_json::from_str(raw.get()).unwrap_or_default();
    // Kept for thousands of games: a list collected from a filter has room for four.
    let mut strings = Vec::with_capacity(items.len());
    strings.extend(items.iter().filter_map(|item| serde_json::from_str::<String>(item.get()).ok()));
    Ok(strings)
}
