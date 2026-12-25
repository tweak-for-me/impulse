use std::{fs, process::Command};

use model::{AntiCheat, Art, EngineId, Offer};

use super::*;
use crate::{install, stores::found, tests::game};

#[test]
fn the_index_and_install_match_ignore_only_ascii_case_in_full_store_ids() {
    let games = [game("1", Some("game.exe"), &["epic:ns:Äpp"])];
    let index = index_by_store_id(&games);
    for (id, matches) in [("EPIC:NS:ÄPP", true), ("epic:ns:äpp", false), ("gog:ns:Äpp", false), ("epic:Äpp", false)] {
        assert_eq!(index.contains_key(store_key(id).as_ref()), matches);
        assert_eq!(same_install(&games[0], &games[0], &StoreId::parse(id).unwrap()), matches);
    }
}

#[test]
fn a_shared_store_id_still_needs_a_version_file_on_both_sides() {
    let missing = game("1", None, &["gog:1"]);
    let named = game("2", Some("game.exe"), &["gog:1"]);
    assert!(!same_version_file(&missing, &missing));
    assert!(!same_version_file(&missing, &named));
    assert!(!same_version_file(&named, &missing));
}

#[test]
fn a_game_found_by_several_launchers_takes_the_store_its_record_lists_first() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    // An archive as the version file: its first entry date is the build.
    for store in ["steam_5", "steam_6", "gog_7", "gog_8"] {
        fs::create_dir_all(base.join(store)).unwrap();
        fs::write(base.join(store).join("v.jar"), b"PK\x03\x04\0\0\0\0\0\0\0\0\x84\x52").unwrap();
    }
    fs::create_dir_all(base.join("steam_9")).unwrap();
    let versioned = |id, ids| game(id, Some("v.jar"), ids);
    let games = [
        versioned("1", &["gog:7", "steam:5"]),
        versioned("2", &["steam:6"]),
        // No build where its record lists first: the other store's install is the one.
        versioned("3", &["steam:9", "gog:8"]),
        // No version file named: listed, for another release's trainer.
        game("4", None, &["steam:5"]),
        versioned("5", &["steam:9"]),
    ];
    let by_store_id = index_by_store_id(&games);
    let app = |id: &str| found(id, base.join(id.replace(':', "_"))).unwrap();
    let apps = ["steam:5", "steam:6", "gog:7", "steam:9", "gog:8"].map(app);
    let found = launched(&games, &by_store_id, &apps, &[]);
    let expected = ["steam:5 4", "steam:6 2", "gog:7 1", "steam:9 ", "gog:8 3"];
    assert_eq!(records(&found), expected, "a game whose version file is missing is not the record's");
    let found = launched(&games, &by_store_id, &[], &apps);
    assert_eq!(records(&found), ["steam:5 4", "steam:6 2", "gog:7 1", "gog:8 3"], "a probed install is one only with a record");
}

#[test]
fn an_app_is_the_record_its_launcher_names_a_title_one_game_and_a_collections_own_files_stay() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("steam_1");
    fs::create_dir_all(&dir).unwrap();
    for exe in ["v.jar", "dlc.jar"] {
        fs::write(dir.join(exe), b"PK\x03\x04\0\0\0\0\0\0\0\0\x84\x52").unwrap();
    }
    let record = |id, title: &str, name: &str, exe| Game { title_id: title.into(), name: name.into(), ..game(id, Some(exe), &["steam:1"]) };
    let mut games = [
        record("1", "a", "Mafia III", "v.jar"),
        record("2", "a", "Mafia III", "v.jar"),
        record("3", "b", "Mafia III: Definitive Edition", "v.jar"),
        record("4", "c", "Mafia III: Faster, Baby!", "dlc.jar"),
    ];
    let builds = version::build(&dir, "v.jar", false).into_iter().collect();
    games[1].trainer = Some(Offer {
        id: games[1].id.clone(),
        engine: EngineId::new("e").unwrap(),
        cheats: 1,
        builds: Some(builds),
        revision: None,
        retired: false,
    });
    let by_store_id = index_by_store_id(&games);
    let matched = |name: Option<&str>| {
        let app = Install { label: name.map(str::to_owned), ..found("steam:1", dir.clone()).unwrap() };
        let found = launched(&games, &by_store_id, &[app], &[]);
        found[0].matches.iter().map(|matched| matched.record.id().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(matched(Some("MAFIA III - Definitive Edition™")), ["3", "4"]);
    assert_eq!(matched(Some("Mafia III")), ["2", "1", "4"], "the record whose trainer knows the build first");
    assert_eq!(matched(None), ["2", "1", "3", "4"]);
    assert_eq!(matched(Some("Mafia III: Deluxe")), ["2", "1", "3", "4"], "only a whole name names a record");
}

#[test]
fn a_settled_install_merges_the_disks_anti_cheat_into_the_launchers_sorted() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    fs::create_dir_all(base.join("EasyAntiCheat")).unwrap();
    fs::write(base.join("BEService.exe"), []).unwrap();
    let recorded = Install { anti_cheat: vec![AntiCheat::Vac, AntiCheat::BattlEye], ..found("steam:1", base.to_owned()).unwrap() };
    let settled = settled(recorded, &[]);
    assert_eq!(settled.anti_cheat, [AntiCheat::EasyAntiCheat, AntiCheat::BattlEye, AntiCheat::Vac]);
}

