use super::{imports::table, *};

#[test]
fn grouping_takes_only_unplaced_tables_and_sharing_never_moves_them() {
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let holds = Holds::default();
    let [a, b] = ["a", "b"].map(|id| GameId::parse(id).unwrap());
    let [x, y, z] = ["local:x", "local:y", "local:z"].map(|id| table(id, id));
    let engine = &x.offer.engine;
    s.choose(&a, None, &Choice::imported(&x));
    s.choose(&a, None, &Choice::imported(&y));
    assert_eq!(Selections::load(&paths).groups().iter().count(), 0);
    let imports = [x.clone(), y.clone(), z.clone()];
    let plain = s.new_group("Weekend", None, engine, &imports).unwrap();
    s.change_tables(TableAction::Move(Some(plain)), &[&x], &holds).unwrap();
    assert_eq!(s.ungrouped(&a, engine, &imports), std::slice::from_ref(&y.offer.id));
    let group = s.new_group("First", Some(&a), engine, &imports).unwrap();
    s.fold(Some(group), true).unwrap();
    s.fold(None, true).unwrap();
    s.choose(&a, None, &Choice::imported(&z));
    let other = s.new_group("Second", Some(&b), engine, &[]).unwrap();
    assert!(s.new_group("Again", Some(&b), engine, &imports).is_err());
    let mut s = Selections::load(&paths);
    assert!(s.groups().get(group).unwrap().folded && s.groups().no_group_folded);
    assert_eq!(s.groups().of(&x.offer.id), Some(plain));
    assert_eq!(s.groups().of(&z.offer.id), Some(group));
    let changed = s.change_tables(TableAction::Use(b.clone()), &[&y, &z, &y], &holds).unwrap();
    assert_eq!(changed.done.len(), 2);
    assert_eq!(s.in_use(&b), Some(y.offer.id.clone()));
    assert_eq!(s.chosen(&b, None).engines[0].2, std::slice::from_ref(&z.offer.id));
    assert_eq!(s.groups().of(&y.offer.id), Some(group));
    let off = s.remove(&b, engine, &y.offer.id).unwrap();
    assert_eq!(s.groups().of(&y.offer.id), Some(group));
    s.restore(off);
    s.undo_tables(changed.undo.unwrap(), &imports, &holds).unwrap();
    assert!(s.chosen(&b, None).engines.is_empty());
    s.ungroup(other).unwrap();
    let off = s.remove(&a, engine, &z.offer.id).unwrap();
    assert_eq!(s.groups().of(&z.offer.id), None);
    s.restore(off);
    assert_eq!(s.groups().of(&z.offer.id), Some(group));
    s.ungroup(group).unwrap();
    assert_eq!(s.groups().of(&y.offer.id), None);
    assert_eq!(s.in_use(&a), Some(z.offer.id));
}

#[test]
fn plugin_choices_join_a_game_but_never_its_folder_or_the_users_table_list() {
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let holds = Holds::default();
    let game = GameId::parse("a").unwrap();
    let mut plugin = table("local:asset", "From a plugin");
    plugin.asset = Ref::parse("plugin-demo:assets/one.ct");
    let imports = [plugin, table("local:copy", "Mine")];
    let [plugin, mine] = imports.each_ref();
    let engine = &plugin.offer.engine;
    s.change_tables(TableAction::Use(game.clone()), &[plugin, mine], &holds).unwrap();
    assert_eq!(s.in_use(&game).as_ref(), Some(&plugin.offer.id));
    assert_eq!(s.ungrouped(&game, engine, &imports), std::slice::from_ref(&mine.offer.id));
    let group = s.new_group("One", Some(&game), engine, &imports).unwrap();
    s.choose(&game, None, &Choice::imported(plugin));
    assert_eq!(s.groups().of(&mine.offer.id), Some(group));
    assert_eq!(s.groups().of(&plugin.offer.id), None);
    assert!(s.change_tables(TableAction::Move(Some(group)), &[plugin], &holds).is_err());
    let index = tables::TableIndex::new(&imports, s.groups(), &[], &holds, &Default::default());
    assert!(index.get(&plugin.offer.id).is_none());
    assert!(index.get(&mine.offer.id).is_some());
}

