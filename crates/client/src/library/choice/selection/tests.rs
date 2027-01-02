use super::*;
use crate::storage::temp_paths;

/// A record's trainer with `record`, else an import.
fn choice(id: &str, engine: &str, record: Option<&str>) -> Choice {
    let offer = model::Offer {
        id: Ref::parse(id).unwrap(),
        engine: model::EngineId::new(engine).unwrap(),
        cheats: 1,
        builds: None,
        revision: None,
        retired: false,
    };
    Choice { offer, name: "".into(), record: record.and_then(Ref::parse), asset: None }
}

#[test]
fn a_chosen_program_is_its_editions_and_goes_with_the_row_until_taken_back() {
    let paths = temp_paths();
    let row = |id| GameId::parse(id).unwrap();
    let (game, moved) = (row("store:steam:1@c:\\g"), row("store:steam:1@d:\\g"));
    let process = |selections: &Selections, game, edition| selections.chosen(game, edition).process;
    let mut selections = Selections::load(&paths);
    selections.set_process(&game, None, Some("Game.exe"));
    selections.use_edition(&game, "one.exe", "two.exe");
    assert_eq!(process(&selections, &game, Some("two.exe")), None, "another edition is another program");
    assert_eq!(process(&selections, &game, Some("one.exe")).as_deref(), Some("Game.exe"));
    selections.moved(|key| (key == &game).then(|| moved.clone()));
    assert_eq!(process(&Selections::load(&paths), &moved, Some("one.exe")).as_deref(), Some("Game.exe"));

    selections.set_process(&game, None, Some("Game.exe"));
    selections.set_process(&game, None, None);
    assert!(!selections.0.games.contains_key(&game), "nothing left to keep");
}

#[test]
fn each_engine_keeps_its_choice_and_going_back_to_its_own_forgets_only_the_one_in_use() {
    let paths = temp_paths();
    let game = GameId::parse("store:steam:1@c:\\g").unwrap();
    // A record that shares another's trainer is kept as itself.
    let (borrowed, table) = (choice("wand:2", "wand", Some("wand:5")), choice("tables:a", "cheat-engine", None));
    let mut selections = Selections::load(&paths);
    selections.choose(&game, None, &borrowed);
    selections.choose(&game, None, &table);
    assert_eq!(Selections::load(&paths).in_use(&game), Ref::parse("tables:a"), "the last engine's, kept");
    selections.choose(&game, None, &borrowed);
    assert_eq!(selections.in_use(&game), Ref::parse("wand:5"), "back to the other engine's choice");
    selections.own(&game, None, Some(&model::EngineId::new("wand").unwrap()));
    assert_eq!(selections.in_use(&game), None, "its own");
    let saved = std::fs::read_to_string(paths.selection()).unwrap();
    assert!(saved.contains("tables:a") && !saved.contains("wand:5"), "the one in use went, the table stayed: {saved}");

    // A row whose own has nothing in use takes a moved one's, keeping its other choices.
    let moved = GameId::parse("store:steam:1@c:\\h").unwrap();
    selections.choose(&moved, None, &borrowed);
    selections.moved(|key| (key == &moved).then(|| game.clone()));
    assert_eq!(selections.in_use(&game), Ref::parse("wand:5"));
    selections.choose(&game, None, &table);
    assert_eq!(selections.in_use(&game), Ref::parse("tables:a"), "the table kept");
}

