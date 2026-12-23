//! The public catalog, read into model games.

mod cache;

use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, PoisonError, RwLock},
};

use anyhow::{Context, Result, ensure};
use model::{Game, Locator, MapOffer, Offer, Ref, Standalone, StoreId};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

pub use cache::{cached, forget, refresh, size};

pub(crate) const ART_CDN: &str = "https://api-cdn.wemod.com";
// Bits of a game's `flags`.
const RETIRED: u64 = 8;
const OVERLAY_SUPPORTED: u64 = 256;
// Caps title*release MapOffer fan-out so a pathological catalog below the 64 MiB wire cap cannot OOM.
const MAX_MAP_OFFERS: usize = 500_000;
// Room for the games reserved up front (~6,600 in 2026-12), a bound so that bogus entries reserve no more.
const RESERVED_GAMES: usize = 10_000;
// Bits of a map's `flags`.
const LIVE_LOCATION: u64 = 2;
const TELEPORT: u64 = 4;

/// What the last catalog read says of each game beyond its record, by game id.
#[derive(Clone, Default)]
pub struct Marks(Arc<RwLock<HashMap<String, Mark>>>);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mark {
    /// Wand's overlay draws in it.
    pub overlay: bool,
    /// A map of its title follows the player.
    pub live: bool,
    /// A map of its title teleports the player.
    pub teleport: bool,
}

impl Marks {
    pub fn of(&self, id: &str) -> Mark {
        self.0.read().unwrap_or_else(PoisonError::into_inner).get(id).copied().unwrap_or_default()
    }
}

#[derive(Deserialize)]
struct Catalog<'a> {
    /// Ordered, so a title's releases list the same way at every start.
    #[serde(borrow)]
    games: BTreeMap<String, &'a RawValue>,
    #[serde(borrow)]
    titles: HashMap<String, &'a RawValue>,
    #[serde(borrow)]
    platforms: Platforms<'a>,
    #[serde(borrow, default)]
    maps: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    title_id: String,
    #[serde(default, deserialize_with = "strings")]
    correlation_ids: Vec<String>,
    version_path: Option<String>,
    #[serde(default, deserialize_with = "strings")]
    purchase_uris: Vec<String>,
    trainer: Option<Trainer>,
    /// Any value: a bad one means no flags for that game, not an unreadable catalog.
    #[serde(default)]
    flags: serde_json::Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Trainer {
    #[serde(default)]
    cheat_count: u32,
    #[serde(default)]
    supported_versions: Vec<u32>,
    updated_at: Option<String>,
}

#[derive(Deserialize)]
struct Title {
    name: String,
    #[serde(default, deserialize_with = "strings")]
    terms: Vec<String>,
    /// CDN path with a `{size}` placeholder.
    thumbnail: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Map {
    title_id: String,
    external_id: String,
    name: String,
    /// CDN path.
    thumbnail: Option<String>,
    updated_at: Option<String>,
    // Any value, as a game's.
    #[serde(default)]
    flags: serde_json::Value,
    #[serde(default)]
    supports_teleport: serde_json::Value,
}

#[derive(Deserialize)]
struct Platforms<'a> {
    #[serde(borrow)]
    standalone: StandaloneApps<'a>,
    /// `containers`: the application to start by package family (Halo MCC's without its anti-cheat). Any value: a bad one
    /// is skipped.
    #[serde(default)]
    uwp: serde_json::Value,
}

#[derive(Deserialize)]
struct StandaloneApps<'a> {
    #[serde(borrow)]
    apps: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct StandaloneApp {
    id: String,
    launcher: String,
    locators: Vec<RawLocator>,
}

