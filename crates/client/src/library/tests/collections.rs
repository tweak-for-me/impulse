use super::*;

fn pair() -> Arc<Vec<model::Game>> {
    let named = |id, title, store, build, name: &str| model::Game {
        name: name.into(),
        exe: Some("game.exe".into()),
        ..record(id, title, store, Some(&[build]))
    };
    Arc::new(vec![
        named("s:1", "a", "gog:1", 5, "Alpha Quest"),
        named("s:2", "b", "gog:1", 7, "Beta Saga"),
        named("s:3", "a", "epic:3", 9, "Alpha Quest"),
    ])
}

fn install(all: &[model::Game]) -> Found {
    gog(&[(&all[0].id, Some(5)), (&all[1].id, Some(6))])
}

fn shared(all: &Arc<Vec<model::Game>>, found: Found) -> Library {
    list(all, vec![found], Vec::new(), Vec::new(), &temp_paths())
}

#[test]
fn each_title_has_its_own_matches_build_and_trainers_regardless_of_rank() {
    let all = pair();
    let list = shared(&all, install(&all));
    let reversed = shared(&all, gog(&[(&all[1].id, Some(7)), (&all[0].id, None)]));
    assert_eq!(list.games.len(), 2);
    for (at, build, support, others) in [(0, 5, Support::Ready, vec!["s:3"]), (1, 6, Support::UpdatePending, vec![])] {
        let game = &list.games[at];
        let record = &all[at].id;
        assert_eq!(list.row_of(record), Some(&game.id));
        assert_eq!(reversed.row_of(record), Some(&game.id));
        assert_eq!(game.matches().count(), 1);
        let target = game.target().unwrap().matched.unwrap();
        assert_eq!((&target.record, target.build), (record, Some(build)));
        assert_eq!(game.offer().map(|offer| &offer.id), Some(record));
        assert!(game.support == support);
        assert_eq!(game.others().map(|other| other.record.id.to_string()).collect::<Vec<_>>(), others);
    }
    assert_ne!(list.games[0].id, list.games[1].id);
}

#[test]
fn search_does_not_share_names_between_titles_with_the_same_version_file() {
    let all = pair();
    let list = shared(&all, install(&all));
    let finds = list.finds();
    assert_eq!(finds.len(), 2);
    for (query, at) in [("alpha", 0), ("beta", 1)] {
        let found = searched(&finds, query);
        assert_eq!(found.len(), 1, "{query}");
        assert_eq!(finds[found[0]].row.as_ref(), list.row_of(&all[at].id));
    }
}

#[test]
fn an_unlisted_edition_finds_both_installed_copies_of_the_same_title() {
    let mut all = pair();
    let mut edition = with_exe(record("s:4", "deluxe", "gog:1", Some(&[8])), "game.exe");
    edition.store_ids.push(StoreId::parse("epic:3").unwrap());
    edition.name = "Alpha Deluxe".into();
    Arc::make_mut(&mut all).push(edition);
    let epic = found(Origin::Launcher(StoreId::parse("epic:3").unwrap()), "d:/alpha", &[(&all[2].id, None)]);
    let games = list(&all, vec![gog(&[(&all[0].id, None)]), epic], Vec::new(), Vec::new(), &temp_paths());
    let finds = games.finds();
    let hits = searched(&finds, "deluxe");
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|&at| finds[at].row.is_some()));
}

#[test]
fn one_title_or_no_catalog_keeps_the_install_id() {
    let all = pair();
    let found = gog(&[(&all[0].id, Some(5)), (&all[2].id, Some(9))]);
    let id = GameId::of(&found.install);
    let list = shared(&all, found);
    assert_eq!(list.games.len(), 1);
    assert_eq!((&list.games[0].id, list.row_of(&all[0].id), list.row_of(&all[2].id)), (&id, Some(&id), Some(&id)));
    let empty = shared(&Arc::default(), install(&all));
    assert_eq!(empty.games.len(), 1);
    assert_eq!(empty.games[0].id, id);
    assert!(empty.moved_to(&id.member(title(&all[0]))).is_none());
}

