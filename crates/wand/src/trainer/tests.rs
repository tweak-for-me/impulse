use model::Chord;

use super::{controls::cheat, *};
use crate::texts;

const JSON: &str = r#"{
    "blueprint": {"cheats": [
        {"uuid": "a", "name": "Health", "category": "player", "type": "toggle", "hotkeys": [[16, 112]], "flags": 1},
        {"uuid": "b", "name": "Crit", "category": "player", "type": "number",
         "hotkeys": [[18, 117], [16, 117]], "args": {"min": 0, "max": 1000, "step": 10, "button": "set"}},
        {"uuid": "c", "name": "Time", "category": "world", "type": "selection",
         "args": {"options": ["Noon", 2, {"label": "Night", "value": 3}, {"value": "Dawn"}]}},
        {"uuid": "d", "name": "New", "category": "world", "type": "from-the-future", "args": {"value": 10}},
        {"uuid": "e", "name": "Gold", "category": "world", "type": "incremental", "args": {"options": [-10, 5]}},
        {"uuid": "f", "name": "Speed", "category": "world", "type": "scalar", "parent":"a",
         "args": {"options":[1,0.75,0.1],"default":"0.75","postfix":"x","button":"set"}}
    ]},
    "pinnedMods": ["b"],
    "loaderArgs": {"binaryHash": "kept"}
}"#;

#[test]
fn parses_every_control_shape() {
    let trainer: Trainer = serde_json::from_str(JSON).unwrap();
    let pinned = trainer.pinned_mods;
    let cheats: Vec<model::Cheat> = trainer.blueprint.cheats.into_iter().map(|c| cheat(c, &HashMap::new())).collect();
    assert!(cheats[0].kind == model::Kind::Toggle && cheats[0].args.button.is_none() && cheats[0].key.is_none());
    assert_eq!(cheats[1].hotkeys, [Chord::from_vks(&[18, 117]), Chord::from_vks(&[16, 117])]);
    assert_eq!((cheats[1].args.button, cheats[1].args.step), (Some(model::Apply::Set), Some(10.)));
    assert_eq!(cheats[2].args.options, ["Noon", "2", "Night", "Dawn"]);
    assert_eq!((cheats[2].args.pressed, cheats[3].args.pressed), (1., 10.));
    assert!(cheats[3].kind == model::Kind::Unknown);
    assert!(cheats[4].kind == model::Kind::Selection && cheats[4].args.once);
    assert_eq!(cheats[4].args.button, Some(model::Apply::Add));
    assert_eq!(cheats[4].args.options, ["-10", "+5"]);
    assert_eq!(cheats[5].kind, model::Kind::Selection);
    assert_eq!(cheats[5].args.presets, [1., 0.75, 0.1]);
    assert_eq!(cheats[5].args.options, ["1x", "0.75x", "0.1x"]);
    assert_eq!((cheats[5].args.initial, cheats[5].args.button), (Some(0.75), None));
    assert_eq!((cheats[5].shown.related.as_deref(), cheats[5].parent.as_deref()), (Some("a"), None));
    // Only a cheat flagged for it comes back at the next run.
    assert!(!cheats[0].args.unkept && cheats[1].args.unkept);
    assert_eq!(pinned, ["b"]);
}

#[test]
fn outputs_use_original_instructions_and_broken_or_malformed_controls_cannot_fire() {
    let raw = serde_json::json!({"blueprint":{"cheats":[
        {"uuid":"r","type":"selection","category":"a","name":"Room","target":"room","hotkeys":[[112]],
         "instructions":"Selecting an option does nothing.","args":{"options":["Unknown","Outside"]}},
        {"uuid":"n","type":"number","category":"a","name":"Left","target":"left",
         "instructions":"This mod is for information only. Changing it has no effect."},
        {"uuid":"s","type":"slider","category":"a","name":"Speed","flags":1,
         "instructions":"It has no effect while swimming.","args":{"min":0.1,"max":5,"step":0.1,"default":1}},
        {"uuid":"b","type":"toggle","category":"a","name":"Broken","hotkeys":[[112]]},
        {"uuid":"m","type":"number","category":"a","name":"Bad","args":{"button":{}}},
        {"uuid":"p","type":"scalar","category":"a","name":"Bad","args":{"options":[1,"NaN"]}}
    ]},"brokenCheatUuids":["b"]});
    let mut trainer: Trainer = serde_json::from_value(raw.clone()).unwrap();
    trainer.strings.insert("Selecting an option does nothing.".into(), "translated".into());
    let rows = model_cheats(trainer);
    assert!(rows[..2].iter().all(|r| r.kind == model::Kind::Readout && r.hotkeys.is_empty() && r.key.is_some()));
    assert_eq!(rows[0].instructions.as_deref(), Some("translated"));
    assert_eq!(rows[0].args.options, ["Unknown", "Outside"]);
    assert_eq!((rows[2].kind, rows[2].args.initial, rows[2].args.unkept), (model::Kind::Slider, Some(1.), true));
    assert!(rows[3..].iter().all(|r| r.kind == model::Kind::Unknown && r.hotkeys.is_empty()));
    assert!(rows[3].shown.unsupported.is_some());
    let mut allowed: Trainer = serde_json::from_value(raw).unwrap();
    allowed.blueprint.flags = RESTORES;
    assert!(!model_cheats(allowed)[2].args.unkept);
}