#[derive(Deserialize)]
struct RawLocator {
    #[serde(rename = "type")]
    kind: LocatorKind,
    value: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LocatorKind {
    Directory,
    RegistryValue,
    UninstallKey,
    #[serde(other)]
    Unknown,
}

/// The games, with what else the catalog says of them in `marks`.
fn parse(json: &[u8], marks: &Marks) -> Result<Vec<Game>> {
    let Catalog { games, titles, platforms, maps } = serde_json::from_slice(json).context("parse catalog")?;
    let titles: HashMap<String, Title> =
        titles.into_iter().filter_map(|(k, raw)| Some((k, serde_json::from_str(raw.get()).ok()?))).collect();
    let maps = maps.into_iter().filter_map(|raw| serde_json::from_str::<Map>(raw.get()).ok());
    let apps: Vec<StandaloneApp> = platforms.standalone.apps.into_iter().filter_map(|raw| serde_json::from_str(raw.get()).ok()).collect();
    let wand = crate::source();
    let mut maps_of: HashMap<String, Vec<MapOffer>> = HashMap::new();
    // By title: a map follows the player, a map teleports (its `supportsTeleport`, else its flag).
    let mut reach: HashMap<String, Mark> = HashMap::new();
    for map in maps {
        let flags = map.flags.as_u64().unwrap_or_default();
        let title = reach.entry(map.title_id.clone()).or_default();
        title.live |= flags & LIVE_LOCATION != 0;
        title.teleport |= map.supports_teleport.as_bool().unwrap_or(flags & TELEPORT != 0);
        maps_of.entry(map.title_id).or_default().push(MapOffer {
            id: Ref::new(&wand, &map.external_id),
            name: map.name,
            thumbnail: map.thumbnail.as_deref().and_then(art_path).map(|path| format!("{ART_CDN}{path}")),
            revision: map.updated_at,
        });
    }
    let standalone: HashMap<String, (String, &StandaloneApp)> = apps
        .iter()
        .map(|app| {
            let store_id = format!("standalone:{}", app.id);
            (store_id.to_ascii_lowercase(), (store_id, app))
        })
        .collect();
    let containers = platforms.uwp["containers"].as_object().into_iter().flatten();
    let containers: HashMap<String, &str> =
        containers.filter_map(|(family, app)| Some((family.to_ascii_lowercase(), app.as_str()?))).collect();
    let mut marked = HashMap::new();
    let mut parsed = Vec::with_capacity(games.len().min(RESERVED_GAMES));
    let mut total_offers: usize = 0;
    for entry in games.into_values().filter_map(|raw| serde_json::from_str::<Entry>(raw.get()).ok()) {
        let flags = entry.flags.as_u64().unwrap_or_default();
        let mark = Mark { overlay: flags & OVERLAY_SUPPORTED != 0, ..reach.get(&entry.title_id).copied().unwrap_or_default() };
        if mark != Mark::default() {
            marked.insert(entry.id.clone(), mark);
        }
        let Some(title) = titles.get(&entry.title_id) else { continue };
        let mut store_ids = Vec::with_capacity(entry.correlation_ids.len());
        store_ids.extend(entry.correlation_ids.iter().filter_map(|id| StoreId::parse(id)));
        let packaged = store_ids.iter().filter(|id| id.store().eq_ignore_ascii_case("uwp"));
        let package_apps =
            packaged.filter_map(|id| Some((id.clone(), containers.get(&id.id().to_ascii_lowercase())?.to_string()))).collect();
        let thumb = title.thumbnail.as_deref().and_then(art_path);
        let art = |size: u32| thumb.map(|path| format!("{ART_CDN}{}", path.replace("{size}", &size.to_string())));
        let standalone = entry.correlation_ids.iter().filter_map(|id| standalone.get(&id.to_ascii_lowercase()));
        let maps = match maps_of.get(&entry.title_id) {
            Some(list) => {
                total_offers = total_offers.saturating_add(list.len());
                ensure!(total_offers <= MAX_MAP_OFFERS, "catalog exceeds map offer limit");
                list.clone()
            }
            None => Vec::new(),
        };
        parsed.push(Game {
            name: title.name.clone(),
            terms: title.terms.clone(),
            standalone: standalone
                .map(|(store_id, app)| Standalone {
                    store_id: store_id.clone(),
                    launcher: app.launcher.clone(),
                    locators: app.locators.iter().filter_map(locator).collect(),
                })
                .collect(),
            package_apps,
            cover: art(460),
            thumbnail: art(100),
            maps,
            // Wand keeps one trainer per game, under the game's id.
            trainer: entry.trainer.map(|trainer| Offer {
                id: Ref::new(&wand, &entry.id),
                engine: crate::engine(),
                cheats: trainer.cheat_count,
                builds: Some(trainer.supported_versions),
                revision: trainer.updated_at,
                retired: flags & RETIRED != 0,
            }),
            id: Ref::new(&wand, &entry.id),
            title_id: entry.title_id,
            store_ids,
            exe: entry.version_path,
            purchase: entry.purchase_uris,
        });
    }
    *marks.0.write().unwrap_or_else(PoisonError::into_inner) = marked;
    Ok(parsed)
}

pub(crate) fn art_path(path: &str) -> Option<&str> {
    (path.starts_with('/') && !path.starts_with("//") && !path.chars().any(char::is_whitespace)).then_some(path)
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

fn locator(raw: &RawLocator) -> Option<Locator> {
    let value = raw.value.clone();
    Some(match raw.kind {
        LocatorKind::Directory => Locator::Directory(value),
        LocatorKind::RegistryValue => Locator::RegistryValue(value),
        LocatorKind::UninstallKey => Locator::UninstallKey(value),
        LocatorKind::Unknown => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &[u8]) -> Result<Vec<Game>> {
        parse(json, &Marks::default())
    }

    #[test]
    fn reads_games_in_model_terms() {
        let games = read(
            br#"{"games":{
                "1":{"id":"1","titleId":"t","correlationIds":[null,123,"steam:1","Standalone:App","standalone:other","uwp:Game.Pkg_8w","uwp:Odd_8w"],
                     "versionPath":"a.exe",
                     "purchaseUris":[1e400,null,"steam://store/1"],
                     "trainer":{"cheatCount":3,"supportedVersions":[7],"updatedAt":"u"}},
                "2":{"id":"2","titleId":"gone","purchaseUris":null},
                "bad":{"id":null}},
              "titles":{"t":{"name":"Game","terms":["gm"],"thumbnail":"/t/{size}.jpg"}},
              "maps":[{"id":"1","titleId":"t","externalId":"x1","name":"First","thumbnail":"/m/1.webp","updatedAt":"r1"},
                       {"id":"2","titleId":"t","externalId":"x2","name":"Second","thumbnail":"@evil.com/x"},
                       {"id":"3","titleId":"other","externalId":"x3","name":"Elsewhere"}],
              "platforms":{"standalone":{"apps":[{"id":"app","launcher":"l.exe",
                "locators":[{"type":"directory","value":"C:\\G"},{"type":"from-the-future","value":"x"}]},
                {"id":"other","launcher":"o.exe","locators":[]}]},
                "uwp":{"containers":{"game.pkg_8w":"NoEAC","Odd_8w":7},"ignore":["^x"]}}}"#,
        )
        .unwrap();
        let [game] = &games[..] else { panic!("one game with a title") };
        assert_eq!(game.purchase, ["steam://store/1"]);
        assert_eq!((game.name.as_str(), game.exe.as_deref(), &game.terms[..]), ("Game", Some("a.exe"), &["gm".to_owned()][..]));
        let maps: Vec<_> =
            game.maps.iter().map(|m| (m.id.to_string(), m.name.as_str(), m.thumbnail.as_deref(), m.revision.as_deref())).collect();
        assert_eq!(game.id.to_string(), "wand:1");
        assert_eq!(
            maps,
            [("wand:x1".into(), "First", Some("https://api-cdn.wemod.com/m/1.webp"), Some("r1")), ("wand:x2".into(), "Second", None, None)]
        );
        assert_eq!(game.cover.as_deref(), Some("https://api-cdn.wemod.com/t/460.jpg"));
        let offer = game.trainer.as_ref().unwrap();
        assert_eq!(
            (offer.id.to_string(), offer.cheats, offer.builds.as_deref(), offer.revision.as_deref()),
            ("wand:1".into(), 3, Some(&[7][..]), Some("u"))
        );
        let standalone: Vec<_> = game.standalone.iter().map(|app| (app.store_id.as_str(), app.locators.len())).collect();
        assert_eq!(standalone, [("standalone:app", 1), ("standalone:other", 0)]);
        let apps: Vec<_> = game.package_apps.iter().map(|(id, app)| (id.as_str(), app.as_str())).collect();
        assert_eq!(apps, [("uwp:Game.Pkg_8w", "NoEAC")], "by family in any case; a value not text is skipped");
        let odd = br#"{"games":{},"titles":{},"platforms":{"standalone":{"apps":[]},"uwp":null}}"#;
        assert!(read(odd).unwrap().is_empty(), "odd package data is skipped, not the catalog");
    }

    #[test]
    fn a_games_lists_hold_no_spare_room() {
        let games = read(
            br#"{"games":{"1":{"id":"1","titleId":"t","correlationIds":["steam:1"],"purchaseUris":["steam://store/1"]}},
                "titles":{"t":{"name":"T"}},"platforms":{"standalone":{"apps":[]}}}"#,
        )
        .unwrap();
        assert_eq!((games[0].store_ids.capacity(), games[0].purchase.capacity()), (1, 1));
    }

