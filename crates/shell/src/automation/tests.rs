use client::library::{Game, GameId, Support};
use model::{Args, Cheat, Kind, Shown, automation::Switch};
use serde_json::from_value;

use super::{
    read::{cheat_row, game_row},
    *,
};

#[test]
fn a_topic_is_read_by_a_permission_that_exists_and_an_unknown_grant_gives_nothing() {
    for topic in Topic::ALL {
        assert!(PERMISSIONS.contains(&topic.permission()), "{topic:?}");
    }
    let asked = ["read.run", "read.everything", "run", "", "write.value"].map(str::to_owned);
    assert_eq!(known(&asked), ["read.run", "write.value"]);
}

#[test]
fn an_operation_is_read_whole_or_refused() {
    let read = |value: Value| from_value::<Operation>(value).ok();
    let handle = 1_800_000_000_000_000_u64;
    assert_eq!(
        read(json!({ "kind": "set-collection", "run": handle, "collection": 2, "on": true })),
        Some(Operation::SetCollection { run: handle, collection: 2, on: true })
    );
    assert_eq!(
        read(json!({ "kind": "set-value", "run": 1, "cheat": 0, "value": 3 })),
        Some(Operation::SetValue { run: 1, cheat: 0, value: 3. })
    );
    assert_eq!(
        read(json!({ "kind": "set-setting", "setting": "with-trainer-only", "on": false })),
        Some(Operation::SetSetting { setting: Switch::WithTrainerOnly, on: false })
    );
    for bad in [
        json!({ "kind": "set-collection", "run": 1, "collection": 2 }),
        json!({ "kind": "set-collection", "run": 1, "collection": 2, "on": true, "game": 3 }),
        json!({ "kind": "set-value", "run": -1, "cheat": 0, "value": 1 }),
        json!({ "kind": "set-value", "run": 1, "cheat": 0, "value": null }),
        json!({ "kind": "set-setting", "setting": "remote", "on": true }),
        json!({ "kind": "start", "game": 1 }),
    ] {
        assert_eq!(read(bad.clone()), None, "{bad}");
    }
}

#[test]
fn a_game_goes_out_by_handle_and_name_never_by_its_folder() {
    let mut handles = Handles::default();
    let id = GameId::parse(r"store:steam:1@c:\users\someone\games").unwrap();
    let game = Game {
        id: id.clone(),
        name: "Bay".into(),
        search: "bay".into(),
        store: None,
        support: Support::Ready,
        mods: 3,
        stamp: Default::default(),
        cover: Some(model::Image::Url(r"https://cdn.test/someone/1.jpg".into())),
        hero: None,
        spare: None,
        thumbnail: None,
        record: None,
        engine: None,
        tabs: Vec::new(),
        releases: Vec::new(),
        parts: Vec::new(),
        picked: None,
        process: None,
        install: None,
        other: None,
        page: None,
        stores: Vec::new(),
    };
    let handle = handles.of(Target::Game(id.clone()));
    let row = game_row(handle, &game, true);
    let shown = json!({
        "game": handle, "name": "Bay", "favorite": true, "mods": 3, "state": "ready", "store": null,
        "cover": format!("art:{handle}:cover"), "hero": null, "icon": null, "played": null,
    });
    assert_eq!(row, shown);
    assert_eq!(handles.get(handle), Some(&Target::Game(id)));
}

#[test]
fn a_mod_goes_out_with_the_values_it_takes_and_no_id_or_key() {
    let cheat = Cheat {
        id: "secret-id".into(),
        key: Some("secret-key".into()),
        name: "Weather".into(),
        category: String::new(),
        category_name: None,
        kind: Kind::Selection,
        args: Args { options: vec!["Sun".into(), "Rain".into()], presets: vec![10., 20.], ..Args::default() },
        hotkeys: Vec::new(),
        instructions: None,
        description: None,
        parent: None,
        shown: Shown::default(),
    };
    let row = cheat_row(4, &cheat, Some(1), true);
    assert_eq!(row["options"], json!([{ "value": 10., "label": "Sun" }, { "value": 20., "label": "Rain" }]));
    assert_eq!((&row["cheat"], &row["kind"], &row["parent"]), (&json!(4), &json!("selection"), &json!(1)));
    assert!(!row.to_string().contains("secret"));
}