#[test]
fn a_negative_start_needs_a_negative_lower_bound() {
    let trainer: Trainer = serde_json::from_value(serde_json::json!({"blueprint":{"cheats":[
        {"uuid":"a","name":"A","category":"a","type":"number","args":{"default":-5,"max":10}},
        {"uuid":"b","name":"B","category":"a","type":"slider","args":{"default":-5,"min":-10,"max":10}}
    ]}}))
    .unwrap();
    let rows = model_cheats(trainer);
    assert_eq!((rows[0].args.initial, rows[1].args.initial), (Some(0.), Some(-5.)));
}

#[test]
fn selections_only_wait_for_a_button_when_declared() {
    let selection = |button: Value, flags| {
        let raw = serde_json::json!({"uuid":"x", "name":"Choice", "category":"player", "type":"selection",
            "flags":flags, "args":{"button":button, "options":["A", "B"]}});
        let row = cheat(serde_json::from_value(raw).unwrap(), &HashMap::new());
        (row.args.button, row.args.once)
    };
    assert_eq!(selection(Value::Null, 0), (None, false));
    assert_eq!(selection(false.into(), 0), (None, false));
    assert_eq!(selection(true.into(), 0), (Some(model::Apply::Set), true));
    assert_eq!(selection("add".into(), 0), (Some(model::Apply::Add), true));
    assert_eq!(selection("set".into(), RESTORES), (Some(model::Apply::Set), false));
}

/// Wand sends an empty object as `[]` (Spyro Reignited Trilogy's trainer has cheats with `"args": []`).
#[test]
fn an_empty_array_where_args_are_expected_means_none() {
    let json = r#"{
        "blueprint": {"cheats": [{"uuid": "a", "name": "Health", "category": "player", "type": "toggle", "args": []}]},
        "loaderArgs": []
    }"#;
    let trainer: Trainer = serde_json::from_str(json).unwrap();
    let cheats = model_cheats(trainer);
    assert!(cheats.len() == 1 && cheats[0].args.min.is_none() && cheats[0].args.options.is_empty());
}

#[test]
fn malformed_cheat_and_null_fields_are_skipped_without_dropping_valid_cheats() {
    let json = r#"{
        "blueprint": {"cheats": [
            {"uuid": "ok", "name": "Health", "category": "player", "type": "toggle", "target": null, "hotkeys": [null, [16, 112]]},
            {"uuid": "bad", "name": 123, "category": "player", "type": "toggle"}
        ]},
        "pinnedMods": null,
        "gameEvents": null
    }"#;
    let trainer: Trainer = serde_json::from_str(json).unwrap();
    let cheats = model_cheats(trainer);
    assert_eq!(cheats.len(), 1);
    assert_eq!(cheats[0].id, "ok");
    assert_eq!(cheats[0].hotkeys, [None, Chord::from_vks(&[16, 112])]);
}

#[test]
fn disk_copy_keeps_the_whole_response_and_separates_distinct_ids() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let stamp = Stamp { updated_at: Some("2026-01-01T00:00:00Z".to_owned()), version: Some(7), locale: "fr-FR".to_owned() };
    let stored = Stored {
        game_id: Some("82102".to_owned()),
        stamp: stamp.clone(),
        answer: Answer { trainer: serde_json::from_str(JSON).unwrap(), i18n: Value::Null },
    };
    let path = file(dir, "82102", None).unwrap();
    assert!(path.ends_with("trainers/82102.json"));
    assert!(file(dir, "../82102", None).is_none() && file(dir, "1", Some("a/b")).is_none());
    disk::replace(&path, &serde_json::to_vec(&stored).unwrap()).unwrap();
    let (trainer, found) = cached(dir, "82102", None).unwrap();
    assert!(found == stamp && trainer.blueprint.cheats.len() == 6);
    assert!(fs::read_to_string(&path).unwrap().contains("binaryHash"));
    fs::remove_dir_all(dir).unwrap();
    assert!(cached(dir, "82102", None).is_none());
}

fn stored_copy(stored: &Value) -> (Trainer, Stamp) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    disk::replace(&file(dir, "1", None).unwrap(), &serde_json::to_vec(stored).unwrap()).unwrap();
    cached(dir, "1", None).unwrap()
}

