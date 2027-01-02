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

/// Issue 151: Rise of the Tomb Raider's program was also kept as Command & Conquer 3, whose key comes first.
#[test]
fn a_program_kept_as_two_games_is_the_one_known_by_it() {
    let known = |id: &str, title: &str, exe: &str| model::Game { exe: Some(exe.into()), ..record(id, title, "steam:1", None) };
    let all = Arc::new(vec![
        known("wand:29520", "wrong", r"__Installer\directx\redist\DSETUP.dll"),
        known("wand:81", "right", "ROTTR.exe"),
        known("wand:9", "stub", r"Binaries\Win64\ROTTR.exe"),
    ]);
    let exe = PathBuf::from(r"C:\picked\ROTTR.exe");
    let id = GameId::exe(&exe);
    let pick = |record: &model::Game| Pick {
        key: GameId::record(&record.id),
        record: Some(record.id.clone()),
        found: Some(found(Origin::Picked(exe.clone()), r"C:\picked", &[(&record.id, None)])),
        used: true,
    };
    let list_of = |kept: &[usize]| list(&all, Vec::new(), kept.iter().map(|&at| pick(&all[at])).collect(), Vec::new(), &temp_paths());

    let both = list_of(&[0, 1]);
    assert_eq!(both.games.iter().map(|game| (&game.id, game.record_id())).collect::<Vec<_>>(), [(&id, Some(&all[1].id))]);
    assert!(both.lists(&id, &all[1]) && !both.lists(&id, &all[0]));

    // One already listed as the wrong game is added anew, one the user named themselves is not.
    let (wrong, stub) = (list_of(&[0]), list_of(&[2]));
    assert!(wrong.mistaken(&id, &exe, &[&all[1]]) && !both.mistaken(&id, &exe, &[&all[1]]));
    assert!(wrong.mistaken(&id, &exe, &[&all[0], &all[1]]), "though its own file is beside it too");
    assert!(!stub.mistaken(&id, &exe, &[&all[0]]), "a file of another game beside it proves nothing");

    // Removed, it does not come back as the other.
    let mut picked = Picked::load(&temp_paths());
    for key in [id.clone(), GameId::record(&all[0].id)] {
        picked.set(&key, exe.clone(), None);
    }
    picked.forget(&id);
    assert_eq!(picked.games().next(), None);
}

#[test]
fn a_program_added_before_its_launchers_install_was_listed_joins_that_row() {
    let all = Arc::new(catalog());
    let launcher = gog(&[(&all[0].id, Some(1))]);
    let row = GameId::of(&launcher.install);
    let pick = |path: &str, record: &Ref| Pick {
        key: GameId::exe(Path::new(path)),
        record: Some(record.clone()),
        found: Some(found(Origin::Picked(path.into()), "c:/games/echoes", &[(record, None)])),
        used: true,
    };
    let list_of = |picks| list(&all, vec![launcher.clone()], picks, Vec::new(), &temp_paths());
    let inside = r"C:\Games\Echoes\Binaries\Win64\Echoes.exe";
    let own = GameId::exe(Path::new(inside));

    let mut joined = list_of(vec![pick(inside, &all[0].id)]);
    assert_eq!(joined.games.iter().map(|game| &game.id).collect::<Vec<_>>(), [&row]);
    assert!(joined.games[0].install_in_use().unwrap().origin.is_picked() && joined.games[0].other.is_some());
    assert_eq!(joined.moved_to(&own), Some(&row));

    let paths = temp_paths();
    let (mut picked, mut selections) = (Picked::load(&paths), Selections::load(&paths));
    picked.set(&own, inside.into(), Some(&all[0].id));
    joined.migrate(&mut picked, &mut Links::maps(&paths), &mut selections);
    assert_eq!(picked.games().collect::<Vec<_>>(), [&row]);

    // Another copy, one changed to it, another game of the folder, and a second program stay rows apart.
    let copy = || pick(r"D:\Echoes\Echoes.exe", &all[0].id);
    for apart in [copy(), Pick { key: own.clone(), ..copy() }, pick(inside, &all[2].id)] {
        assert_eq!(list_of(vec![apart]).games.len(), 2);
    }
    let other = || pick(r"C:\Games\Echoes\Other.exe", &all[0].id);
    assert_eq!(list_of(vec![pick(inside, &all[0].id), other()]).games.len(), 2);

    // The pick of a launcher's copy that is gone waits for it, and one whose install moved keeps its row.
    let gone = GameId::parse(r"store:epic:1@d:\echoes").unwrap();
    let kept = || Pick { key: gone.clone(), ..pick(inside, &all[0].id) };
    let apart = list_of(vec![kept()]);
    assert!(apart.games.len() == 2 && apart.moved_to(&gone).is_none());
    let moved = list(&all, vec![launcher.clone()], vec![other(), kept()], vec![(gone.clone(), row.clone())], &temp_paths());
    assert!(moved.moved_to(&gone) == Some(&row) && moved.moved_to(&other().key).is_none());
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