#[test]
fn a_member_with_no_trainer_or_version_file_and_a_second_source_are_distinct() {
    let mut all = pair();
    Arc::make_mut(&mut all).push(record("p:1", "a", "gog:1", None));
    let found = gog(&[(&all[0].id, Some(5)), (&all[1].id, Some(6)), (&all[3].id, None)]);
    let list = shared(&all, found);
    assert_eq!(list.games.len(), 3);
    assert_ne!(list.row_of(&all[0].id), list.row_of(&all[3].id));
    assert_eq!(list.games.iter().filter(|game| game.offer().is_none()).count(), 1);
}

#[test]
fn a_hosted_executable_prefers_exact_paths_and_never_guesses_between_equal_matches() {
    let mut all = pair();
    let both = shared(&all, install(&all));
    let exe = Path::new(r"C:\Games\Echoes\game.EXE");
    assert_eq!(both.games_of(exe).len(), 2);
    assert_eq!(both.games_of(Path::new("c:/games/echoes/bin/shared.exe")).len(), 2);
    assert!(both.games_of(Path::new("c:/games/echoes-2/game.exe")).is_empty());
    Arc::make_mut(&mut all)[0].exe = Some("other.exe".into());
    let mut found = install(&all);
    found.install.alternates.push("d:/alternate".into());
    let mut list = shared(&all, found);
    assert_eq!(list.games_of(exe), [list.games[1].id.clone()]);
    assert_eq!(list.games_of(Path::new("D:/alternate/GAME.exe")), [list.games[1].id.clone()]);
    Arc::make_mut(&mut list.games[0]).other = Some(super::found(Origin::Picked(exe.into()), "C:/games/echoes", &[]));
    assert_eq!(list.games_of(exe), [list.games[1].id.clone()], "inactive pick");
    Arc::make_mut(&mut list.games[0]).switch();
    assert_eq!(list.games_of(exe), [list.games[0].id.clone()]);
    let mut launcher = install(&all);
    launcher.install.exe = Some("game.exe".into());
    assert_eq!(shared(&all, launcher).games_of(exe).len(), 2, "shared launcher");
}

#[test]
fn a_move_takes_each_member_and_its_unavailable_pick_to_the_new_folder() {
    let all = pair();
    let found = install(&all);
    let new = GameId::of(&found.install);
    let old = GameId::store(&StoreId::parse("gog:1").unwrap(), Path::new("d:/before"));
    let key = old.member(title(&all[1]));
    let missing = Pick { key: key.clone(), record: Some(all[1].id.clone()), found: None, used: true };
    let mut members = all[..2].iter().map(|game| old.member(title(game))).collect();
    let mut partial = found.clone();
    partial.matches.remove(0);
    let moves = vec![(old.clone(), new.clone())];
    let list = rows::list(&all, vec![partial.clone()], vec![missing], moves, &mut members, &temp_paths());
    assert_eq!(list.games.len(), 1);
    assert_eq!(list.games[0].id, new.member(title(&all[1])));
    assert_eq!(list.picks_moved[&key].row, Some(list.games[0].id.clone()));
    let paths = temp_paths();
    installs::keep(&paths, &[partial], &members);
    let picked = Picked::load(&paths);
    let cached = kept(&all, &picked.snapshot(), &paths).unwrap();
    assert_eq!(cached.games[0].id, list.games[0].id);
    let restored = shared(&all, found);
    for game in &all[..2] {
        assert_eq!(list.moved_to(&old.member(title(game))), restored.row_of(&game.id));
    }
}

