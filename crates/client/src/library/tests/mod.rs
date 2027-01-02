mod choices;
mod collections;
mod editions;
mod groups;
mod imports;
mod listing;
mod picks;
mod search;
mod sources;

use std::{
    fs,
    path::{Path, PathBuf},
};

use model::{AppKind, Image, Install, Match, Offer, Origin, StoreId};

use super::{
    rows::{Pick, installs},
    *,
};
use crate::storage::{Paths, temp_paths};

fn list(all: &Arc<Vec<model::Game>>, found: Vec<Found>, picks: Vec<Pick>, moves: Vec<(GameId, GameId)>, paths: &Paths) -> Library {
    rows::list(all, found, picks, moves, &mut Default::default(), paths)
}

/// An install from `origin` at `location`, of the records `matches` at their builds.
pub(crate) fn found(origin: Origin, location: &str, matches: &[(&Ref, Option<u32>)]) -> Found {
    let install = Install::new(origin, location.into());
    Found {
        install,
        matches: matches.iter().map(|(record, build)| Match { record: (*record).clone(), build: *build, app: None, via: None }).collect(),
        unread: None,
    }
}

fn gog(records: &[(&Ref, Option<u32>)]) -> Found {
    found(Origin::Launcher(StoreId::parse("gog:1").unwrap()), "c:/games/echoes", records)
}

pub(super) fn record(id: &str, title: &str, store: &str, builds: Option<&[u32]>) -> model::Game {
    let id = Ref::parse(id).unwrap();
    let trainer = builds.map(|builds| Offer {
        id: id.clone(),
        engine: model::EngineId::new("e").unwrap(),
        cheats: 24,
        builds: Some(builds.to_vec()),
        revision: Some("r".into()),
        retired: false,
    });
    model::Game {
        id,
        title_id: title.into(),
        name: "Chained Echoes".into(),
        edition: None,
        terms: Vec::new(),
        store_ids: vec![StoreId::parse(store).unwrap()],
        exe: None,
        purchase: Vec::new(),
        standalone: Vec::new(),
        package_apps: Vec::new(),
        cover: None,
        thumbnail: None,
        maps: Vec::new(),
        trainer,
    }
}

/// The `index`-th record, installed from GOG at `build`.
fn listed_at(catalog: Vec<model::Game>, index: usize, build: Option<u32>) -> Library {
    let install = gog(&[(&catalog[index].id, build)]);
    list(&Arc::new(catalog), vec![install], Vec::new(), Vec::new(), &temp_paths())
}

/// The first record, installed from GOG at `build`.
fn listed(catalog: Vec<model::Game>, build: Option<u32>) -> Library {
    listed_at(catalog, 0, build)
}

fn catalog() -> Vec<model::Game> {
    // An Xbox release with the Steam release's trainer.
    let mut shared = record("wand:5", "t", "xbox:5", Some(&[5]));
    shared.trainer.as_mut().unwrap().id = Ref::parse("wand:2").unwrap();
    vec![
        record("wand:1", "t", "gog:1", None),
        record("wand:2", "t", "steam:2", Some(&[5])),
        record("wand:3", "other", "steam:3", Some(&[5])),
        record("wand:4", "t", "epic:4", None),
        shared,
    ]
}

/// Every game chose `to`, of the engine `e`.
fn link(to: &'static str) -> impl Fn(&Game) -> Chosen {
    move |_| Chosen { active: Some(engine()), engines: vec![(engine(), Ref::parse(to), Vec::new())], ..Chosen::default() }
}

fn engine() -> model::EngineId {
    model::EngineId::new("e").unwrap()
}

fn searched(finds: &[Find], query: &str) -> Vec<usize> {
    crate::search::rank(finds, query, finds.len(), |find| (&find.search, "", u8::from(find.row.is_none())))
}

fn with_exe(mut record: model::Game, exe: &str) -> model::Game {
    record.exe = Some(exe.into());
    record
}
