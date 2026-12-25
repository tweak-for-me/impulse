use super::*;

#[test]
fn a_record_another_launcher_recorded_at_the_folder_shows_and_starts_through_that_one() {
    let mut all = catalog();
    // An edition the scan left out for its same files: the row stands for it under the other launcher's id too.
    let renamed = model::Game { name: "Echoes Renamed".into(), exe: Some("e.exe".into()), ..record("wand:9", "u", "gog:1", Some(&[5])) };
    all[0].exe = Some("e.exe".into());
    all.push(renamed);
    let mut epic = found(Origin::Launcher(StoreId::parse("epic:4").unwrap()), "c:/games/echoes", &[(&all[0].id, Some(7))]);
    epic.matches[0].via = StoreId::parse("gog:1");
    let list = list(&Arc::new(all), vec![epic], Vec::new(), Vec::new(), &temp_paths());
    let game = &list.games[0];
    assert_eq!((game.id.as_str(), game.store.as_deref()), (r"store:epic:4@c:\games\echoes", Some("GOG")), "the row stays the folder's");
    assert_eq!(game.page.as_ref().map(|(launcher, _)| *launcher), Some("GOG Galaxy"));
    assert_eq!(game.target().unwrap().install.origin, Origin::Launcher(StoreId::parse("gog:1").unwrap()));
    assert_eq!(list.sources(game)[0].name, "GOG");
    let finds = list.finds();
    assert!(finds.iter().all(|find| find.name != "Echoes Renamed"), "not a game of its own");
    assert!(finds.iter().any(|find| find.row.as_ref() == Some(&game.id) && find.search.contains("echoes renamed")));
}

#[test]
fn a_catalog_game_has_no_install_and_its_trainer_is_unverified() {
    let mut all = catalog();
    all[0].purchase = vec!["https://www.gog.com/game/echoes".into()];
    all[1].purchase = vec!["steam://run/2".into(), "https://store.steampowered.com/app/2".into()];
    let wand = |id: &str| Ref::parse(id).unwrap();
    let game = browse(&all, &wand("wand:2"), GameId::record(&wand("wand:2")), &temp_paths()).unwrap();
    assert!(!game.installed() && game.support == Support::Unverified && game.stamp.build.is_none() && game.page.is_none());
    assert_eq!((game.id.as_str(), game.store.as_deref(), game.mods), ("wand:2", Some("STEAM"), 24));
    let stores: Vec<_> = game.stores.iter().map(|(store, link)| (store.name, link.as_str())).collect();
    assert_eq!(stores, [("STEAM", "https://store.steampowered.com/app/2"), ("GOG", "https://www.gog.com/game/echoes")]);
    assert!(browse(&catalog(), &wand("wand:9"), GameId::record(&wand("wand:9")), &temp_paths()).is_none());

    // Multi-store URIs in one record and a mismatched record store label both follow destination store.
    let mut single = record("wand:2", "single", "steam:2", Some(&[5]));
    single.purchase = vec!["https://www.gog.com/game/echoes".into(), "https://store.steampowered.com/app/2".into()];
    let browsed = browse(&[single], &wand("wand:2"), GameId::record(&wand("wand:2")), &temp_paths()).unwrap();
    let stores: Vec<_> = browsed.stores.iter().map(|(store, link)| (store.name, link.as_str())).collect();
    assert_eq!(stores, [("STEAM", "https://store.steampowered.com/app/2"), ("GOG", "https://www.gog.com/game/echoes")]);
}

