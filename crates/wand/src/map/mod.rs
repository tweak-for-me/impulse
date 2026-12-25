//! Interactive maps. Kept on disk, so a map that was seen once works offline
//! and costs no request until the catalog says it changed.

mod account;
mod archives;
mod icons;
mod parse;
mod pmtiles;

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use blocking::unblock;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{session::Session, transport::Transport};

pub use account::account;
pub use archives::Archives;
pub use icons::picture;

const DIR: &str = "maps";

// The response is stored as received, so a newer reader can use what this one skips.
#[derive(Serialize, Deserialize)]
struct Stored<'a> {
    /// The catalog's `updatedAt` of the map the copy was fetched for.
    stamp: Option<String>,
    #[serde(default = "crate::locale::english")]
    locale: String,
    #[serde(borrow)]
    map: &'a RawValue,
}

impl Stored<'_> {
    fn into_cached(self, map: model::Map, icons: Option<String>) -> Cached {
        let icons = icons.map(|id| Icons { id, stamp: self.stamp.clone(), locale: self.locale.clone(), shown: icon_count(&map) });
        Cached { map, stamp: self.stamp, locale: self.locale, icons }
    }
}

/// The disk copy, or the map just fetched and stored.
pub struct Cached {
    pub map: model::Map,
    /// The catalog's `updatedAt` the copy was fetched for.
    pub stamp: Option<String>,
    /// The served locale it was fetched in.
    pub locale: String,
    /// Set while some group icon is not on disk yet.
    pub icons: Option<Icons>,
}

/// A map whose disk copy is read again once its missing icons are downloaded.
pub struct Icons {
    id: String,
    // What the copy was fetched for: another request may have replaced it meanwhile.
    stamp: Option<String>,
    locale: String,
    shown: usize,
}

impl Icons {
    /// Returns this copy only if it gained icons (blocking). A fresh snapshot replaces the whole map.
    pub fn download(self, data_dir: &Path) -> Option<model::Map> {
        let cached = load(data_dir, &self.id, true)?;
        (cached.stamp == self.stamp && cached.locale == self.locale && icon_count(&cached.map) > self.shown).then_some(cached.map)
    }
}

fn icon_count(map: &model::Map) -> usize {
    map.categories.iter().flat_map(|category| &category.groups).filter(|group| group.icon.is_some()).count()
}

/// The disk copy, from disk alone (blocking).
pub fn cached(data_dir: &Path, id: &str) -> Option<Cached> {
    load(data_dir, id, false)
}

fn load(data_dir: &Path, id: &str, online: bool) -> Option<Cached> {
    let bytes = fs::read(file(data_dir, id)?).ok()?;
    let stored: Stored = serde_json::from_slice(&bytes).ok()?;
    let (map, missing) = read(stored.map.get(), data_dir, online).ok()?;
    Some(stored.into_cached(map, missing.then(|| id.to_owned())))
}

fn read(raw: &str, data_dir: &Path, online: bool) -> Result<(model::Map, bool)> {
    let (mut map, names) = parse::map(raw)?;
    let missing = icons::attach(&mut map, &names, data_dir, online);
    Ok((map, missing))
}

pub fn size(data_dir: &Path) -> u64 {
    disk::size(&data_dir.join(DIR))
}

pub fn forget(data_dir: &Path) {
    let _ = fs::remove_dir_all(data_dir.join(DIR));
}

/// Fetches the map and keeps it on disk; icons not on disk yet are left to `Icons::download`.
pub async fn fetch(
    session: &Session,
    t: &Transport,
    data_dir: &Path,
    id: &str,
    stamp: Option<String>,
    locale: &'static str,
) -> Result<Cached> {
    let path = file(data_dir, id).context("invalid map id")?;
    let raw: Box<RawValue> = session.get(t, &format!("/v3/game_maps/{id}?locale={locale}")).await?;
    let (dir, id) = (data_dir.to_owned(), id.to_owned());
    unblock(move || {
        let (map, missing) = read(raw.get(), &dir, false)?;
        let stored = Stored { stamp, locale: locale.to_owned(), map: &raw };
        let saved = disk::write_json(&path, &stored);
        if let Err(e) = &saved {
            log::warn!("map {id} not cached: {e:#}");
        }
        // Icons complete the disk copy, which an older revision may still be.
        let pending = (missing && saved.is_ok()).then_some(id);
        Ok(stored.into_cached(map, pending))
    })
    .await
}

// Ids come from the catalog, a remote file.
fn file(data_dir: &Path, id: &str) -> Option<PathBuf> {
    crate::safe_id(id).then(|| data_dir.join(DIR).join(format!("{id}.json")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_copy_keeps_the_whole_response() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let raw = serde_json::json!({
            "metadata": {"tileSource": {"type": "xyz", "urlTemplate": "https://cdn.example/{z}/{x}/{y}"}},
            "objects3d": {"kept": true}
        });
        let raw = RawValue::from_string(raw.to_string()).unwrap();
        let stored = Stored { stamp: Some("2026-01-01T00:00:00Z".to_owned()), locale: "fr-FR".to_owned(), map: &raw };
        assert!(file(dir, "../wNYf6cFhpk").is_none());
        assert!(file(dir, "a/b?c=d").is_none());
        assert_ne!(file(dir, "a-b"), file(dir, "ab"));
        let path = file(dir, "wNYf6cFhpk").unwrap();
        assert!(path.ends_with("maps/wNYf6cFhpk.json"));
        disk::write_json(&path, &stored).unwrap();
        let Cached { map, stamp, locale, .. } = cached(dir, "wNYf6cFhpk").unwrap();
        assert_eq!(
            (stamp.as_deref(), map.tile_sets[0].tiles.template.as_str()),
            (Some("2026-01-01T00:00:00Z"), "https://cdn.example/{z}/{x}/{y}")
        );
        assert_eq!(locale, "fr-FR");
        assert!(fs::read_to_string(&path).unwrap().contains("objects3d"));
        fs::write(&path, b"{").unwrap();
        assert!(cached(dir, "wNYf6cFhpk").is_none());
        forget(dir);
        assert!(cached(dir, "wNYf6cFhpk").is_none());
    }

    #[test]
    fn a_missing_icon_confirmed_absent_does_not_replace_the_map() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let raw = br#"{"map":{"metadata":{
            "tileSource":{"type":"xyz","urlTemplate":"https://cdn.example/u"},
            "categories":[{"externalId":"places"}],
            "subcategories":[{"externalId":"loot","categoryExternalId":"places","icon":"gem"}]
        }}}"#;
        let marker = dir.join(DIR).join("icons/uicons-solid-rounded-gem.ttf");
        let _ = fs::remove_file(&marker);
        disk::replace(&file(dir, "bay").unwrap(), raw).unwrap();
        let pending = cached(dir, "bay").unwrap().icons.unwrap();
        disk::replace(&marker, b"").unwrap();
        let refreshed = pending.download(dir);
        forget(dir);
        let _ = fs::remove_dir(dir);
        assert!(refreshed.is_none());
    }

    #[test]
    fn a_copy_stored_before_locales_reads_as_english() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let raw = r#"{"stamp": "r1", "map": {"metadata": {"tileSource": {"type": "xyz", "urlTemplate": "https://cdn.example/u"}}}}"#;
        disk::replace(&file(dir, "old").unwrap(), raw.as_bytes()).unwrap();
        let copy = cached(dir, "old").unwrap();
        assert_eq!((copy.stamp.as_deref(), copy.locale.as_str()), (Some("r1"), "en-US"));
    }
}
