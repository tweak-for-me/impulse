//! The public catalog, read into model games.

mod cache;
mod wire;

use std::{collections::HashMap, sync::Arc};

use anyhow::{Context, Result, ensure};
use model::{EngineId, Game, Locator, MapOffer, Offer, Ref, SourceId, Standalone, StoreId};
use parking_lot::RwLock;
use serde_json::value::RawValue;

use wire::{Catalog, Entry, LocatorKind, Map, Platforms, RawLocator, StandaloneApp, Title, read};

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
        self.0.read().get(id).copied().unwrap_or_default()
    }
}

/// The games, with what else the catalog says of them in `marks`.
fn parse(json: &[u8], marks: &Marks) -> Result<Vec<Game>> {
    let Catalog { games, titles, platforms, maps } = serde_json::from_slice(json).context("parse catalog")?;
    let index = Index::new(titles, maps, &platforms);
    let mut marked = HashMap::new();
    let mut parsed = Vec::with_capacity(games.len().min(RESERVED_GAMES));
    let mut offers = 0;
    for entry in games.into_values().filter_map(read::<Entry>) {
        let maps = index.maps.get(&entry.title_id);
        let mark = Mark { overlay: entry.flags & OVERLAY_SUPPORTED != 0, ..maps.map(|maps| maps.reach).unwrap_or_default() };
        if mark != Mark::default() {
            marked.insert(entry.id.clone(), mark);
        }
        let Some(title) = index.titles.get(&entry.title_id) else { continue };
        let maps = maps.map_or(&[][..], |maps| &maps.offers);
        offers += maps.len();
        ensure!(offers <= MAX_MAP_OFFERS, "catalog exceeds map offer limit");
        parsed.push(index.game(entry, title, maps));
    }
    *marks.0.write() = marked;
    Ok(parsed)
}

/// What the games' records name by id.
struct Index<'a> {
    source: SourceId,
    engine: EngineId,
    titles: HashMap<String, Title>,
    /// By title.
    maps: HashMap<String, Maps>,
    /// By store id in lowercase, as a record may spell it in any case.
    standalone: HashMap<String, Standalone>,
    /// The application to start, by package family in lowercase.
    containers: HashMap<String, &'a str>,
}

#[derive(Default)]
struct Maps {
    offers: Vec<MapOffer>,
    /// A map follows the player, a map teleports (its `supportsTeleport`, else its flag).
    reach: Mark,
}

impl<'a> Index<'a> {
    fn new(titles: HashMap<String, &'a RawValue>, maps: Vec<&'a RawValue>, platforms: &'a Platforms<'a>) -> Self {
        let source = crate::source();
        let mut by_title: HashMap<String, Maps> = HashMap::new();
        for map in maps.into_iter().filter_map(read::<Map>) {
            let Maps { offers, reach } = by_title.entry(map.title_id).or_default();
            reach.live |= map.flags & LIVE_LOCATION != 0;
            reach.teleport |= map.supports_teleport.as_bool().unwrap_or(map.flags & TELEPORT != 0);
            offers.push(MapOffer {
                id: Ref::new(&source, &map.external_id),
                name: map.name,
                thumbnail: map.thumbnail.as_deref().and_then(art_path).map(|path| format!("{ART_CDN}{path}")),
                revision: map.updated_at,
            });
        }
        let standalone = platforms.standalone.apps.iter().filter_map(|raw| read(raw)).map(standalone);
        let containers = platforms.uwp["containers"].as_object().into_iter().flatten();
        Self {
            source,
            engine: crate::engine(),
            titles: titles.into_iter().filter_map(|(id, raw)| Some((id, read(raw)?))).collect(),
            maps: by_title,
            standalone: standalone.map(|app| (app.store_id.to_ascii_lowercase(), app)).collect(),
            containers: containers.filter_map(|(family, app)| Some((family.to_ascii_lowercase(), app.as_str()?))).collect(),
        }
    }

    fn game(&self, entry: Entry, title: &Title, maps: &[MapOffer]) -> Game {
        let id = Ref::new(&self.source, &entry.id);
        let mut store_ids = Vec::with_capacity(entry.correlation_ids.len());
        store_ids.extend(entry.correlation_ids.iter().filter_map(|id| StoreId::parse(id)));
        let standalone = entry.correlation_ids.iter().filter_map(|id| self.standalone.get(&id.to_ascii_lowercase()));
        let thumbnail = title.thumbnail.as_deref().and_then(art_path);
        let art = |size: u32| thumbnail.map(|path| format!("{ART_CDN}{}", path.replace("{size}", &size.to_string())));
        Game {
            name: title.name.clone(),
            edition: entry.edition.as_str().map(str::trim).filter(|edition| !edition.is_empty()).map(str::to_owned),
            terms: title.terms.clone(),
            standalone: standalone.cloned().collect(),
            package_apps: store_ids.iter().filter_map(|id| Some((id.clone(), self.container(id)?))).collect(),
            cover: art(460),
            thumbnail: art(100),
            maps: maps.to_vec(),
            // Wand keeps one trainer per game, under the game's id.
            trainer: entry.trainer.map(|trainer| Offer {
                id: id.clone(),
                engine: self.engine.clone(),
                cheats: trainer.cheat_count,
                builds: Some(trainer.supported_versions),
                revision: trainer.updated_at,
                retired: entry.flags & RETIRED != 0,
            }),
            id,
            title_id: entry.title_id,
            store_ids,
            exe: entry.version_path,
            purchase: entry.purchase_uris,
        }
    }

    /// The application to start of a Microsoft Store package.
    fn container(&self, id: &StoreId) -> Option<String> {
        let app = id.store().eq_ignore_ascii_case("uwp").then(|| self.containers.get(&id.id().to_ascii_lowercase()))??;
        Some(app.to_string())
    }
}

fn standalone(app: StandaloneApp) -> Standalone {
    Standalone {
        store_id: format!("standalone:{}", app.id),
        launcher: app.launcher,
        locators: app.locators.into_iter().filter_map(locator).collect(),
    }
}

fn locator(RawLocator { kind, value }: RawLocator) -> Option<Locator> {
    Some(match kind {
        LocatorKind::Directory => Locator::Directory(value),
        LocatorKind::RegistryValue => Locator::RegistryValue(value),
        LocatorKind::UninstallKey => Locator::UninstallKey(value),
        LocatorKind::Unknown => return None,
    })
}

pub(crate) fn art_path(path: &str) -> Option<&str> {
    (path.starts_with('/') && !path.starts_with("//") && !path.chars().any(char::is_whitespace)).then_some(path)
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
                     "versionPath":"a.exe","edition":" ME1 ",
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
        assert_eq!(game.edition.as_deref(), Some("ME1"));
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
    fn an_edition_that_is_no_text_or_empty_is_none() {
        let json = br#"{"games":{"1":{"id":"1","titleId":"t","edition":7},"2":{"id":"2","titleId":"t","edition":" "},
            "3":{"id":"3","titleId":"t"}},"titles":{"t":{"name":"T"}},"platforms":{"standalone":{"apps":[]}}}"#;
        let games = read(json).unwrap();
        assert!(games.len() == 3 && games.iter().all(|game| game.edition.is_none()));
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
