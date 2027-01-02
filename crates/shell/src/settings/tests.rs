use super::*;

#[test]
fn missing_fields_mean_the_defaults_and_a_moved_accent_is_no_longer_written() {
    let mut prefs: Prefs = serde_json::from_str(r#"{"accent":"CYAN","lead":"number"}"#).unwrap();
    assert!(prefs.accent == "CYAN" && prefs.lead == Lead::Number && prefs.panels == Panels::Top);
    assert!(serde_json::to_string(&prefs).unwrap().contains("CYAN"), "kept until the theme holds it");
    prefs.accent.clear();
    assert!(!serde_json::to_string(&prefs).unwrap().contains("accent"));
}

#[test]
fn native_world_pins_round_trip_without_a_pack_or_resolved_design() {
    let temp = tempfile::tempdir().unwrap();
    let file = Paths::new(temp.path()).settings();
    let original = serde_json::json!({"version":2, "world":{"style":"Diamond","most":30,"size":75,"solid":null}});
    std::fs::write(&file, original.to_string()).unwrap();
    let mut prefs = Stored::<Prefs>::load(file.clone());
    assert_eq!(prefs.world.style, world::Style::Diamond);
    assert!(prefs.is_on(Switch::Banner) && !prefs.is_on(Switch::WithTrainerOnly));
    prefs.edit(|p| {
        p.set_switch(Switch::Banner, false);
        p.set_switch(Switch::WithTrainerOnly, true);
    });
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(saved["no_banner"].as_bool(), Some(true));
    assert_eq!(saved["with_trainer_only"].as_bool(), Some(true));
    assert!(saved.get("pin_style").is_none() && saved["world"].get("design").is_none());
    for field in ["style", "most", "size", "solid"] {
        assert_eq!(saved["world"].get(field), original["world"].get(field));
    }
}

#[test]
fn sounds_start_on_for_the_cues_that_do_not_repeat_and_use_their_own_tone() {
    let prefs: Prefs = serde_json::from_str("{}").unwrap();
    let plays = Cue::ALL.map(|cue| prefs.cues.plays(cue));
    assert_eq!(plays, [true, true, false, false, true, true, true]);
    assert!(Cue::ALL.iter().all(|&cue| prefs.cues.file(cue).is_none()));
    assert!(!prefs.risk_agreed && prefs.accounts_agreed.is_none() && !prefs.skip_exclusive_warning);
}

#[test]
fn a_saved_choice_of_cues_replaces_the_defaults_and_keeps_its_files() {
    let json = r#"{"cues":{"on":["slider"],"files":{"slider":"C:\\clicks\\tick.wav"}}}"#;
    let mut prefs: Prefs = serde_json::from_str(json).unwrap();
    assert!(prefs.cues.plays(Cue::Slider) && !prefs.cues.plays(Cue::ToggleOn));
    assert_eq!(prefs.cues.file(Cue::Slider), Some(Path::new(r"C:\clicks\tick.wav")));
    prefs.cues.set_file(Cue::Slider, None);
    prefs.cues.set(Cue::Slider, false);
    assert_eq!(serde_json::to_string(&prefs.cues).unwrap(), r#"{"on":[],"files":{},"rejected":true}"#);
}

#[test]
fn an_error_sound_keeps_the_legacy_file_map_readable() {
    let mut prefs = Prefs::default();
    prefs.cues.set_file(Cue::Rejected, Some("error.wav".into()));
    let json = serde_json::to_value(prefs).unwrap();
    assert_eq!(json["cues"]["files"], serde_json::json!({}));
    let mut saved: Prefs = serde_json::from_value(json).unwrap();
    assert_eq!(saved.cues.file(Cue::Rejected), Some(Path::new("error.wav")));
    saved.cues.set_file(Cue::Rejected, None);
    assert_eq!(saved.cues.file(Cue::Rejected), None);
}

#[test]
fn the_error_cue_is_on_unless_a_saved_choice_has_every_cue_off() {
    assert!(Prefs::default().cues.plays(Cue::Rejected));
    let kept: Prefs = serde_json::from_str(r#"{"cues":{"on":["button"]}}"#).unwrap();
    assert!(kept.cues.plays(Cue::Rejected));
    let muted: Prefs = serde_json::from_str(r#"{"cues":{"on":[],"files":{}}}"#).unwrap();
    assert!(!muted.cues.plays(Cue::Rejected) && !muted.cues.plays(Cue::Button));
    let json = serde_json::to_string(&muted.cues).unwrap();
    assert!(!serde_json::from_str::<Prefs>(&format!(r#"{{"cues":{json}}}"#)).unwrap().cues.plays(Cue::Rejected));
    let mut chosen: Prefs = serde_json::from_str(r#"{"cues":{"on":[],"rejected":false}}"#).unwrap();
    chosen.cues.set(Cue::Rejected, true);
    assert!(chosen.cues.plays(Cue::Rejected) && !serde_json::to_string(&chosen.cues).unwrap().contains(r#""on":["rejected"#));
}

#[test]
fn a_new_install_draws_the_overlay_in_the_game_and_a_saved_mode_stays() {
    assert_eq!(Prefs::default().overlay(), OverlayMode::InGame);
    assert!(!serde_json::to_string(&Prefs::default()).unwrap().contains("overlay"));
    let mut kept: Prefs = serde_json::from_str(r#"{"overlay_in_game":false}"#).unwrap();
    assert_eq!(kept.overlay(), OverlayMode::Over);
    for mode in [OverlayMode::InGame, OverlayMode::Over, OverlayMode::Off] {
        kept.set_overlay(mode);
        kept = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        assert_eq!(kept.overlay(), mode);
    }
}

#[test]
fn smooth_scrolling_defaults_to_35_and_respects_saved_values() {
    assert_eq!(Prefs::default().smooth_scroll(), 35);
    assert!(!serde_json::to_string(&Prefs::default()).unwrap().contains("smooth_scroll"));
    let prefs: Prefs = serde_json::from_str(r#"{"smooth_scroll":400}"#).unwrap();
    assert_eq!(prefs.smooth_scroll(), 100);
    let off: Prefs = serde_json::from_str(r#"{"smooth_scroll":0}"#).unwrap();
    assert_eq!(off.smooth_scroll(), 0);
}

#[test]
fn the_scroll_speed_is_windows_own_until_set_and_stays_within_its_bounds() {
    assert_eq!(Prefs::default().scroll_speed(), 100);
    assert!(!serde_json::to_string(&Prefs::default()).unwrap().contains("scroll_speed"));
    for (saved, speed) in [(0, 50), (250, 250), (9000, 400)] {
        let prefs: Prefs = serde_json::from_str(&format!(r#"{{"scroll_speed":{saved}}}"#)).unwrap();
        assert_eq!(prefs.scroll_speed(), speed);
    }
}

#[test]
fn the_array_an_older_build_saved_as_sounds_is_ignored() {
    let prefs: Prefs = serde_json::from_str(r#"{"sounds":["toggle"]}"#).unwrap();
    assert!(prefs.cues.plays(Cue::Button));
}

#[test]
fn load_language_picks_only_the_active_shipped_override() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("fr.ftl"), "off = Arrêt\n").unwrap();

    assert_eq!(load_language(dir, Language::find("fr").unwrap()).as_deref(), Some("off = Arrêt\n"));
    assert!(load_language(dir, Language::find("de").unwrap()).is_none());
}
