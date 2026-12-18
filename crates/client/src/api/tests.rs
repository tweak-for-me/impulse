use std::{env, fs, path::Path};

use model::{Args, Kind};
use ts_rs::{Config, TS};

use super::*;
use crate::trainer::tests::cheat;

fn typescript() -> String {
    let cfg = Config::new().with_large_int("number");
    let decls = [
        View::decl(&cfg),
        PanelScript::decl(&cfg),
        Game::decl(&cfg),
        Sheet::decl(&cfg),
        Section::decl(&cfg),
        Line::decl(&cfg),
        CheatRow::decl(&cfg),
        Control::decl(&cfg),
        Collection::decl(&cfg),
        RunState::decl(&cfg),
        MapAction::decl(&cfg),
        MapScene::decl(&cfg),
        MapSet::decl(&cfg),
        MapGroup::decl(&cfg),
        MapPin::decl(&cfg),
        MapLabel::decl(&cfg),
        MapRegion::decl(&cfg),
        MapProgress::decl(&cfg),
        MapCard::decl(&cfg),
        Command::decl(&cfg),
    ];
    let mut out = format!(
        "// Generated from crates/client/src/api.rs by its tests; `IMPULSE_BLESS=1 cargo test -p client api` rewrites it.\n\nexport const VERSION = {VERSION};\n"
    );
    for decl in decls {
        out += &format!("\nexport {decl}\n");
    }
    out
}

#[test]
fn the_panel_types_are_generated_from_these() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/panel/src/api.ts");
    let made = typescript();
    if env::var("IMPULSE_BLESS").is_ok_and(|bless| bless == "1") {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, &made).unwrap();
    }
    let kept = fs::read_to_string(&file).unwrap_or_default().replace("\r\n", "\n");
    assert!(kept == made, "{} is stale: IMPULSE_BLESS=1 cargo test -p client api", file.display());
}

#[test]
fn views_and_commands_are_tagged_by_type() {
    let hello = serde_json::to_value(View::Hello { version: VERSION }).unwrap();
    assert_eq!(hello, serde_json::json!({ "type": "hello", "version": 7 }));
    let theme = serde_json::to_value(View::Theme { vars: vec![("--unit".into(), "4px".into())] }).unwrap();
    assert_eq!(theme, serde_json::json!({ "type": "theme", "vars": [["--unit", "4px"]] }));
    let locale =
        serde_json::to_value(View::Locale { tag: "zh-CN".into(), layers: vec!["panel-brand = X\n".into()], script: PanelScript::CjkSc })
            .unwrap();
    assert_eq!(locale, serde_json::json!({ "type": "locale", "tag": "zh-CN", "layers": ["panel-brand = X\n"], "script": "cjk_sc" }));
    assert_eq!(serde_json::to_value(PanelScript::CjkTc).unwrap(), serde_json::json!("cjk_tc"));
    assert_eq!(serde_json::to_value(PanelScript::Ja).unwrap(), serde_json::json!("ja"));
    assert_eq!(serde_json::to_value(PanelScript::Default).unwrap(), serde_json::json!("default"));
    let note = serde_json::to_value(View::Note { text: "no".into() }).unwrap();
    assert_eq!(note, serde_json::json!({ "type": "note", "text": "no" }));
    let none = serde_json::to_value(View::Trainer { sheet: 2, game: None, trainer: Sheet::None }).unwrap();
    assert_eq!(none, serde_json::json!({ "type": "trainer", "sheet": 2, "game": null, "trainer": { "state": "none" } }));
    let set: Command = serde_json::from_str(r#"{ "type": "set", "sheet": 2, "cheat": 5, "value": 1.5 }"#).unwrap();
    assert_eq!(set, Command::Set { sheet: 2, cheat: 5, value: 1.5 });
    assert!(serde_json::from_str::<Command>(r#"{ "type": "format_disk" }"#).is_err());
}

#[test]
fn map_commands_name_handles_not_files_or_destinations() {
    for shot in [false, true] {
        let command = serde_json::json!({"type":"map","scene":3,"action":{"type":"pin_here","shot":shot,"run":4}});
        assert_eq!(
            serde_json::from_value::<Command>(command).unwrap(),
            Command::Map { scene: 3, action: MapAction::PinHere { run: 4, shot } }
        );
    }
    for action in [
        serde_json::json!({"type":"pin_here","shot":true,"run":4,"file":"image"}),
        serde_json::json!({"type":"teleport","run":4,"pin":1,"at":[1,2,3]}),
        serde_json::json!({"type":"track","pin":1}),
        serde_json::json!({"type":"found","pin":-1,"on":true}),
    ] {
        assert!(serde_json::from_value::<MapAction>(action).is_err());
    }
}

#[test]
fn a_device_gets_the_window_s_controls_and_bounds() {
    let slider = Control::of(&cheat("a", Kind::Slider, Args { min: Some(5.), max: Some(1.), ..Args::default() }));
    assert_eq!(slider, Control::Slider { min: 5., max: 105., step: 1. });
    let number = Control::of(&cheat("b", Kind::Number, Args { button: Some(model::Apply::Set), ..Args::default() }));
    assert_eq!(number, Control::Number { min: None, max: None, step: 1., apply: true, add: false, once: false });
    let options = vec!["1x".to_string(), "0.1x".to_string()];
    let args = Args { options: options.clone(), presets: vec![1., 0.1], ..Default::default() };
    assert_eq!(
        Control::of(&cheat("speed", Kind::Selection, args)),
        Control::Selection { options: options.clone(), presets: vec![1., 0.1], apply: false, add: false }
    );
    let args = Args { options: options.clone(), ..Default::default() };
    assert_eq!(Control::of(&cheat("info", Kind::Readout, args)), Control::Readout { options });
    let line =
        serde_json::to_value(Line::Unsupported { key: "s/unsupported".into(), level: 1, kinds: "Lua".into(), cheats: vec![3] }).unwrap();
    assert_eq!(line, serde_json::json!({ "line": "unsupported", "key": "s/unsupported", "level": 1, "kinds": "Lua", "cheats": [3] }));
}