#[test]
fn an_install_gone_from_its_folder_moved_to_the_one_new_install_of_its_app() {
    let paths = temp_paths();
    let all = Arc::new(catalog());
    let at = |location: &Path| found(Origin::Launcher(StoreId::parse("gog:1").unwrap()), &location.to_string_lossy(), &[]);
    let dir = paths.root();
    let (here, gone, new, copy) = (dir.join("here"), dir.join("gone"), dir.join("new"), dir.join("copy"));
    for folder in [&here, &new, &copy] {
        fs::create_dir_all(folder).unwrap();
    }
    let unplugged = ('D'..='Z').map(|drive| PathBuf::from(format!(r"{drive}:\"))).find(|root| !root.exists()).unwrap().join("game");
    let id = |location: &Path| GameId::of(&at(location).install);

    let moved = |paths: &Paths, now: &[Found]| installs::moved(&installs::kept(paths).unwrap().0, now);
    installs::keep(&paths, &[at(&gone)], &Default::default());
    assert_eq!(moved(&paths, &[at(&new)]), [(id(&gone), id(&new))]);
    assert!(moved(&paths, &[at(&new), at(&copy)]).is_empty(), "two new installs: neither");
    assert!(moved(&paths, &[at(&dir.join("listed only"))]).is_empty(), "a new install its folder is not");
    installs::keep(&paths, &[at(&here)], &Default::default());
    assert!(moved(&paths, &[at(&new)]).is_empty(), "its folder is still there: a second copy");
    let ea = |id: &str, record: &Ref| found(Origin::Launcher(StoreId::parse(id).unwrap()), &here.to_string_lossy(), &[(record, None)]);
    let (old, content) = (ea("Origin:Origin.OFR.1", &all[0].id), ea("origin:198196", &all[0].id));
    installs::keep(&paths, std::slice::from_ref(&old), &Default::default());
    assert_eq!(
        moved(&paths, std::slice::from_ref(&content)),
        [(GameId::of(&old.install), GameId::of(&content.install))],
        "another id of it"
    );
    assert!(moved(&paths, &[ea("origin:198196", &all[1].id)]).is_empty(), "another game in its folder");
    installs::keep(&paths, &[at(&unplugged)], &Default::default());
    assert!(moved(&paths, &[at(&new)]).is_empty(), "its drive is not there");

    // Its pick goes along, and the state its id kept.
    let exe = new.join("mod.exe");
    let pick = Pick { record: None, key: id(&gone), found: Some(found(Origin::Picked(exe), &new.to_string_lossy(), &[])), used: true };
    let moved = list(&all, vec![at(&new)], vec![pick], vec![(id(&gone), id(&new))], &paths);
    assert_eq!(moved.moved_to(&id(&gone)), Some(&id(&new)));
    assert_eq!(moved.picks_moved[&id(&gone)].row, Some(id(&new)));
    assert_eq!(moved.games.len(), 1);
}

#[test]
fn a_kept_install_shows_by_its_first_record_still_in_the_catalog() {
    let all = Arc::new(catalog());
    let gone = Ref::parse("wand:99").unwrap();
    let list = list(&all, vec![gog(&[(&gone, None), (&all[3].id, None)])], Vec::new(), Vec::new(), &temp_paths());
    assert_eq!(list.games[0].record_id(), Some(&all[3].id));
}

#[test]
fn an_install_no_record_names_is_a_game_by_its_launchers_name_but_a_tool_is_not_listed() {
    let steam = |id: &str, label: &str, kind| {
        let origin = Origin::Launcher(StoreId::parse(id).unwrap());
        let mut found = found(origin, &format!(r"C:\Steam\{label}"), &[]);
        (found.install.label, found.install.kind) = (Some(label.into()), kind);
        found
    };
    let installs = vec![steam("steam:9", "Unnamed Game", AppKind::Game), steam("steam:10", "Redist", AppKind::Extra)];
    let list = list(&Arc::new(catalog()), installs, Vec::new(), Vec::new(), &temp_paths());
    let shown: Vec<_> = list.games.iter().map(|game| (game.name.as_ref(), game.record_id())).collect();
    assert_eq!(shown, [("Unnamed Game", None)]);
    assert!(list.games[0].support == Support::NoTrainer);
    assert_eq!(list.games[0].hero, Some(model::Image::Url(launchers::steam_hero(9))), "Steam's art by the app's own id");
    let finds = list.finds();
    let unnamed = &finds[searched(&finds, "unnamed")[0]];
    let found = (unnamed.row.as_ref(), unnamed.at, unnamed.name.as_str(), unnamed.store.as_str());
    assert_eq!(found, (Some(&list.games[0].id), None, "Unnamed Game", "STEAM"), "found by its row, as its launcher names it");
}

#[test]
fn the_scan_makes_the_square_of_each_install_it_lists_a_tool_a_record_names_included() {
    let temp = tempfile::tempdir().unwrap();
    let cache = temp.path();
    let all = catalog();
    let tool = |name: &str, matches: &[(&Ref, Option<u32>)]| {
        let icon = cache.join(format!("{name}.png"));
        image::RgbaImage::new(8, 8).save_with_format(&icon, image::ImageFormat::Png).unwrap();
        let mut found = found(Origin::Launcher(StoreId::parse("gog:1").unwrap()), r"C:\GOG\Tool", matches);
        (found.install.kind, found.install.art.icon) = (AppKind::Extra, Some(model::Image::File(icon)));
        found
    };
    let (named, unnamed) = (tool("named", &[(&all[3].id, None)]), tool("unnamed", &[]));
    super::rows::squares(&[named.clone(), unnamed.clone()], &[], cache);
    let square = |found: &Found| crate::media::thumbnail(cache, &found.install.art, crate::media::Squares::Reuse);
    assert!(square(&named).is_some());
    assert_eq!(square(&unnamed), None, "not listed, not made");
}

/// Needs installed games with local artwork. Uses a fresh thumbnail cache and no catalog.
#[test]
#[ignore]
fn installed_previews_without_a_catalog() {
    let paths = temp_paths();
    let (library, _) = scan(&Arc::default(), &Picked::load(&paths).snapshot(), &paths);
    let games = library.games();
    let local = games.iter().filter(|game| matches!(&game.thumbnail, Some(Image::File(file)) if file.is_file())).count();
    let available = games.iter().filter(|game| game.thumbnail.is_some()).count();
    println!("{} games, {local} local previews, {available} with a thumbnail source", games.len());
    assert!(local > 0);
}