#[test]
fn a_package_whose_file_refuses_reading_is_installed_without_a_build() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    let exe = base.join("Game.exe");
    fs::write(&exe, b"MZ").unwrap();
    // Everyone is denied the folder's list and the file's attributes, as on a store package's protected folder.
    let icacls = |path: &Path, args: &[&str]| {
        let done = Command::new("icacls").arg(path).args(args).output().unwrap();
        assert!(done.status.success(), "{done:?}");
    };
    icacls(&exe, &["/deny", "*S-1-1-0:(RA,R)"]);
    icacls(base, &["/deny", "*S-1-1-0:(RD)"]);
    let games = [game("1", Some("Game.exe"), &["uwp:Game_8w"]), game("2", Some("Gone.exe"), &["uwp:Game_8w"])];
    let by_store_id = index_by_store_id(&games);
    let app = found("uwp:Game_8w", base.to_owned()).unwrap();
    let found = launched(&games, &by_store_id, &[app], &[]);
    let picked = install(Some(&games[0]), &games, &exe).map(|found| found.matches[0].build);
    icacls(base, &["/remove:d", "*S-1-1-0"]);
    icacls(&exe, &["/remove:d", "*S-1-1-0"]);
    let found: Vec<_> = found[0].matches.iter().map(|matched| (matched.record.id(), matched.build)).collect();
    assert_eq!(found, [("1", None)], "a missing file is no install");
    assert_eq!(picked, Some(None), "a picked one that refuses reading is there");
}

#[test]
fn a_package_takes_the_application_its_game_names_for_it() {
    let mut halo = game("1", None, &["uwp:Halo_8w", "uwp:Other_8w"]);
    halo.package_apps = vec![(StoreId::parse("uwp:Halo_8w").unwrap(), "NoEAC".into())];
    let install = |id: &str| matched(&halo, &found(id, "C:\\nowhere".into()).unwrap()).app;
    assert_eq!((install("uwp:halo_8w").as_deref(), install("uwp:Other_8w")), (Some("NoEAC"), None));
}

#[test]
fn of_the_trainers_that_know_the_build_one_not_retired_comes_first_then_the_newest() {
    let offered = |id, build, retired, date: &str| {
        let game = game(id, None, &[]);
        let engine = EngineId::new("e").unwrap();
        let offer = Offer { id: game.id.clone(), engine, cheats: 1, builds: Some(vec![build]), revision: Some(date.into()), retired };
        Game { trainer: Some(offer), ..game }
    };
    let first = |games: [Game; 2]| {
        let matched = |game: &Game| Match { record: game.id.clone(), build: Some(5), app: None, via: None };
        ranked(games.iter().map(|game| (game, matched(game))).collect())[0].record.id().to_owned()
    };
    assert_eq!(first([offered("1", 5, true, "2026-02-01"), offered("2", 5, false, "2026-01-01")]), "2");
    assert_eq!(first([offered("1", 5, true, "2026-01-01"), offered("2", 6, false, "2026-02-01")]), "1");
    assert_eq!(first([offered("1", 5, false, "2026-01-01"), offered("2", 5, false, "2026-02-01")]), "2");
    assert_eq!(first([offered("1", 5, false, "2026-01-01"), offered("2", 5, false, "2026-01-01")]), "1");
}

#[test]
fn an_install_matches_by_its_aliases_too() {
    let titled = |id, store_id, title: &str| Game { title_id: title.into(), ..game(id, None, &[store_id]) };
    let games = [titled("1", "epic:app", "a"), titled("2", "epic:ns:item:app", "b")];
    let by_store_id = index_by_store_id(&games);
    let epic = Install { aliases: vec![StoreId::parse("epic:app").unwrap()], ..found("epic:ns:item:app", "C:\\nowhere".into()).unwrap() };
    assert_eq!(records(&launched(&games, &by_store_id, &[epic], &[])), ["epic:ns:item:app 1 2"]);
}

