//! The game source menu offers the launcher's install and an executable the user picked, and another record's trainer.

use std::{collections::HashSet, path::Path};

use model::{Installation, Origin, Ref, SourceId, Text};

use super::{Game, Support};

/// What an entry of a game's source menu does.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// `true`: the install not in use.
    Use(bool),
    Pick,
    Forget,
    /// Another record's trainer, picked by name.
    Trainer,
    /// Back to its own record's trainer.
    OwnTrainer,
    /// A trainer from a file this source imports, as the game's.
    Import(SourceId),
    /// A list of the trainer's releases beside it, never picked itself.
    Version,
}

/// What an entry of the menu says; the shell words it.
#[derive(Clone, Debug, PartialEq)]
pub enum Label {
    /// A launcher's install, by its store.
    Store(String),
    /// A picked executable, by its file name.
    Exe(String),
    Add,
    Change,
    Remove,
    Trainer,
    OwnTrainer,
    /// The import kind's name.
    Import(Text),
    Version,
}

/// The menu: the launcher's install first, then the picked executable, then what to do with one, then the trainer's
/// choice, one import per importing source (`imports`, with its kind's name) and its release; and the entry in use.
pub fn entries(game: &Game, imports: &[(SourceId, Text)]) -> (Vec<(Entry, Label)>, usize) {
    let mut sources: Vec<(bool, &Installation)> = [(false, game.install.as_ref()), (true, game.other.as_ref())]
        .into_iter()
        .filter_map(|(other, install)| Some((other, install?)))
        .collect();
    sources.sort_by_key(|(_, install)| exe(install).is_some());
    let current = sources.iter().position(|(other, _)| !other).unwrap_or_default();
    let picked = sources.iter().any(|(_, install)| exe(install).is_some());
    let mut entries: Vec<(Entry, Label)> = sources
        .into_iter()
        .map(|(other, install)| {
            let label = match &install.origin {
                Origin::Picked(exe) => Label::Exe(exe.file_name().unwrap_or_default().to_string_lossy().into_owned()),
                Origin::Launcher(id) => Label::Store(launchers::store_name(id.store())),
            };
            (Entry::Use(other), label)
        })
        .collect();
    entries.push((Entry::Pick, if picked { Label::Change } else { Label::Add }));
    if picked {
        entries.push((Entry::Forget, Label::Remove));
    }
    entries.push((Entry::Trainer, Label::Trainer));
    if game.trainer_from.is_some() {
        entries.push((Entry::OwnTrainer, Label::OwnTrainer));
    }
    entries.extend(imports.iter().map(|(source, name)| (Entry::Import(source.clone()), Label::Import(name.clone()))));
    // An imported file has no releases.
    let imported = game.trainer_from.as_ref().is_some_and(|from| from.record.is_none());
    if game.support != Support::NoTrainer && !imported {
        entries.push((Entry::Version, Label::Version));
    }
    (entries, current)
}

pub fn exe(install: &Installation) -> Option<&Path> {
    match &install.origin {
        Origin::Picked(exe) => Some(exe),
        Origin::Launcher(_) => None,
    }
}

/// The catalog games that keep their executable where `exe` is, by index (blocking).
pub fn owners(games: &[model::Game], exe: &Path) -> Vec<usize> {
    let owners: HashSet<&Ref> = launchers::owners(games, exe).into_iter().map(|(game, _)| &game.id).collect();
    (0..games.len()).filter(|&at| owners.contains(&games[at].id)).collect()
}