#[test]
fn a_shared_pick_moves_to_its_exact_executable_and_stays_there_on_rescan() {
    let paths = temp_paths();
    let dir = paths.root();
    let exe = dir.join("game.exe");
    fs::write(&exe, []).unwrap();
    let mut all = pair();
    Arc::make_mut(&mut all)[0].exe = Some("other.exe".into());
    let mut second = all[1].clone();
    second.id = Ref::parse("s:4").unwrap();
    Arc::make_mut(&mut all)[1].exe = Some("second.exe".into());
    Arc::make_mut(&mut all).push(second);
    let mut found = gog(&[(&all[0].id, Some(5)), (&all[1].id, Some(6)), (&all[3].id, None)]);
    found.install.location = dir.to_owned();
    let base = GameId::of(&found.install);
    let member = base.member(title(&all[1]));
    let mut picked = Picked::load(&paths);
    picked.set(&base, exe, Some(&all[0].id));
    let scan = |picked: &Picked| list(&all, vec![found.clone()], picked.snapshot().installs(&all), Vec::new(), &paths);
    let mut cached = scan(&picked);
    assert!(cached.switch(&member, &mut picked));
    assert_eq!(picked.snapshot().used(&base), Some(false));
    let mut first = scan(&picked);
    assert!(!first.games[1].install_in_use().unwrap().origin.is_picked());
    assert!(first.switch(&member, &mut picked));
    first.migrate(&mut picked, &mut Links::maps(&paths), &mut Selections::load(&paths));
    assert_eq!(first.moved_to(&base), Some(&member));
    let again = scan(&Picked::load(&paths));
    assert!(again.picks_moved.is_empty());
    for listed in [first, again] {
        let game = listed.games.iter().find(|game| game.id == member).unwrap();
        assert_eq!(game.matched().unwrap().record, all[3].id);
        assert!(game.install_in_use().unwrap().origin.is_picked());
        assert_eq!(listed.row_of(&all[0].id), Some(&base.member(title(&all[0]))));
    }
}

#[test]
fn a_missing_members_trainer_and_pick_never_go_to_the_ranked_default() {
    let paths = temp_paths();
    let mut all = pair();
    Arc::make_mut(&mut all).push(record("s:4", "c", "gog:1", None));
    let partial = gog(&[(&all[1].id, Some(7)), (&all[3].id, None)]);
    let base = GameId::of(&partial.install);
    let wanted = base.member(title(&all[0]));
    let mut selections = Selections::load(&paths);
    selections.choose(&base, None, &Choice::record(&all[2]).unwrap());
    let mut library = shared(&all, partial.clone());
    library.migrate(&mut Picked::load(&paths), &mut Links::maps(&paths), &mut selections);
    assert_eq!(selections.in_use(&wanted), Some(all[2].id.clone()));
    assert!(library.games.iter().all(|game| selections.in_use(&game.id).is_none()));
    let custom = found(Origin::Picked("d:/custom/a.exe".into()), "d:/custom", &[(&all[2].id, None)]);
    let pick = Pick { key: base.clone(), record: Some(all[2].id.clone()), found: Some(custom), used: true };
    let library = list(&all, vec![partial], vec![pick], Vec::new(), &paths);
    assert_eq!(library.moved_to(&base), Some(&wanted));
    let picked = library.games.iter().find(|game| game.id == wanted).unwrap();
    assert_eq!(picked.record_id(), Some(&all[2].id));
    assert!(picked.install_in_use().unwrap().origin.is_picked());
}

#[test]
fn a_new_member_of_a_known_collection_keeps_a_scoped_id_even_when_alone() {
    let mut all = pair();
    let mut members = Default::default();
    rows::list(&all, vec![install(&all)], Vec::new(), Vec::new(), &mut members, &temp_paths());
    Arc::make_mut(&mut all).push(record("s:4", "c", "gog:1", None));
    let third = gog(&[(&all[3].id, None)]);
    let wanted = GameId::of(&third.install).member(title(&all[3]));
    let only = rows::list(&all, vec![third], Vec::new(), Vec::new(), &mut members, &temp_paths());
    assert_eq!(only.games[0].id, wanted);
}

#[test]
fn merged_state_follows_the_chosen_title_only_once() {
    let paths = temp_paths();
    let all = pair();
    let base = GameId::of(&install(&all).install);
    let mut selections = Selections::load(&paths);
    let mut links = Links::maps(&paths);
    let mut picked = Picked::load(&paths);
    selections.choose(&base, None, &Choice::record(&all[2]).unwrap());
    links.set(&base, &all[2].id);
    let mut list = shared(&all, gog(&[(&all[1].id, Some(7)), (&all[0].id, None)]));
    list.migrate(&mut picked, &mut links, &mut selections);
    let (a, b) = (&list.games[0].id, &list.games[1].id);
    assert_eq!(list.moved_to(&base), Some(a), "another store's release of the first title");
    assert_eq!(selections.in_use(a), Some(all[2].id.clone()));
    assert_eq!(links.get(a), Some(all[2].id.clone()));
    for id in [b, &base] {
        assert_eq!(selections.in_use(id), None);
        assert_eq!(links.get(id), None);
    }
}
