use std::fs;

use model::SourceId;

use super::*;
use crate::storage::migrate;

#[test]
fn a_v1_profile_splits_into_its_game_and_trainer_and_survives_a_reload() {
    let dir = std::env::temp_dir().join(format!("impulse-profiles-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let paths = Paths::new(dir.clone());
    fs::write(paths.games(), br#"{"old":{"favorite":true,"save_mods":true,"folded":["PLAYER"]}}"#).unwrap();
    migrate(&paths, &SourceId::new("s").unwrap());
    let (old, trainer) = (GameId::record(&Ref::parse("s:old").unwrap()), Ref::parse("s:old").unwrap());
    let mut profiles = Profiles::load(&paths);
    assert!(profiles.game(&old).favorite && profiles.trainer(&trainer).save_mods);
    assert!(profiles.trainer(&trainer).folded_labels.contains("PLAYER") && profiles.trainer(&trainer).pinned.is_none());
    let new = GameId::record(&Ref::parse("s:new").unwrap());
    assert!(!profiles.game(&new).favorite);
    profiles.edit_game(&new, |game| game.sessions += 1);
    profiles.edit_trainer(&trainer, |trainer| {
        trainer.collect("Boss", "skull", 0).unwrap().keep_mod("a", Some(1.));
    });
    let back = Profiles::load(&paths);
    assert!(back.game(&old).favorite && back.game(&new).sessions == 1);
    assert_eq!(back.trainer(&trainer).collections[0].mods["a"], 1.);

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn games_kept_by_records_merge_into_their_row_and_a_star_keeps_its_record() {
    let dir = std::env::temp_dir().join(format!("impulse-profiles-moved-{}", std::process::id()));
    let paths = Paths::new(dir.clone());
    let record = |id: &str| GameId::record(&Ref::parse(id).unwrap());
    let row = GameId::parse("store:steam:1@c:\\g").unwrap();
    let mut profiles = Profiles::load(&paths);
    let map = Ref::parse("m:isle").unwrap();
    profiles.edit_game(&record("s:1"), |game| (game.sessions, game.played, game.last, game.teleport_lift) = (2, 60, 10, Some(1.)));
    profiles.edit_game(&record("s:2"), |game| game.set_map(&map));
    profiles.edit_game(&record("s:2"), |game| {
        (game.favorite, game.sessions, game.played, game.last, game.teleport_lift) = (true, 1, 5, 5, Some(2.));
        game.set_overlay(Some(OverlayMode::Off));
    });
    profiles.edit_game(&record("s:3"), |game| game.favorite = true);
    // An install that moved: its game goes to the new folder's row, read as no record.
    let (old, new) = (GameId::parse("store:steam:4@c:\\old").unwrap(), GameId::parse("store:steam:4@d:\\new").unwrap());
    profiles.edit_game(&old, |game| (game.favorite, game.hidden) = (true, true));
    let moved_to = |key: &GameId| match key.as_record() {
        Some(of) => (of.id() != "3").then(|| row.clone()),
        None => (*key == old).then(|| new.clone()),
    };
    assert!(profiles.moved(moved_to));
    assert!(profiles.game(&record("s:3")).favorite, "a record no row holds stays");
    assert!(profiles.game(&new).favorite && profiles.game(&new).record.is_none() && !profiles.game(&old).favorite);
    let moved = Profiles::load(&paths);
    assert_eq!(moved.hidden().collect::<Vec<_>>(), [&new]);
    let game = moved.game(&row);
    assert_eq!((game.favorite, game.sessions, game.played, game.last, game.teleport_lift), (true, 3, 65, 10, Some(1.)));
    assert_eq!((game.overlay(), game.map()), (Some(OverlayMode::Off), Some(map)));
    let favorites: HashMap<_, _> = moved.favorites().map(|(id, record)| (id.clone(), record)).collect();
    assert_eq!(favorites[&row], Ref::parse("s:1"), "the first record's, in key order");
    assert!(paths.games().with_extension("v2.json").exists());

    let mut starred = GameProfile::default();
    starred.toggle_favorite(Ref::parse("s:9").as_ref());
    assert_eq!((starred.favorite, starred.record.as_deref()), (true, Some("s:9")));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_chosen_release_is_kept_until_a_newer_one_than_the_user_saw() {
    let release = |id: &str, date: &str| TrainerVersion { id: id.into(), released: Some(date.into()), cheats: 1, builds: Vec::new() };
    let (old, seen, new) = ("2026-11-05T23:23:32Z", "2026-11-22T19:12:07Z", "2026-12-01T00:00:00Z");
    let releases = [release("2", seen), release("1", old)];
    let pick = ReleasePick::new(&releases, 1, Some(old)).unwrap();
    assert!(!pick.outdated(Some(old)) && !pick.outdated(Some(seen)), "the catalog catching up with the list ends nothing");
    assert!(pick.outdated(Some(new)) && !pick.outdated(None));
    assert!(!ReleasePick::new(&releases, 1, Some(new)).unwrap().outdated(Some(new)), "a list older than the catalog");
    assert_eq!(ReleasePick::new(&releases, 2, None), None);

    let trainer = Ref::parse("s:1").unwrap();
    let kept = GameProfile { releases: HashMap::from([(trainer.clone(), pick.clone())]), ..Default::default() };
    let back: GameProfile = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
    let mut row = GameProfile::default();
    assert!(!serde_json::to_string(&row).unwrap().contains("releases"));
    row.absorb(back);
    assert_eq!(row.releases[&trainer], pick, "kept through a restart and a move");
}

#[test]
fn a_game_counts_each_run_and_its_time() {
    let mut game = GameProfile::default();
    game.opened(100);
    game.closed(30);
    game.opened(200);
    game.closed(12);
    assert_eq!((game.sessions, game.played, game.last, game.played_at), (2, 42, 12, 200));
}

#[test]
fn one_game_history_serves_trainers_with_their_own_save_settings() {
    let values = |value| Values::from([("a".to_owned(), value)]);
    let mut on = TrainerProfile { save_mods: true, values: values(1.), ..Default::default() };
    let mut off = TrainerProfile { values: values(2.), ..Default::default() };
    let mut game = GameProfile::default();
    game.opened(5);
    assert_eq!(on.saved(), Some(&values(1.)));
    assert!(off.saved().is_none());
    on.keep(|_| (values(3.), None));
    off.keep(|_| panic!("saving is off"));
    game.closed(20);
    assert_eq!((game.sessions, game.played, game.last), (1, 20, 20));
    assert_eq!((on.values, off.values), (values(3.), values(2.)));
}

#[test]
fn a_game_keeps_its_own_overlay_mode_and_writes_none_without_one() {
    let mut earlier: GameProfile = serde_json::from_str(r#"{"favorite":true}"#).unwrap();
    assert_eq!(earlier.overlay(), None);
    assert!(!serde_json::to_string(&earlier).unwrap().contains("overlay"));
    for mode in [OverlayMode::InGame, OverlayMode::Over, OverlayMode::Off] {
        earlier.set_overlay(Some(mode));
        let back: GameProfile = serde_json::from_str(&serde_json::to_string(&earlier).unwrap()).unwrap();
        assert_eq!(back.overlay(), Some(mode));
    }
    earlier.set_overlay(None);
    assert!(!serde_json::to_string(&earlier).unwrap().contains("overlay"));
}

#[test]
fn a_mode_kept_before_off_existed_reads_as_it_was() {
    let over: GameProfile = serde_json::from_str(r#"{"overlay_in_game":false}"#).unwrap();
    assert_eq!(over.overlay(), Some(OverlayMode::Over));
}