/// `exe` as an install of `game` (blocking); `None` when it is not a file.
pub fn install(game: &model::Game, exe: &Path) -> Option<Installation> {
    launchers::install(game, exe)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use model::{Installation, Origin, Ref, SourceId, StoreId};

    use super::{super::Game, Entry, Label, entries};
    use crate::library::{GameId, Support};

    fn id() -> Ref {
        Ref::parse("s:g").unwrap()
    }

    fn install(origin: Origin) -> Installation {
        Installation { game: id(), origin, location: Default::default(), alternates: Vec::new(), build: None, app: None }
    }

    fn record() -> model::Game {
        model::Game {
            id: id(),
            title_id: String::new(),
            name: "G".into(),
            terms: Vec::new(),
            store_ids: Vec::new(),
            exe: None,
            purchase: Vec::new(),
            standalone: Vec::new(),
            package_apps: Vec::new(),
            cover: None,
            thumbnail: None,
            maps: Vec::new(),
            trainer: None,
        }
    }

    fn game(install: Installation, other: Option<Installation>) -> Game {
        Game {
            id: GameId::of(&id()),
            name: "G".into(),
            search: "g".into(),
            store: None,
            support: Support::NoTrainer,
            mods: 0,
            stamp: Default::default(),
            hero: None,
            thumbnail: None,
            source: Arc::new(record()),
            trainer_from: None,
            others: Vec::new(),
            install: Some(install),
            other,
            page: None,
            stores: Vec::new(),
        }
    }

    #[test]
    fn the_launcher_comes_first_and_a_picked_exe_can_be_changed_or_removed() {
        let steam = install(Origin::Launcher(StoreId::parse("steam:1").unwrap()));
        let exe = install(Origin::Picked(r"C:\g\game.exe".into()));
        let (only, current) = entries(&game(steam.clone(), None), &[]);
        let store = (Entry::Use(false), Label::Store("STEAM".into()));
        assert_eq!((only, current), (vec![store, (Entry::Pick, Label::Add), (Entry::Trainer, Label::Trainer)], 0));
        let (both, current) = entries(&game(exe, Some(steam)), &[]);
        assert_eq!(current, 1);
        assert_eq!(
            both,
            [
                (Entry::Use(true), Label::Store("STEAM".into())),
                (Entry::Use(false), Label::Exe("game.exe".into())),
                (Entry::Pick, Label::Change),
                (Entry::Forget, Label::Remove),
                (Entry::Trainer, Label::Trainer)
            ]
        );
    }

    #[test]
    fn a_game_on_another_records_trainer_can_go_back_to_its_own() {
        let mut linked = game(install(Origin::Launcher(StoreId::parse("gog:1").unwrap())), None);
        let offer = model::Offer { id: Ref::parse("t:1").unwrap(), cheats: 1, builds: None, revision: None };
        linked.trainer_from = Some(crate::library::Choice { offer, name: "T".into(), record: Some(Ref::parse("t:2").unwrap()) });
        assert_eq!(entries(&linked, &[]).0.last(), Some(&(Entry::OwnTrainer, Label::OwnTrainer)));
    }

    #[test]
    fn a_game_on_an_imported_trainer_offers_imports_and_no_releases() {
        let mut imported = game(install(Origin::Launcher(StoreId::parse("gog:1").unwrap())), None);
        let offer = model::Offer { id: Ref::parse("t:1").unwrap(), cheats: 1, builds: None, revision: None };
        imported.trainer_from = Some(crate::library::Choice { offer, name: "T".into(), record: None });
        imported.support = Support::NotChecked;
        let tables = SourceId::new("tables").unwrap();
        let kinds = [(tables.clone(), model::Text::Plain("Table".into()))];
        let tail: Vec<Entry> = entries(&imported, &kinds).0.into_iter().map(|(entry, _)| entry).collect();
        assert_eq!(tail[tail.len() - 3..], [Entry::Trainer, Entry::OwnTrainer, Entry::Import(tables)]);
    }

    #[test]
    fn a_game_with_a_trainer_ends_the_menu_with_its_releases() {
        let mut ready = game(install(Origin::Launcher(StoreId::parse("gog:1").unwrap())), None);
        assert!(entries(&ready, &[]).0.iter().all(|(entry, _)| *entry != Entry::Version));
        ready.support = Support::Ready;
        assert_eq!(entries(&ready, &[]).0.last(), Some(&(Entry::Version, Label::Version)));
    }
}
