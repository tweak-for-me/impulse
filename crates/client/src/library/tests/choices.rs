use super::*;

#[test]
fn a_game_without_a_trainer_offers_one_release_per_trainer_of_its_title() {
    let list = listed(catalog(), Some(7));
    let game = &list.games[0];
    assert!(game.support == Support::NoTrainer && game.offer().is_none());
    let others: Vec<_> = game.others().map(|other| (other.record.id.to_string(), &*other.store)).collect();
    assert_eq!(others, [("wand:2".to_owned(), "STEAM")]);
}

#[test]
fn a_title_is_its_sources_own() {
    let mut all = catalog();
    all.push(record("plugin-x:1", "t", "steam:8", Some(&[5])));
    let others: Vec<_> = listed(all, Some(7)).games[0].others().map(|other| other.record.id.to_string()).collect();
    assert_eq!(others, ["wand:2"], "another source's title of the same id is not this one");
}

#[test]
fn a_link_lends_another_records_trainer_and_the_game_keeps_its_own_install() {
    let mut list = listed(catalog(), Some(7));
    list.relink(link("wand:2"), &[], &[engine()]);
    let game = &list.games[0];
    assert_eq!(game.offer().map(|offer| offer.id.to_string()).as_deref(), Some("wand:2"));
    assert_eq!((game.id.as_str(), game.store.as_deref(), game.mods), (r"store:gog:1@c:\games\echoes", Some("GOG"), 24));
    assert!(game.support == Support::Unverified, "another store's build is not an update");
    assert_eq!(game.stamp.trainer.as_ref().map(Ref::to_string).as_deref(), Some("wand:2"));

    let mut fits = listed(catalog(), Some(5));
    fits.relink(link("wand:2"), &[], &[engine()]);
    assert!(fits.games[0].support == Support::Ready);
    fits.relink(|_| Chosen::default(), &[], &[engine()]);
    assert!(fits.games[0].support == Support::NoTrainer && fits.games[0].trainer_from().is_none());
}

#[test]
fn a_link_to_a_record_gone_without_a_trainer_or_its_own_means_its_own() {
    let mut all = catalog();
    all.push(record("wand:6", "t", "epic:6", Some(&[8])));
    for to in ["wand:9", "wand:4", "wand:2"] {
        let mut list = listed_at(all.clone(), 1, Some(5));
        list.relink(link("wand:6"), &[], &[engine()]);
        assert_eq!(list.games[0].offer().map(|o| o.id.to_string()).as_deref(), Some("wand:6"));
        list.relink(link(to), &[], &[engine()]);
        let game = &list.games[0];
        assert!(game.trainer_from().is_none(), "{to}");
        assert!(game.support == Support::Ready, "{to}");
        assert_eq!(game.offer().map(|o| o.id.to_string()).as_deref(), Some("wand:2"), "{to}");
    }
}

#[test]
fn another_record_of_the_same_trainer_is_its_link_but_no_new_copy() {
    let mut list = listed(catalog(), Some(5));
    assert_eq!(list.relink(link("wand:2"), &[], &[engine()]).len(), 1);
    assert!(list.relink(link("wand:5"), &[], &[engine()]).is_empty(), "the same trainer");
    assert_eq!(list.games[0].trainer_link().map(Ref::to_string).as_deref(), Some("wand:5"));
}

#[test]
fn switching_between_empty_engine_tabs_still_changes_the_selection() {
    let mut list = listed(catalog(), Some(5));
    let on = [engine(), model::EngineId::new("a").unwrap(), model::EngineId::new("b").unwrap()];
    let pick = |at: usize| {
        let active = Some(on[at].clone());
        move |_: &Game| Chosen { active: active.clone(), ..Chosen::default() }
    };
    list.relink(pick(1), &[], &on);
    let empty = list.games[0].stamp.clone();
    assert_eq!(list.relink(pick(2), &[], &on).len(), 1);
    assert_eq!(list.games[0].stamp, empty);
    assert!(list.relink(pick(2), &[], &on).is_empty());
}

#[test]
fn a_link_to_an_import_uses_it_unchecked_and_follows_its_revision() {
    let import = |revision: &str| Imported {
        offer: Offer {
            id: Ref::parse("tables:a").unwrap(),
            engine: model::EngineId::new("e").unwrap(),
            cheats: 9,
            builds: None,
            revision: Some(revision.into()),
            retired: false,
        },
        name: "Echoes".into(),
        file: None,
        filename: String::new(),
        asset: None,
        duplicate: false,
        imported: None,
        code: None,
    };
    let mut list = listed(catalog(), Some(7));
    list.relink(link("tables:a"), &[], &[engine()]);
    assert!(list.games[0].trainer_from().is_none(), "not imported (yet): its own");
    list.relink(link("tables:a"), &[import("1")], &[engine()]);
    let game = &list.games[0];
    assert!(game.support == Support::NotChecked && game.mods == 9);
    assert_eq!(game.trainer_link().map(Ref::to_string).as_deref(), Some("tables:a"));
    list.relink(link("tables:a"), &[import("2")], &[engine()]);
    assert_eq!(list.games[0].stamp.revision.as_deref(), Some("2"));
}

#[test]
fn the_engine_in_use_shows_its_own_trainer_or_none_and_one_turned_off_gives_way_to_the_games_own() {
    let ce = model::EngineId::new("ce").unwrap();
    let table = Imported {
        offer: Offer { id: Ref::parse("tables:a").unwrap(), engine: ce.clone(), cheats: 9, builds: None, revision: None, retired: false },
        name: "Echoes".into(),
        file: None,
        filename: String::new(),
        asset: None,
        duplicate: false,
        imported: None,
        code: None,
    };
    let chosen = |kept: Vec<Ref>| {
        let ce = ce.clone();
        move |_: &Game| Chosen { active: Some(ce.clone()), engines: vec![(ce.clone(), None, kept.clone())], ..Chosen::default() }
    };
    let mut list = listed_at(catalog(), 1, Some(5));
    list.relink(chosen(vec![Ref::parse("tables:a").unwrap()]), std::slice::from_ref(&table), &[engine(), ce.clone()]);
    let game = &list.games[0];
    assert!(game.offer().is_none() && game.support == Support::NoTrainer, "none in use there, never the own engine's");
    assert!(game.trainer_link().is_none());
    assert_eq!(
        game.tabs.iter().map(|tab| (tab.engine.as_str(), tab.current.is_some(), tab.kept.len())).collect::<Vec<_>>(),
        [("ce", false, 1), ("e", true, 0)]
    );
    assert_eq!(list.keeping(&table.offer.id).count(), 1);

    list.relink(link("tables:a"), std::slice::from_ref(&table), &[engine(), ce.clone()]);
    assert_eq!(list.games[0].offer().unwrap().engine, engine(), "a stale link cannot change an offer's engine");

    list.relink(chosen(Vec::new()), &[], &[engine()]);
    let game = &list.games[0];
    assert_eq!((game.engine.as_ref().map(|e| e.as_str()), game.offer().map(|o| o.id.to_string())), (Some("e"), Some("wand:2".into())));

    // Its own engine off and nothing chosen: the first on, with nothing in use.
    list.relink(|_: &Game| Chosen::default(), &[], std::slice::from_ref(&ce));
    let game = &list.games[0];
    assert_eq!((game.engine.as_ref().map(|e| e.as_str()), game.offer().is_none()), (Some("ce"), true));
}
