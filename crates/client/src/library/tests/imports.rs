use super::*;

pub(super) fn table(id: &str, name: &str) -> Imported {
    let offer = Offer {
        id: Ref::parse(id).unwrap(),
        engine: EngineId::new("local").unwrap(),
        cheats: 3,
        builds: None,
        revision: None,
        retired: false,
    };
    Imported { offer, name: name.into(), imported: None, file: None, filename: String::new(), asset: None, duplicate: false, code: None }
}

#[test]
fn the_first_trained_record_wins_then_the_first_import() {
    let mut games = catalog();
    let mut another = games[4].clone();
    another.trainer.as_mut().unwrap().id = Ref::parse("wand:6").unwrap();
    games.push(another);
    games.insert(0, record("wand:5", "t", "gog:5", None));
    let imports = [table("wand:5", "import"), table("local:a", "first"), table("local:a", "second"), table("wand:1", "fallback")];
    let ids = imports.iter().map(|i| &i.offer.id);
    let choices = choice::lookup(&games, &imports, ids);
    let find = |id: &Ref| choices.get(id);
    let selected = find(&imports[0].offer.id).unwrap();
    assert_eq!(selected.names(), &imports[0].offer.id);
    assert_eq!(selected.offer.id, Ref::parse("wand:2").unwrap());
    assert_eq!(&*find(&imports[1].offer.id).unwrap().name, "first");
    assert_eq!(&*find(&imports[3].offer.id).unwrap().name, "fallback");
    assert!(find(&games[2].id).is_none());
}

#[test]
fn a_pick_uses_the_current_offer_and_never_a_removed_trainer() {
    let mut games = catalog();
    let selected = games[4].id.clone();
    let engine = EngineId::new("replacement").unwrap();
    games[4].trainer.as_mut().unwrap().engine = engine.clone();
    games.reverse();
    assert_eq!(Choice::find(&selected, &games, &[]).unwrap().offer.engine, engine);
    games.iter_mut().find(|game| game.id == selected).unwrap().trainer = None;
    assert!(Choice::find(&selected, &games, &[]).is_none());
    assert!(Choice::find(&selected, &[], &[]).is_none());
}

#[test]
fn groups_match_single_queries_even_with_repeated_kept_choices_and_disabled_engines() {
    let all = Arc::new(catalog());
    let second = found(Origin::Launcher(StoreId::parse("steam:3").unwrap()), "c:/second", &[(&all[2].id, None)]);
    let mut library = list(&all, vec![gog(&[(&all[0].id, None)]), second], vec![], vec![], &temp_paths());
    let imports = [table("local:a", "shared"), table("local:b", "current"), table("local:c", "unused")];
    let [a, b, c] = imports.each_ref().map(|i| &i.offer.id);
    let first = library.games()[0].id.clone();
    let chosen = |game: &Game| Chosen {
        active: None,
        engines: vec![
            (engine(), Ref::parse("wand:5"), vec![]),
            (imports[0].offer.engine.clone(), Some(if game.id == first { a } else { b }.clone()), vec![a.clone(), a.clone()]),
        ],
        ..Chosen::default()
    };
    library.relink(chosen, &imports, &[engine()]);
    let record = Ref::parse("wand:5").unwrap();
    let offer = Ref::parse("wand:2").unwrap();
    let ids = [a, b, c, &record, &offer];
    let groups = library.keeping_many(ids);
    assert_eq!(ids.map(|id| groups[id].len()), [2, 1, 0, 2, 0]);
    for id in ids {
        let single: Vec<_> = library.keeping(id).map(|game| &game.id).collect();
        assert_eq!(groups[id].iter().map(|game| &game.id).collect::<Vec<_>>(), single);
    }
    library.relink(|_| Chosen::default(), &[], &[engine()]);
    assert!(library.keeping_many([a])[a].is_empty());
}
