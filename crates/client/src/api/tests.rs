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
        FontFace::decl(&cfg),
        Game::decl(&cfg),
        EngineTab::decl(&cfg),
        Conflict::decl(&cfg),
        Sheet::decl(&cfg),
        Section::decl(&cfg),
        Line::decl(&cfg),
        CheatRow::decl(&cfg),
        Control::decl(&cfg),
        Collection::decl(&cfg),
        RunState::decl(&cfg),
        Command::decl(&cfg),
        map::MapStatus::decl(&cfg),
        map::MapScene::decl(&cfg),
        map::MapSet::decl(&cfg),
        map::MapCategory::decl(&cfg),
        map::MapGroup::decl(&cfg),
        map::MapPin::decl(&cfg),
        map::MapLabel::decl(&cfg),
        map::MapRegion::decl(&cfg),
        map::MapIcon::decl(&cfg),
        map::MapPlayer::decl(&cfg),
        map::MapAction::decl(&cfg),
        map::MapTeleport::decl(&cfg),
        map::MapCard::decl(&cfg),
        map::MapList::decl(&cfg),
        map::MapViewName::decl(&cfg),
        map::MapPick::decl(&cfg),
        map::MapBuiltin::decl(&cfg),
        map::MapLook::decl(&cfg),
        map::MapCommand::decl(&cfg),
    ];
    let mut out = format!(
        "// Generated from crates/client/src/api by its tests; `IMPULSE_BLESS=1 cargo test -p client api` rewrites it.\n\nexport const VERSION = {VERSION};\n"
    );
    let mut limits = serde_json::json!({
        "page": map::PAGE_BYTES, "scene": map::SCENE_BYTES, "tile": map::TILE_BYTES, "card": map::CARD_BYTES,
        "reads": map::PER_DEVICE, "bulk": map::BULK_PER_DEVICE,
    });
    // The full workspace enables serde_json's preserve_order, client alone does not.
    limits.sort_all_objects();
    out += &format!("\nexport const MAP_LIMITS = {limits} as const;\n");
    for decl in decls {
        out += "\nexport ";
        for line in decl.lines() {
            out += line.trim_end();
            out.push('\n');
        }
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
    assert_eq!(hello, serde_json::json!({ "type": "hello", "version": VERSION }));
    let watch: Command = serde_json::from_str(r#"{"type":"watch_map","game":0}"#).unwrap();
    assert_eq!(watch, Command::WatchMap { game: Some(0) });
    let pick: Command =
        serde_json::from_str(r#"{"type":"map","scene":2,"command":{"type":"view","view":{"kind":"saved","id":"a1"}}}"#).unwrap();
    let view = map::MapPick::Saved { id: "a1".into() };
    assert_eq!(pick, Command::Map { scene: 2, command: map::MapCommand::View { view } });
    let status = map::MapStatus::Ready { base: 1, scene: 2, progress: 3, found: "AQ==".into(), notes: 4, files: 5 };
    assert_eq!(
        serde_json::to_value(View::MapState { game: 0, map: status }).unwrap(),
        serde_json::json!({
            "type":"map_state", "game":0,
            "map":{"status":"ready", "base":1, "scene":2, "progress":3, "found":"AQ==", "notes":4, "files":5}
        })
    );
    assert!(serde_json::from_str::<Command>(r#"{"type":"prepare_clip","scene":2,"clip":null}"#).is_err());
    let font = FontFace { id: 3, family: "Exo 2".into(), weight: "700".into(), italic: false };
    let theme = serde_json::to_value(View::Theme { vars: vec![("--unit".into(), "4px".into())], fonts: vec![font] }).unwrap();
    assert_eq!(
        theme,
        serde_json::json!({
            "type": "theme", "vars": [["--unit", "4px"]],
            "fonts": [{ "id": 3, "family": "Exo 2", "weight": "700", "italic": false }]
        })
    );
    let locale =
        serde_json::to_value(View::Locale { tag: "zh-CN".into(), layers: vec!["panel-brand = X\n".into()], script: PanelScript::CjkSc })
            .unwrap();
    assert_eq!(locale, serde_json::json!({ "type": "locale", "tag": "zh-CN", "layers": ["panel-brand = X\n"], "script": "cjk_sc" }));
    assert_eq!(serde_json::to_value(PanelScript::CjkTc).unwrap(), serde_json::json!("cjk_tc"));
    assert_eq!(serde_json::to_value(PanelScript::Ja).unwrap(), serde_json::json!("ja"));
    assert_eq!(serde_json::to_value(PanelScript::Default).unwrap(), serde_json::json!("default"));
    let note = serde_json::to_value(View::Note { text: "no".into() }).unwrap();
    assert_eq!(note, serde_json::json!({ "type": "note", "text": "no" }));
    let none = serde_json::to_value(View::Trainer { sheet: 2, game: None, profile: None, trainer: Sheet::None }).unwrap();
    assert_eq!(none, serde_json::json!({ "type": "trainer", "sheet": 2, "game": null, "profile": null, "trainer": { "state": "none" } }));
    let boss = Collection { id: 7, name: "Boss".into(), icon: "skull".into(), color: 4, mods: vec![(1, Some(2.5)), (3, None)] };
    let collections = serde_json::to_value(View::Collections { sheet: 2, profile: Some(0), collections: vec![boss] }).unwrap();
    assert_eq!(
        collections,
        serde_json::json!({
            "type": "collections", "sheet": 2, "profile": 0,
            "collections": [{ "id": 7, "name": "Boss", "icon": "skull", "color": 4, "mods": [[1, 2.5], [3, null]] }]
        })
    );
    let off: Command = serde_json::from_str(r#"{ "type": "activate", "sheet": 2, "collection": 7, "on": false }"#).unwrap();
    assert_eq!(off, Command::Activate { sheet: 2, collection: 7, on: false });
    let set: Command = serde_json::from_str(r#"{ "type": "set", "sheet": 2, "cheat": 5, "value": 1.5 }"#).unwrap();
    assert_eq!(set, Command::Set { sheet: 2, cheat: 5, value: 1.5 });
    assert!(serde_json::from_str::<Command>(r#"{ "type": "format_disk" }"#).is_err());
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

fn maps(chosen: u32) -> View {
    View::Maps { game: Some(0), maps: vec!["Bay".into(), "Cave".into()], chosen }
}

fn ready(scene: u32, progress: u32) -> map::MapStatus {
    map::MapStatus::Ready { base: 1, scene, progress, found: String::new(), notes: 0, files: 0 }
}

fn player(scene: u32, route: u32) -> map::MapPlayer {
    map::MapPlayer { scene, route, ..Default::default() }
}

fn list(views: &Views, scene: u32, progress: u32) {
    for watch in views.map_watches() {
        views.map_list(watch, map::MapList { scene, progress, ..Default::default() });
    }
}

/// A socket of `device` with scene 2 on screen and nothing left to read.
fn watching(server: &ServerSide, views: &Views, device: u32) -> Seen {
    let (_, mut socket) = server.feed().watch(device);
    socket.watch_map(Some(0));
    views.map_state(views.map_demand().unwrap(), ready(2, 1));
    socket.map_active(2, true);
    received(&mut socket);
    socket
}

/// One publication in the app's order: the map's views, then the trainer and what names its sheet.
fn publish_all(views: &Views, chosen: u32, sheet: u32) {
    views.publish(&maps(chosen));
    views.map_state(views.map_demand().unwrap(), ready(2, sheet));
    list(views, 2, sheet);
    views.map_player(player(2, sheet));
    views.publish(&View::Trainer { sheet, game: Some(0), profile: None, trainer: Sheet::None });
    views.publish(&View::Collections { sheet, profile: None, collections: Vec::new() });
    views.publish(&View::Values {
        sheet,
        values: Vec::new(),
        reported: Vec::new(),
        can_reset: false,
        collection: None,
        waits: Vec::new(),
        sent: Vec::new(),
        refused: Vec::new(),
    });
    views.publish(&View::Run { state: RunState::Live, game: Some(0), sheet, run: Some(sheet), since: None, why: None, conflict: None });
    views.publish(&View::Engines { game: Some(0), sheet, tabs: Vec::new(), chosen: 0 });
}

fn received(socket: &mut Seen) -> Vec<serde_json::Value> {
    socket.pending().unwrap().iter().map(|json| serde_json::from_str(json).unwrap()).collect()
}

fn kinds(sent: &[serde_json::Value]) -> Vec<&str> {
    sent.iter().map(|view| view["type"].as_str().unwrap()).collect()
}

#[test]
fn a_burst_of_map_sheet_and_run_arrives_in_order_and_a_slow_phone_gets_only_the_newest() {
    let (server, views, _asks) = link();
    views.publish(&maps(0));
    let [mut quick, mut slow] = [1, 2].map(|device| watching(&server, &views, device));
    let order = ["trainer", "collections", "values", "run", "maps", "engines", "map_state", "map_list", "map_player"];
    for (chosen, sheet) in [(1, 2), (0, 3)] {
        publish_all(&views, chosen, sheet);
        assert_eq!(kinds(&received(&mut quick)), order);
    }
    let sent = received(&mut slow);
    assert_eq!(kinds(&sent), order);
    for at in [0, 1, 2, 3, 5] {
        assert_eq!(sent[at]["sheet"], 3, "{}", sent[at]);
    }
    assert_eq!(sent[3]["run"], 3);
    assert_eq!(sent[4]["chosen"], 0);
    assert_eq!(sent[6]["map"]["progress"], 3);
    assert_eq!(sent[7]["list"]["progress"], 3);
    assert_eq!(sent[8]["player"]["route"], 3);
}

#[test]
fn a_scene_replaced_in_a_burst_takes_its_player_along_but_not_the_sheet_and_run() {
    let (server, views, _asks) = link();
    views.publish(&maps(0));
    let mut socket = watching(&server, &views, 1);
    publish_all(&views, 1, 2);
    views.map_state(views.map_demand().unwrap(), ready(3, 3));
    views.map_player(player(2, 9));
    list(&views, 3, 3);
    let sent = received(&mut socket);
    assert_eq!(kinds(&sent), ["trainer", "collections", "values", "run", "maps", "engines", "map_state", "map_list"]);
    assert_eq!(sent[6]["map"]["scene"], 3);
    assert_eq!(sent[7]["list"]["scene"], 3);
    assert!(!views.permits(1, 2) && views.permits(1, 3));
}

#[test]
fn a_stale_sheets_slider_never_swallows_the_current_ones() {
    let set = |sheet, value| Ask::Command { device: 1, command: Command::Set { sheet, cheat: 0, value } };
    let kept = coalesce(vec![set(2, 1.), set(2, 5.), set(1, 9.)], |sheet, _| sheet == 2);
    let kept: Vec<_> = kept
        .iter()
        .map(|ask| match ask {
            Ask::Command { command: Command::Set { sheet, value, .. }, .. } => (*sheet, *value),
            _ => panic!("only sets were asked"),
        })
        .collect();
    assert_eq!(kept, [(2, 5.), (1, 9.)]);
}