fn translated(i18n: Value) -> Value {
    serde_json::json!({
        "stamp": {"updated_at": null, "version": null, "locale": "fr-FR"},
        "trainer": {"blueprint": {"cheats": [
            {"uuid": "a", "name": "Health", "category": "player", "target": "hp", "type": "toggle",
             "description": "Never die", "instructions": "Press once"},
            {"uuid": "b", "name": "Gold", "category": "odd", "type": "toggle", "description": "Kept"}]}},
        "i18n": i18n
    })
}

fn model_cheats(trainer: Trainer) -> Vec<model::Cheat> {
    trainer.blueprint.controls(&trainer.strings, &trainer.broken_cheat_uuids)
}

#[test]
fn a_stored_translation_reaches_name_description_and_instructions() {
    let i18n = serde_json::json!({"locale": "fr-FR", "strings": {
        "Health": "Santé", "Never die": "Ne jamais mourir", "Press once": "Appuyez une fois", "bad": 3}});
    let (trainer, stamp) = stored_copy(&translated(i18n));
    assert_eq!(stamp.locale, "fr-FR");
    let [health, gold] = &model_cheats(trainer)[..] else { panic!("two cheats") };
    assert_eq!(
        (health.name.as_str(), health.description.as_deref(), health.instructions.as_deref()),
        ("Santé", Some("Ne jamais mourir"), Some("Appuyez une fois"))
    );
    assert_eq!((health.id.as_str(), health.category.as_str(), health.key.as_deref()), ("a", "player", Some("hp")));
    assert_eq!((gold.name.as_str(), gold.description.as_deref()), ("Gold", Some("Kept")));
    assert!(health.category_name == Some(texts::text(texts::CATEGORY_PLAYER)));
    assert!(gold.category_name.is_none());
}

#[test]
fn notes_come_in_the_answers_language_and_blank_ones_are_none() {
    let strings = HashMap::from([("Restart after a mission".to_owned(), "Relancez après une mission".to_owned())]);
    assert_eq!(notes(&Value::from("Restart after a mission"), &strings).as_deref(), Some("Relancez après une mission"));
    assert_eq!(notes(&Value::from("  Untranslated\n"), &strings).as_deref(), Some("Untranslated"));
    for blank in [Value::from(" \n"), Value::Null, Value::from(3)] {
        assert_eq!(notes(&blank, &strings), None, "{blank}");
    }
}

#[test]
fn a_missing_or_bad_i18n_keeps_the_english() {
    for i18n in [Value::Null, serde_json::json!("x"), serde_json::json!({"strings": [1]})] {
        let (trainer, _) = stored_copy(&translated(i18n));
        assert!(trainer.strings.is_empty());
        assert_eq!(model_cheats(trainer)[0].name, "Health");
    }
}

#[test]
fn a_copy_is_the_release_asked_for_or_none() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut stored = translated(Value::Null);
    stored["trainer"]["id"] = Value::from(50920);
    disk::replace(&file(dir, "1", Some("50920")).unwrap(), &serde_json::to_vec(&stored).unwrap()).unwrap();
    assert!(cached(dir, "1", Some("50920")).is_some_and(|(trainer, _)| trainer.id == 50920));
    // A copy under the file of one release that holds another.
    stored["trainer"]["id"] = Value::from(41);
    disk::replace(&file(dir, "1", Some("50920")).unwrap(), &serde_json::to_vec(&stored).unwrap()).unwrap();
    assert!(cached(dir, "1", Some("50920")).is_none());
}

#[test]
fn a_release_is_stale_only_in_another_language() {
    let (revision, locale) = (Some("r1".to_owned()), "fr-FR".to_owned());
    let of = |revision: Option<String>, build| Stamp::new(revision, build, Some("50920"), locale.clone());
    assert!(of(revision.clone(), Some(7)) == of(None, None));
    assert!(Stamp::new(revision.clone(), Some(7), None, locale.clone()) != Stamp::new(revision, Some(8), None, locale));
}

#[test]
fn a_release_has_a_copy_of_its_own_beside_the_games() {
    let dir = Path::new("data");
    assert!(file(dir, "82102", Some("50920")).unwrap().ends_with("trainers/82102-50920.json"));
    assert_ne!(file(dir, "82102", Some("ab")), file(dir, "82102", None));
}

#[test]
fn a_stamp_stored_before_locales_reads_as_english() {
    let mut stored = translated(Value::Null);
    stored.as_object_mut().unwrap().remove("i18n");
    stored["stamp"].as_object_mut().unwrap().remove("locale");
    let (_, stamp) = stored_copy(&stored);
    assert_eq!(stamp.locale, "en-US");
}