#[test]
fn a_game_with_no_edition_picked_is_written_as_before_editions() {
    let paths = temp_paths();
    let game = GameId::parse("store:steam:1@c:\\g").unwrap();
    let mut selections = Selections::load(&paths);
    for table in ["tables:a", "tables:b"] {
        selections.choose(&game, None, &choice(table, "ce", None));
    }
    let saved: String = std::fs::read_to_string(paths.selection()).unwrap().split_whitespace().collect();
    assert!(saved.contains(r#":{"active":"ce","choices":{"ce":"tables:b"},"kept":{"ce":["tables:a"]}}}"#), "{saved}");
    assert_eq!(Selections::load(&paths).chosen(&game, None).engines, selections.chosen(&game, None).engines);
}

#[test]
fn choices_from_before_the_first_edition_stay_its_own_through_an_undo_and_a_move() {
    let paths = temp_paths();
    let [game, moved] = ["store:steam:1@c:\\g", "store:steam:1@c:\\h"].map(|id| GameId::parse(id).unwrap());
    let table = choice("tables:a", "ce", None);
    let mut selections = Selections::load(&paths);
    let used = |selections: &Selections, game, edition| selections.chosen(game, edition).engines.pop().unwrap().1;
    selections.choose(&game, None, &table);
    let removed = selections.remove(&game, &table.offer.engine, table.names()).unwrap();
    selections.use_edition(&game, "one.exe", "two.exe");
    selections.restore(removed);
    assert_eq!(used(&selections, &game, Some("two.exe")), None);
    assert_eq!(used(&selections, &game, Some("one.exe")).as_ref(), Some(table.names()));

    // The row it moves to has its own by now: each keeps its edition's.
    let other = choice("tables:b", "ce", None);
    selections.choose(&moved, None, &other);
    selections.moved(|key| (key == &game).then(|| moved.clone()));
    assert_eq!(used(&selections, &moved, None).as_ref(), Some(other.names()));
    assert_eq!(used(&selections, &moved, Some("one.exe")).as_ref(), Some(table.names()));
    selections.use_edition(&moved, "one.exe", "two.exe");
    assert_eq!(used(&selections, &moved, Some("one.exe")).as_ref(), Some(other.names()), "the row's own first");
}

#[test]
fn an_older_links_file_is_pending_until_its_offer_is_listed_then_kept_with_its_engine() {
    let paths = temp_paths();
    let old = r#"{"version": 2, "links": {"wand:1": "wand:2", "store:steam:3@c:\\g": "tables:a"}}"#;
    std::fs::write(paths.trainer_links(), old).unwrap();
    let (record, row) = (GameId::parse("wand:1").unwrap(), GameId::parse("store:steam:3@c:\\g").unwrap());
    let mut selections = Selections::load(&paths);
    assert_eq!(selections.in_use(&record), Ref::parse("wand:2"), "pending, already in use");
    assert!(!paths.selection().exists(), "nothing saved before a change");
    let mut listed = crate::library::tests::record("wand:2", "t", "steam:2", Some(&[1]));
    listed.trainer.as_mut().unwrap().engine = model::EngineId::new("wand").unwrap();
    selections.resolve(&[listed], &[]);
    selections.moved(|key| (key == &record).then(|| GameId::parse("store:steam:9@c:\\h").unwrap()));
    let saved = std::fs::read_to_string(paths.selection()).unwrap();
    assert!(saved.contains(r#""wand": "wand:2""#) && saved.contains(r#""legacy": "tables:a""#), "{saved}");
    let selections = Selections::load(&paths);
    assert_eq!(selections.in_use(&GameId::parse("store:steam:9@c:\\h").unwrap()), Ref::parse("wand:2"), "moved with its row");
    assert_eq!(selections.in_use(&row), Ref::parse("tables:a"), "still pending");
    assert_eq!(std::fs::read_to_string(paths.trainer_links()).unwrap(), old, "the older file left as it is");
    std::fs::write(paths.trainer_links(), r#"{"links": {"wand:5": "wand:6"}}"#).unwrap();
    assert_eq!(Selections::load(&paths).in_use(&GameId::parse("wand:5").unwrap()), None, "read on the first load only");
}

/// Each engine's in use, then its kept ones, as names.
fn listed(selections: &Selections, game: &GameId) -> Vec<(String, Option<String>, Vec<String>)> {
    let names = |id: &Ref| id.to_string();
    let chosen = selections.chosen(game, None).engines.into_iter();
    chosen
        .map(|(engine, current, kept)| (engine.as_str().to_owned(), current.as_ref().map(names), kept.iter().map(names).collect()))
        .collect()
}

#[test]
fn a_new_table_keeps_the_one_it_replaces_and_removing_the_one_in_use_brings_the_newest_back_until_undone() {
    let paths = temp_paths();
    let game = GameId::parse("store:steam:1@c:\\g").unwrap();
    let ce = model::EngineId::new("ce").unwrap();
    let table = |id: &str| choice(id, "ce", None);
    let mut selections = Selections::load(&paths);
    for id in ["tables:a", "tables:b", "tables:c", "tables:a"] {
        selections.choose(&game, None, &table(id));
    }
    let kept =
        |current: &str, kept: &[&str]| vec![("ce".to_owned(), Some(current.to_owned()), kept.iter().map(|k| k.to_string()).collect())];
    assert_eq!(listed(&selections, &game), kept("tables:a", &["tables:c", "tables:b"]), "newest first, none twice");

    let removed = selections.remove(&game, &ce, &Ref::parse("tables:a").unwrap()).unwrap();
    assert_eq!(listed(&Selections::load(&paths), &game), kept("tables:c", &["tables:b"]), "the newest kept takes its place, saved");
    selections.restore(removed);
    assert_eq!(listed(&selections, &game), kept("tables:a", &["tables:c", "tables:b"]), "undone where it was");
    let removed = selections.remove(&game, &ce, &Ref::parse("tables:b").unwrap()).unwrap();
    selections.restore(removed);
    assert_eq!(listed(&selections, &game), kept("tables:a", &["tables:c", "tables:b"]));
    assert!(selections.remove(&game, &ce, &Ref::parse("tables:z").unwrap()).is_none(), "not held: nothing to undo");
    let removed = selections.remove(&game, &ce, &Ref::parse("tables:a").unwrap()).unwrap();
    selections.choose(&game, None, &table("tables:b"));
    selections.restore(removed);
    assert_eq!(listed(&selections, &game), kept("tables:b", &["tables:a", "tables:c"]), "the user's later choice stays in use");
    selections.choose(&game, None, &table("tables:a"));

    selections.purge(&Ref::parse("tables:a").unwrap());
    selections.purge(&Ref::parse("tables:c").unwrap());
    assert_eq!(listed(&selections, &game), kept("tables:b", &[]));
    selections.remove(&game, &ce, &Ref::parse("tables:b").unwrap());
    assert_eq!(selections.chosen(&game, None).active, Some(ce), "the engine stays in use with none");
    assert!(listed(&selections, &game).is_empty());
}

#[test]
fn a_moved_rows_choices_join_the_rows_own_after_them_and_none_is_lost() {
    let paths = temp_paths();
    let (row, moved) = (GameId::parse("store:steam:1@c:\\g").unwrap(), GameId::parse("store:steam:1@d:\\g").unwrap());
    let mut selections = Selections::load(&paths);
    for (game, id) in [(&row, "tables:a"), (&moved, "tables:b"), (&moved, "tables:c"), (&moved, "tables:a")] {
        selections.choose(game, None, &choice(id, "ce", None));
    }
    selections.moved(|key| (key == &moved).then(|| row.clone()));
    let names = |list: &[&str]| list.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    assert_eq!(listed(&selections, &row), [("ce".to_owned(), Some("tables:a".to_owned()), names(&["tables:c", "tables:b"]))]);

    // The row's own engine in use: it takes the moved one's engine, its own table stays in use, none twice.
    let (row, moved) = (GameId::parse("store:steam:2@c:\\g").unwrap(), GameId::parse("store:steam:2@d:\\g").unwrap());
    let wand = choice("wand:2", "wand", Some("wand:2"));
    for id in ["tables:a", "tables:b"] {
        selections.choose(&row, None, &choice(id, "ce", None));
    }
    selections.choose(&row, None, &wand);
    selections.own(&row, None, Some(&wand.offer.engine));
    selections.choose(&moved, None, &choice("tables:a", "ce", None));
    selections.moved(|key| (key == &moved).then(|| row.clone()));
    assert_eq!(listed(&selections, &row), [("ce".to_owned(), Some("tables:b".to_owned()), names(&["tables:a"]))]);
    assert_eq!(selections.chosen(&row, None).active.map(|engine| engine.as_str().to_owned()).as_deref(), Some("ce"));

    // Its own trainer again forgets its engine's choice only.
    selections.choose(&row, None, &wand);
    selections.activate(&row, &model::EngineId::new("ce").unwrap());
    selections.own(&row, None, Some(&model::EngineId::new("wand").unwrap()));
    assert_eq!(listed(&selections, &row), [("ce".to_owned(), Some("tables:b".to_owned()), names(&["tables:a"]))]);
}

#[test]
fn the_ui_writer_coalesces_snapshots_and_drains_the_last_choice_and_group_together() {
    use futures::{StreamExt, executor::block_on};
    let paths = temp_paths();
    let mut choices = Selections::load(&paths);
    let mut saves = choices.writes();
    let game = GameId::parse(r"store:steam:1@c:\g").unwrap();
    let table = choice("test:file", "tables", None);
    let id = choices.new_group("Game", Some(&game), &table.offer.engine, &[]).unwrap();
    choices.choose(&game, None, &table);
    choices.fold(Some(id), true).unwrap();
    choices.close_writes();
    block_on(saves.next()).unwrap().unwrap();
    assert!(block_on(saves.next()).is_none());
    let saved = Selections::load(&paths);
    assert!(saved.groups().get(id).unwrap().folded);
    assert_eq!(saved.groups().of(&table.offer.id), Some(id));
    assert_eq!(saved.in_use(&game), Some(table.offer.id));
}

#[test]
fn a_failed_background_save_reaches_the_ui_and_the_next_snapshot_can_recover() {
    use futures::{StreamExt, executor::block_on};
    let paths = temp_paths();
    let mut choices = Selections::load(&paths);
    let mut saves = choices.writes();
    std::fs::create_dir_all(paths.selection()).unwrap();
    choices.fold(None, true).unwrap();
    assert!(block_on(saves.next()).unwrap().is_err());
    std::fs::remove_dir(paths.selection()).unwrap();
    choices.fold(None, false).unwrap();
    block_on(saves.next()).unwrap().unwrap();
    assert!(paths.selection().is_file());
}
