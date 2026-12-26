use super::*;

#[test]
fn library_mutations_keep_picked_and_list_in_sync() {
    let paths = temp_paths();
    let all = Arc::new(catalog());
    let launcher = gog(&[(&all[0].id, Some(1))]);
    let gog = GameId::of(&launcher.install);
    let (picked_exe, picked_only_exe) = (PathBuf::from(r"C:\custom\echoes.exe"), PathBuf::from(r"C:\custom\steam.exe"));
    let steam = GameId::exe(&picked_only_exe);
    let mut picked = Picked::load(&paths);
    picked.set(&steam, picked_only_exe.clone(), Some(&all[1].id));
    let alone = found(Origin::Picked(picked_only_exe), "c:/custom", &[(&all[1].id, None)]);
    let mut lib =
        list(&all, vec![launcher], vec![Pick { key: steam.clone(), record: None, found: Some(alone), used: true }], Vec::new(), &paths);
    lib.pick(&gog, found(Origin::Picked(picked_exe), "c:/custom", &[(&all[0].id, None)]), &mut picked, &mut Selections::load(&paths));
    assert_eq!(picked.snapshot().used(&gog), Some(true));
    assert!(lib.switch(&gog, &mut picked));
    assert_eq!(picked.snapshot().used(&gog), Some(false));
    assert!(matches!(lib.forget(&gog, &mut picked), Forgotten::Switched));
    assert_eq!(picked.snapshot().used(&gog), None);
    let Forgotten::Removed(without) = lib.forget(&steam, &mut picked) else { panic!("expected removal") };
    assert_eq!(picked.snapshot().used(&steam), None);
    assert_eq!(without.games.len(), 1);
    assert_eq!(without.row_of(&all[0].id), Some(&gog));
}

#[test]
fn a_pick_kept_by_its_record_goes_to_that_records_launcher_row_else_to_a_row_of_its_own() {
    let all = Arc::new(catalog());
    let launcher = gog(&[(&all[0].id, Some(1))]);
    let row = GameId::of(&launcher.install);
    let exe = |name: &str| PathBuf::from(format!(r"C:\picked\{name}.exe"));
    let pick = |key: GameId, name: &str, record: &Ref| Pick {
        record: Some(record.clone()),
        key,
        found: Some(found(Origin::Picked(exe(name)), r"C:\picked", &[(record, None)])),
        used: true,
    };
    let older = |at: usize| GameId::record(&all[at].id);
    let list_of = |picks| list(&all, vec![launcher.clone()], picks, Vec::new(), &temp_paths());

    let moved = list_of(vec![pick(older(0), "a", &all[0].id), pick(older(1), "b", &all[1].id)]);
    assert_eq!(moved.moved_to(&older(0)), Some(&row));
    assert_eq!(moved.moved_to(&older(1)), Some(&GameId::exe(&exe("b"))));
    let game = moved.games.iter().find(|game| game.id == row).unwrap();
    assert!(game.location() == Some(Path::new(r"C:\picked")) && game.other.is_some(), "attached, used");

    // The row's own pick stays, its file there or not: the older one is a row apart.
    let both = list_of(vec![pick(older(0), "a", &all[0].id), pick(row.clone(), "c", &all[0].id)]);
    let missing = Pick { found: None, ..pick(older(0), "a", &all[0].id) };
    let deferred = list_of(vec![missing, pick(row.clone(), "c", &all[0].id)]);
    assert_eq!(deferred.moved_to(&older(0)), None);
    assert_eq!(both.moved_to(&older(0)), Some(&GameId::exe(&exe("a"))));
    assert_eq!(both.games.len(), 2);
    let gone = Pick { found: None, ..pick(row.clone(), "c", &all[0].id) };
    let reserved = list_of(vec![pick(older(0), "a", &all[0].id), gone]);
    assert_eq!(reserved.moved_to(&older(0)), Some(&GameId::exe(&exe("a"))));

    // Nor does it take a row's key that a pick whose file is gone holds.
    let held = Pick { found: None, ..pick(GameId::exe(&exe("b")), "b", &all[1].id) };
    let reserved = list_of(vec![held, pick(older(1), "b", &all[1].id)]);
    assert!(reserved.picks_moved.is_empty() && reserved.games.len() == 1);

    // One whose record left the catalog is a row with none, where the record's state follows it.
    let gone = Ref::parse("wand:99").unwrap();
    let left =
        list_of(vec![Pick { found: Some(found(Origin::Picked(exe("d")), r"C:\picked", &[])), ..pick(GameId::record(&gone), "d", &gone) }]);
    let to = GameId::exe(&exe("d"));
    assert!(left.row_of(&gone) == Some(&to) && left.games.iter().any(|game| game.id == to && game.record.is_none()));

    // Without a catalog nothing moves: an older key stays a row of its own, the launcher's install one with no record.
    let none = list(&Arc::new(Vec::new()), vec![launcher.clone()], vec![pick(older(0), "a", &all[0].id)], Vec::new(), &temp_paths());
    assert!(none.picks_moved.is_empty() && none.games.len() == 2 && none.games.iter().all(|game| game.record.is_none()));
    assert!(none.games.iter().any(|game| game.id == older(0)));

    let collection = gog(&[(&all[2].id, Some(5)), (&all[0].id, Some(1))]);
    let own = GameId::exe(&exe("x"));
    let placed =
        list(&all, vec![collection], vec![pick(own.clone(), "x", &all[0].id), pick(older(0), "a", &all[0].id)], Vec::new(), &temp_paths());
    let member = row.member(title(&all[0]));
    assert_eq!(placed.moved_to(&older(0)), Some(&member));
    assert!(placed.games.iter().any(|game| game.id == own));
    let game = placed.games.iter().find(|game| game.id == member).unwrap();
    assert!(game.install_in_use().unwrap().origin.is_picked());
    assert_eq!(game.other.as_ref().unwrap().matches[0].record, all[0].id);
}