#[test]
fn installs_at_one_location_are_the_first_launchers_and_a_record_starts_through_its_own() {
    let games = [game("1", None, &["uplay:5"]), game("2", None, &["epic:x"]), game("3", None, &["standalone:g"])];
    let by_store_id = index_by_store_id(&games);
    let epic = found("epic:x", "C:\\Games\\G".into()).unwrap();
    let ubisoft = Install { alternates: vec![r"E:\Mount\G".into()], ..found("uplay:5", "c:/games/g/".into()).unwrap() };
    let standalone = found("standalone:g", "C:\\Games\\G".into()).unwrap();
    let found = launched(&games, &by_store_id, &[epic, ubisoft], &[standalone]);
    assert_eq!(records(&found), ["epic:x 1 2 3"]);
    let via: Vec<_> = found[0].matches.iter().map(|matched| matched.via.as_ref().map(StoreId::as_str)).collect();
    assert_eq!(via, [Some("uplay:5"), None, None], "a launcher that starts no game is no route");
    assert!(found[0].install.alternates.contains(&r"E:\Mount\G".into()), "the other launcher's folders count");
}

#[test]
fn a_launcher_whose_ids_no_record_has_is_matched_by_the_version_file() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    for folder in ["ea", "steam", "amazon", "gog"] {
        fs::create_dir_all(base.join(folder)).unwrap();
        fs::write(base.join(folder).join("v.jar"), b"PK\x03\x04\0\0\0\0\0\0\0\0\x84\x52").unwrap();
    }
    let named = |id, name: &str, exe, store_id: &str| Game { name: name.into(), ..game(id, Some(exe), &[store_id]) };
    let games = [
        named("1", "Mass Effect", "v.jar", "origin:Origin.OFR.1"),
        named("2", "Mass Effect", "v.jar", "steam:5"),
        named("3", "Darksiders II", "v.jar", "steam:6"),
        named("4", "Darksiders II", "other.jar", "gog:7"),
        named("5", "Darksiders", "v.jar", "steam:8"),
    ];
    let by_store_id = index_by_store_id(&games);
    let app = |id: &str, folder: &str, label: &str| Install { label: Some(label.into()), ..found(id, base.join(folder)).unwrap() };
    let apps = [
        app("steam:5", "steam", "Mass Effect"),
        app("gog:9", "gog", "Darksiders II"),
        app("amazon:a", "amazon", "DARKSIDERS® II"),
        app("origin:198196", "steam", "Mass Effect"),
        app("origin:198196", "ea", "Mass Effect"),
    ];
    let found = launched(&games, &by_store_id, &apps, &[]);
    assert_eq!(records(&found), ["steam:5 1 2", "gog:9 ", "amazon:a 3", "origin:198196 "], "a record is one install's: the first");
    assert!(found[0].matches.iter().all(|matched| matched.via.is_none()), "Steam's copy starts through Steam");
    assert_eq!(records(&launched(&games, &by_store_id, &apps[4..], &[])), ["origin:198196 1"]);
}

#[test]
fn a_lead_without_art_takes_the_art_of_the_others_at_its_location() {
    let games = [game("1", None, &["epic:x"])];
    let by_store_id = index_by_store_id(&games);
    let url = |text: &str| Some(Image::Url(text.to_owned()));
    let mut epic = found("epic:x", "C:\\Nowhere\\G".into()).unwrap();
    epic.art.cover = url("https://own/cover");
    let mut ubisoft = found("uplay:5", "c:/nowhere/g/".into()).unwrap();
    ubisoft.art = Art { cover: url("https://other/cover"), hero: url("https://other/hero"), icon: None };
    let found = launched(&games, &by_store_id, &[epic, ubisoft], &[]);
    assert_eq!(found.len(), 1);
    let art = &found[0].install.art;
    assert_eq!((art.cover.clone(), art.hero.clone(), art.icon.clone()), (url("https://own/cover"), url("https://other/hero"), None));
}

#[test]
fn an_installs_start_executable_is_its_icon_only_when_it_is_an_exe_file() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    fs::write(base.join("Game.EXE"), b"MZ").unwrap();
    fs::write(base.join("readme.txt"), b"").unwrap();
    let icon = |exe: &str| {
        let install = Install { exe: Some(exe.into()), ..found("epic:x", base.to_owned()).unwrap() };
        settled(install, &[]).art.icon
    };
    assert_eq!(icon("Game.EXE"), Some(Image::File(base.join("Game.EXE"))));
    assert_eq!(icon("readme.txt"), None);
    assert_eq!(icon("missing.exe"), None);
    let art = Art { icon: Some(Image::Url("u".into())), ..Default::default() };
    let own = Install { art, exe: Some("Game.EXE".into()), ..found("epic:x", base.to_owned()).unwrap() };
    assert_eq!(settled(own, &[]).art.icon, Some(Image::Url("u".into())));
}

/// Each install as its store id, then its records' ids.
fn records(found: &[Found]) -> Vec<String> {
    let records = |found: &Found| found.matches.iter().map(|matched| matched.record.id().to_owned()).collect::<Vec<_>>().join(" ");
    found.iter().map(|found| format!("{} {}", found.install.origin.store_id().unwrap().as_str(), records(found))).collect()
}