#[test]
fn a_bulk_move_skips_held_choices_and_undo_observes_new_runs_and_edits() {
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let holds = Holds::default();
    let [a, b] = ["a", "b"].map(|id| GameId::parse(id).unwrap());
    let [x, y, z] = ["local:x", "local:y", "local:z"].map(|id| table(id, id));
    let engine = &x.offer.engine;
    let imports = [x.clone(), y.clone(), z.clone()];
    s.new_group("A", Some(&a), engine, &[]).unwrap();
    let group = s.new_group("B", Some(&b), engine, &[]).unwrap();
    s.choose(&a, None, &Choice::imported(&x));
    let _run = holds.hold(a.clone(), engine.clone(), x.offer.id.clone());
    let moved = s.change_tables(TableAction::Move(Some(group)), &[&x, &y], &holds).unwrap();
    assert_eq!(moved.done, std::slice::from_ref(&y.offer.id));
    assert_eq!(moved.running, std::slice::from_ref(&x.offer.id));
    let run = holds.hold(b.clone(), engine.clone(), y.offer.id.clone());
    assert!(s.undo_tables(moved.undo.unwrap(), &imports, &holds).is_err());
    drop(run);
    let removed = s.change_tables(TableAction::Remove(b.clone()), &[&y], &holds).unwrap();
    assert_eq!(s.groups().of(&y.offer.id), None);
    s.undo_tables(removed.undo.unwrap(), &imports, &holds).unwrap();
    let moved = s.change_tables(TableAction::Move(None), &[&y], &holds).unwrap();
    assert!(s.chosen(&b, None).engines.is_empty());
    s.choose(&b, None, &Choice::imported(&z));
    assert!(s.undo_tables(moved.undo.unwrap(), &imports, &holds).is_err());
    s.purge(&z.offer.id);
    assert_eq!(Selections::load(&paths).groups().of(&z.offer.id), None);
}

#[test]
fn using_a_grouped_table_is_not_undone_once_its_group_is_the_games() {
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let holds = Holds::default();
    let game = GameId::parse("a").unwrap();
    let imports = [table("local:x", "X")];
    let x = &imports[0];
    let engine = &x.offer.engine;
    let group = s.new_group("Group", None, engine, &[]).unwrap();
    s.change_tables(TableAction::Move(Some(group)), &[x], &holds).unwrap();
    let used = s.change_tables(TableAction::Use(game.clone()), &[x], &holds).unwrap();
    s.group_game(group, Some(&game), engine, &imports, &holds).unwrap();
    assert!(s.undo_tables(used.undo.unwrap(), &imports, &holds).is_err());
    assert_eq!(s.in_use(&game).as_ref(), Some(&x.offer.id));
}

#[test]
fn changing_the_group_game_adds_links_but_undo_cannot_restore_a_deleted_table() {
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let holds = Holds::default();
    let [a, b] = ["a", "b"].map(|id| GameId::parse(id).unwrap());
    let imports = [table("local:x", "X"), table("local:y", "Y")];
    let [x, y] = imports.each_ref();
    let engine = &x.offer.engine;
    s.choose(&a, None, &Choice::imported(x));
    s.choose(&b, None, &Choice::imported(y));
    let group = s.new_group("Group", Some(&a), engine, &imports).unwrap();
    let hold = holds.hold(b.clone(), engine.clone(), y.offer.id.clone());
    assert!(s.group_game(group, Some(&b), engine, &imports, &holds).is_err());
    drop(hold);
    s.group_game(group, Some(&b), engine, &imports, &holds).unwrap();
    assert_eq!(s.groups().of(&y.offer.id), Some(group));
    assert_eq!(s.chosen(&b, None).engines[0].2, std::slice::from_ref(&x.offer.id));
    assert_eq!(s.in_use(&a).as_ref(), Some(&x.offer.id));
    let moved = s.change_tables(TableAction::Move(None), &[y], &holds).unwrap();
    s.purge(&y.offer.id);
    assert!(s.undo_tables(moved.undo.unwrap(), &imports[..1], &holds).is_err());
    assert_eq!(s.in_use(&b).as_ref(), Some(&x.offer.id));
    assert_eq!(s.groups().of(&y.offer.id), None);
}

#[test]
fn a_failed_save_publishes_neither_the_move_nor_the_link() {
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let a = GameId::parse("a").unwrap();
    let x = table("local:x", "X");
    let group = s.new_group("A", Some(&a), &x.offer.engine, &[]).unwrap();
    fs::remove_file(paths.selection()).unwrap();
    fs::create_dir(paths.selection()).unwrap();
    assert!(s.change_tables(TableAction::Move(Some(group)), &[&x], &Holds::default()).is_err());
    assert!(s.chosen(&a, None).engines.is_empty());
    assert_eq!(s.groups().of(&x.offer.id), None);
}

#[test]
fn a_duplicate_is_not_reassigned_and_a_held_target_does_not_lose_a_new_import() {
    let mut s = Selections::load(&temp_paths());
    let holds = Holds::default();
    let a = GameId::parse("a").unwrap();
    let mut x = table("local:x", "X");
    let group = s.new_group("A", Some(&a), &x.offer.engine, &[]).unwrap();
    assert!(matches!(s.finish_import(Ok(x.clone()), &ImportInto::Group(group), &holds), ImportEnd::Imported { .. }));
    x.duplicate = true;
    assert!(
        matches!(s.finish_import(Ok(x.clone()), &ImportInto::NoGroup, &holds), ImportEnd::AlreadyHere { group: Some(g), .. } if g == group)
    );
    let _run = holds.hold(a.clone(), x.offer.engine, x.offer.id);
    let y = table("local:y", "Y");
    assert!(matches!(s.finish_import(Ok(y), &ImportInto::Game(a), &holds), ImportEnd::Unplaced { .. }));
}