    #[test]
    fn a_trainer_is_retired_only_where_its_own_game_is_flagged() {
        let json =
            br#"{"games":{"1":{"id":"1","titleId":"t","flags":12,"trainer":{}},"2":{"id":"2","titleId":"t","flags":260,"trainer":{}},
            "3":{"id":"3","titleId":"t","flags":"8","trainer":{}}},
            "titles":{"t":{"name":"T"}},"platforms":{"standalone":{"apps":[]}}}"#;
        let retired: Vec<bool> = parse(json, &Marks::default()).unwrap().into_iter().map(|game| game.trainer.unwrap().retired).collect();
        assert_eq!(retired, [true, false, false]);
    }

    #[test]
    fn the_overlay_draws_only_in_a_game_flagged_for_it() {
        let json = br#"{"games":{"k":{"id":"1739","titleId":"t","flags":772},"2":{"id":"2","titleId":"t","flags":4},
            "3":{"id":"3","titleId":"t"},"4":{"id":"4","titleId":"t","flags":"256"}},
            "titles":{},"platforms":{"standalone":{"apps":[]}}}"#;
        let marks = Marks::default();
        parse(json, &marks).unwrap();
        let draws: Vec<bool> = ["1739", "2", "3", "4", "k"].iter().map(|id| marks.of(id).overlay).collect();
        assert_eq!(draws, [true, false, false, false, false]);
        parse(br#"{"games":{},"titles":{},"platforms":{"standalone":{"apps":[]}}}"#, &marks).unwrap();
        assert!(!marks.of("1739").overlay, "a newer catalog replaces the set");
    }

    #[test]
    fn a_title_s_maps_say_whether_its_games_follow_and_teleport_the_player() {
        let json = br#"{"games":{"1":{"id":"1","titleId":"a"},"2":{"id":"2","titleId":"b"},"3":{"id":"3","titleId":"c"}},
            "titles":{},"platforms":{"standalone":{"apps":[]}},
            "maps":[{"titleId":"a","externalId":"x","name":"A1","flags":1},{"titleId":"a","externalId":"y","name":"A2","flags":7},
                {"titleId":"b","externalId":"z","name":"B","flags":7,"supportsTeleport":false},
                {"titleId":"c","externalId":"w","name":"C","flags":"7"}]}"#;
        let marks = Marks::default();
        parse(json, &marks).unwrap();
        let reach = |id| (marks.of(id).live, marks.of(id).teleport);
        assert_eq!([reach("1"), reach("2"), reach("3")], [(true, true), (true, false), (false, false)]);
    }
}