#[test]
fn thousands_of_rows_are_indexed_once_and_promoted_names_are_not_duplicated() {
    use tables::{Column, Row, Section, TableIndex};
    let mut selections = Selections::load(&temp_paths());
    let mut imports = (0..5000)
        .map(|n| {
            let mut t = table(&format!("local:{n}"), &format!("Table {n}"));
            t.imported = Some(n);
            t.offer.cheats = (5000 - n) as u32;
            t
        })
        .collect::<Vec<_>>();
    imports[1].filename = "Alan-Wake_2.ct".into();
    imports[42].name = "alanWAKE2 v1".into();
    let holds = Holds::default();
    let engine = &imports[0].offer.engine;
    let group = selections.new_group("Z", None, engine, &[]).unwrap();
    selections.new_group("a", None, engine, &[]).unwrap();
    selections.change_tables(TableAction::Move(Some(group)), &[&imports[1], &imports[2]], &holds).unwrap();
    selections.fold(Some(group), true).unwrap();
    let _run = holds.hold(GameId::parse("foo").unwrap(), engine.clone(), imports[1].offer.id.clone());
    let rows = TableIndex::new(&imports, selections.groups(), &[], &holds, &Default::default());
    let all = rows.list("", Column::Mods, false, None, &[]);
    assert_eq!((all.total, all.matches.len(), all.rows.len()), (5000, 5000, 5001));
    assert!(matches!(&all.rows[0], Row::Heading(h) if h.total == 0));
    assert!(matches!(&all.rows[1], Row::Heading(h) if h.folded && h.running));
    assert_eq!(all.matches[2], imports[4999].offer.id);
    let filtered = rows.list("WAKE", Column::Name, false, None, &[]);
    assert_eq!((filtered.matches.len(), filtered.rows.len()), (2, 4));
    let named = rows.named("AlAn Wake 2");
    assert_eq!(named.len(), 2);
    assert_eq!(named[0].id, imports[42].offer.id);
    let choose = rows.list("", Column::Name, true, Some("Alan Wake 2"), &[]);
    assert!(matches!(&choose.rows[0], Row::Heading(h) if h.id == Section::Named && h.matched == 2));
    assert_eq!(choose.matches.iter().collect::<std::collections::HashSet<_>>().len(), 5000);
    assert_eq!(choose.matches[0], named[0].id);
    assert!(Arc::ptr_eq(rows.get(&named[0].id).unwrap(), &named[0]));
}

#[test]
fn a_game_suggestion_counts_only_its_unplaced_tables_and_a_pack_never_enters_settings() {
    use model::discovery::{Entry, Target};
    use tables::{Column, TableIndex};
    let paths = temp_paths();
    let mut s = Selections::load(&paths);
    let mut library = listed(catalog(), None);
    let game = library.games()[0].id.clone();
    let imports = [table("local:a", "One"), table("local:b", "Two")];
    let holds = Holds::default();
    let engine = imports[0].offer.engine.clone();
    let group = s.new_group("Already placed", None, &engine, &[]).unwrap();
    s.change_tables(TableAction::Move(Some(group)), &[&imports[1]], &holds).unwrap();
    s.change_tables(TableAction::Use(game.clone()), &[&imports[0], &imports[1]], &holds).unwrap();
    library.select(&mut s, &imports, &[engine]);
    let rows = TableIndex::new(&imports, s.groups(), library.games(), &holds, &Default::default());
    assert_eq!(s.to_group(&game, &imports[0].offer.engine, &rows), 1);
    let packs = [Entry {
        id: Ref::parse("pack:three").unwrap(),
        site: Ref::parse("pack:site").unwrap(),
        host: "Offline".into(),
        name: "Pack table".into(),
        table: true,
        target: Target::Asset("tables/bonus.ct".into()),
        author: None,
        date: None,
        version: None,
        games: None,
        size: None,
        game: None,
    }];
    assert!(rows.list("", Column::Name, false, None, &packs).pack_matches.is_empty());
    let choose = rows.list("bonus", Column::Name, false, Some("Game"), &packs);
    assert_eq!(choose.pack_matches, [packs[0].id.clone()]);
    assert!(choose.matches.is_empty());
    let packs =
        [packs[0].clone(), Entry { id: Ref::parse("pack:four").unwrap(), target: Target::Asset("four.ct".into()), ..packs[0].clone() }];
    let filtered = rows.list("bonus", Column::Name, false, Some("Game"), &packs);
    let mut counts = filtered.rows.iter().filter_map(|row| match row {
        tables::Row::Heading(heading) => Some((heading.matched, heading.total)),
        _ => None,
    });
    assert_eq!(counts.next_back(), Some((1, 2)));
}
