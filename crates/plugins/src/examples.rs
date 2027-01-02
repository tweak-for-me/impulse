use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use futures::{executor::block_on, future::join_all};
use model::{
    Failure, Locale, PluginHost,
    automation::Operation,
    extensions::{Guest, Message, Outcome, Reply, Slot, Update, Work},
    looks::{BodyCode, Code, Shaders},
    visits::{Observation, Rule, Verdict},
};
use serde_json::{Value, json};

use crate::{Bundle, Plugin, assets::Assets, runtime::Net};

fn example(name: &str, root: &Path) -> Plugin {
    open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(name), root)
}

fn open(path: &Path, root: &Path) -> Plugin {
    let bundle = Bundle::read(path).unwrap();
    let data = root.join("data").join(&bundle.manifest.id);
    let net: Net = Arc::new(|_, _, _| panic!("unexpected request"));
    let approved = bundle.hashes().clone();
    let assets = Assets::new(&bundle.scope.source, &bundle.digest(), path.to_owned(), &approved);
    Plugin::open(&bundle, root, data, &Default::default(), net, assets, Arc::default()).unwrap()
}

fn update(item: &str, message: Message) -> Update {
    Update {
        item: item.into(),
        locale: Locale::new("en"),
        message,
        topics: Arc::new(
            [
                ("run", json!({"active":true})),
                ("game", json!({"game":17,"name":"Alpha"})),
                ("settings", json!({"banner":true})),
                ("games", json!([{"game":17,"name":"Alpha"}])),
                ("sheet", json!({"run":2,"collections":[{"collection":3,"name":"Session"}]})),
            ]
            .into_iter()
            .collect(),
        ),
        state: Arc::new(Value::Null),
        deadline: Instant::now() + Duration::from_secs(30),
    }
}

fn action(plugin: &Plugin, item: &str, id: &str) -> Result<Reply, Failure> {
    block_on(plugin.update(update(item, Message::Action { id: id.into(), value: 17.into(), row: None, input: Arc::default() })))
}

#[test]
fn simultaneous_panels_are_queued_and_indexing_uses_only_its_own_storage() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = example("library-tools", dir.path());
    let mount = |id| plugin.update(update(id, Message::Mount));
    let calls = ["options", "current", "caption", "details", "index", "favorites"].map(mount);
    let replies = block_on(join_all(calls)).into_iter().collect::<Result<Vec<_>, _>>().unwrap();
    assert!(replies[..4].iter().all(|r| r.view.is_some()));
    assert_eq!(replies[4].again_seconds, Some(3600));
    assert_eq!(replies[5].results.as_ref().unwrap()[0].id, "17");
    assert!(block_on(mount("neighbors")).unwrap().view.is_some());
    let mut state = replies[5].state.clone();
    for _ in 0..2 {
        let mut request = update("favorites", Message::Press { id: Some("17".into()) });
        request.state = Arc::new(state);
        let reply = block_on(plugin.update(request)).unwrap();
        assert_eq!(reply.operations, [Operation::SetFavorite { game: 17, on: true }]);
        state = reply.state;
    }
}

#[test]
fn a_bad_reply_rolls_back_storage_and_only_five_consecutive_guest_faults_stop_a_generation() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = example("probe", dir.path());
    assert_eq!(action(&plugin, "probe", "topics").unwrap().state, json!([]));
    assert!(block_on(plugin.update(update("worker", Message::Mount))).is_err());
    assert_eq!(block_on(plugin.update(update("worker", Message::Tick))).unwrap().state, "null");
    for id in ["exception", "authority", "tree", "memory"] {
        assert!(action(&plugin, "probe", id).is_err(), "{id}");
    }
    assert_eq!(action(&plugin, "probe", "healthy").unwrap().state, "healthy");
    for _ in 0..5 {
        assert!(plugin.0.life.live());
        assert!(action(&plugin, "probe", "exception").is_err());
    }
    assert!(!plugin.0.life.live() && plugin.0.life.current());
    assert!(action(&plugin, "probe", "healthy").is_err());
}

#[test]
fn a_press_has_the_plugins_files_and_storage_and_leaves_the_network_to_the_work_it_asks_for() {
    let dir = tempfile::tempdir().unwrap();
    let mut plugin = example("probe", dir.path());
    Arc::get_mut(&mut plugin.0).unwrap().net = Arc::new(|_, _, _| Ok(b"page".to_vec()));
    assert_eq!(action(&plugin, "probe", "save").unwrap().state, json!(["one", "two"]));
    let press = Message::Press { id: Some("read".into()) };
    assert_eq!(block_on(plugin.update(update("results", press))).unwrap().state, "17");
    let refused = action(&plugin, "probe", "network").err().unwrap();
    assert!(refused.detail.contains("ask for work"), "{}", refused.detail);
    let work = action(&plugin, "probe", "later").unwrap().work.unwrap();
    assert_eq!(work, Work { id: "fetch".into(), input: 17.into() });
    let done = block_on(plugin.update(update("probe", Message::Work(work)))).unwrap();
    assert_eq!(done.state, json!([17, "page"]));
    for (result, seen) in [(Outcome::Data(done.state.clone()), done.state), (Outcome::Error("offline"), json!("offline"))] {
        assert_eq!(block_on(plugin.update(update("probe", Message::Done { id: "fetch".into(), result }))).unwrap().state, seen);
    }
}

#[test]
fn cancelling_an_index_during_a_request_discards_its_staged_write() {
    let dir = tempfile::tempdir().unwrap();
    let mut plugin = example("probe", dir.path());
    let (started, request) = std::sync::mpsc::channel();
    let (finish, wait) = std::sync::mpsc::channel();
    let wait = parking_lot::Mutex::new(wait);
    Arc::get_mut(&mut plugin.0).unwrap().net = Arc::new(move |_, _, left| {
        started.send(()).unwrap();
        wait.lock().recv_timeout(left).unwrap();
        Ok(Vec::new())
    });
    let mut index = plugin.update(update("results", Message::Mount));
    block_on(async { assert!(futures::poll!(&mut index).is_pending()) });
    request.recv_timeout(Duration::from_secs(10)).unwrap();
    drop(index);
    finish.send(()).unwrap();
    let next = block_on(plugin.update(update("worker", Message::Tick))).unwrap();
    assert_eq!(next.state, "null");
    assert!(plugin.0.life.live());
}

#[test]
fn an_endless_script_is_cut_off_and_the_next_call_gets_a_fresh_instance() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = example("probe", dir.path());
    let mut request = update("probe", Message::Action { id: "loop".into(), value: Value::Null, row: None, input: Arc::default() });
    request.deadline = Instant::now() + Duration::from_millis(250);
    assert!(block_on(plugin.update(request)).is_err());
    assert_eq!(action(&plugin, "probe", "healthy").unwrap().state, "healthy");
}

#[test]
fn the_examples_of_the_author_guide_install_and_answer() {
    let guide = include_str!("../../../plugins/README.md");
    let root = tempfile::tempdir().unwrap();
    let store = crate::Store::new(root.path().join("plugins"), root.path().join("plugins.lock"), root.path().join("cache"));
    let (mut packs, mut seen) = (0, vec![]);
    for (at, block) in guide.split("```json\n").skip(1).enumerate() {
        let (manifest, rest) = block.split_once("```").unwrap();
        if !manifest.contains(r#""api": 2"#) {
            continue;
        }
        let dir = root.path().join(at.to_string());
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("manifest.json"), manifest).unwrap();
        let script = manifest.contains("main.js").then(|| rest.split_once("```js\n").unwrap().1.split_once("```").unwrap().0);
        script.iter().for_each(|script| std::fs::write(dir.join("main.js"), script).unwrap());
        assert_eq!(store.inspect(&dir).unwrap().notes, []);
        if script.is_none() {
            packs += 1;
            continue;
        }
        let plugin = open(&dir, root.path());
        for item in plugin.0.items.iter().filter(|item| item.slot.visual()) {
            let mount = block_on(plugin.update(update(&item.id, Message::Mount))).unwrap();
            assert!(mount.view.is_some(), "{}", item.id);
        }
        seen.push(plugin);
    }
    assert_eq!((seen.len(), packs), (3, 2));
    assert_eq!(action(&seen[0], "favorite", "star").unwrap().operations, [Operation::SetFavorite { game: 17, on: true }]);
    let live = Message::Event { name: "run.live", data: json!({"run":2}) };
    let on = block_on(seen[2].update(update("live", live))).unwrap().operations;
    assert_eq!(on, [Operation::SetCollection { run: 2, collection: 3, on: true }]);
}

#[test]
fn the_body_guide_declares_its_files_and_has_a_drawable_mark() {
    let guide = include_str!("../../../plugins/SHADERS.md").split_once("## Bodies and marks").unwrap().1;
    let block = |kind: &str| guide.split_once(kind).unwrap().1.split_once("```").unwrap().0;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    std::fs::create_dir(dir.join("assets")).unwrap();
    for (file, kind) in [("manifest.json", "```json\n"), ("assets/stone.wgsl", "```wgsl\n"), ("assets/stone.svg", "```svg\n")] {
        std::fs::write(dir.join(file), block(kind)).unwrap();
    }
    let bundle = Bundle::read(dir).unwrap();
    let style = &bundle.contributions.styles[0];
    assert_eq!(bundle.asset(&style.body.as_ref().unwrap().shader).unwrap(), block("```wgsl\n").as_bytes());
    let svg = bundle.asset(style.marks.normal.as_ref().unwrap()).unwrap();
    crate::marks::read(std::str::from_utf8(svg).unwrap()).unwrap();
}

/// What an author's editor completes from, by the lists the parser goes by.
#[test]
fn the_contract_for_authors_names_all_there_is() {
    let contract = include_str!("../../../plugins/plugin.d.ts");
    let guide = include_str!("../../../plugins/README.md");
    for glyph in model::panels::GLYPHS {
        assert!(contract.contains(&format!("'{glyph}'")), "{glyph}");
    }
    for grant in model::automation::PERMISSIONS {
        assert!(guide.contains(&format!("`{grant}`")), "{grant}");
    }
}

/// The layers themselves are compiled by a test of `shaders`.
struct Uncompiled;

impl Shaders for Uncompiled {
    fn compile(&self, _: &str, _: bool) -> Result<Code, String> {
        Ok(Code { vertex: Arc::default(), pixel: Arc::default() })
    }

    fn body(&self, _: &str) -> Result<BodyCode, String> {
        Ok(BodyCode { key: [0; 32], bytes: Arc::default() })
    }
}

/// Every plugin of the folder in `IMPULSE_PLUGINS` opens and shows each of its screens over a library, a game and a run.
#[test]
#[ignore]
fn the_plugins_of_a_folder_show_their_screens() {
    let dir = tempfile::tempdir().unwrap();
    let store = crate::Store::new(dir.path().join("plugins"), dir.path().join("plugins.lock"), dir.path().join("cache"))
        .with_shaders(Arc::new(Uncompiled));
    let folder = std::env::var("IMPULSE_PLUGINS").expect("IMPULSE_PLUGINS names the folder");
    let mut failed = vec![];
    for path in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.join("manifest.json").exists()) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let bundle = Bundle::read(&path).unwrap_or_else(|e| panic!("{name}: {:?}", e.mistakes));
        failed.extend(store.inspect(&path).unwrap().notes.iter().map(|note| format!("{name}: {note:?}")));
        if !bundle.manifest.module.as_ref().is_some_and(|module| path.join(module).exists()) {
            continue;
        }
        let plugin = open(&path, dir.path());
        let mut state = Value::Null;
        for row in plugin.0.items.iter().filter(|row| row.slot.visual()) {
            let show = |message, state: &Value| {
                let (mut update, sample) = (update(&row.id, message), Arc::new(sample()));
                (update.topics, update.state) = (sample, Arc::new(state.clone()));
                block_on(plugin.update(update))
            };
            match show(Message::Mount, &state) {
                Ok(reply) if reply.view.is_none() => failed.push(format!("{name}, {}: no view", row.id)),
                Ok(reply) => state = reply.state,
                Err(e) => failed.push(format!("{name}, {}: {}", row.id, e.detail)),
            }
            // A home has more than one screen: the one of a game too.
            if row.slot == Slot::Home {
                let open = Message::Action { id: "open".into(), value: Value::Null, row: Some(17.into()), input: Arc::default() };
                failed.extend(show(open, &state).err().map(|e| format!("{name}, {}: {}", row.id, e.detail)));
            }
            eprintln!("{name}, {}", row.id);
            state = Value::Null;
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

fn sample() -> model::panels::Snapshot {
    let game = json!({"game":17, "name":"Alpha", "favorite":true, "mods":3, "state":"ready", "store":"Steam", "cover":"art:17:cover", "hero":null,
        "icon":null, "played":{"at":1_700_000_000, "when":"Yesterday", "seconds":7800, "spent":"2 h 10 min"}});
    let cheat = |at: u32, kind: &str| {
        json!({"cheat":at, "name":kind, "kind":kind, "note":null, "category":"Player", "parent":null, "settable":true,
        "min":0, "max":10, "step":1, "options":[{"value":0, "label":"Easy"}, {"value":1, "label":"Hard"}], "in":[3]})
    };
    let cheats = json!([cheat(0, "toggle"), cheat(1, "number"), cheat(2, "selection")]);
    [
        ("run", json!({"active":true, "state":"live", "game":17, "name":"Alpha", "since":1_700_000_000, "live":[2]})),
        ("game", game.clone()),
        ("games", json!([game])),
        ("sheet", json!({"run":2, "game":17, "cheats":cheats, "collections":[{"collection":3, "name":"Session", "mods":3}]})),
        ("values", json!({"run":2, "values":[1, 5, 0], "on":[0], "collection":3})),
        ("map", json!({"map":5, "name":"Overworld", "found":12, "total":80})),
        ("player", json!({"x":1.5, "y":2.5, "z":null})),
        ("settings", json!({"with-trainer-only":false, "banner":true})),
    ]
    .into_iter()
    .collect()
}

/// Run alone with --release --ignored --nocapture for a cold engine and an uncontended rule worker.
#[test]
#[ignore]
fn measure_script_decisions() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = example("autofind-lab", dir.path());
    let observation = Observation { category: None, group: None, metres: 2., exact: true, within: 10, elapsed_ms: 0 };
    for n in [1, 1, 128] {
        let now = Instant::now();
        let result = block_on(plugin.decide(Locale::new("en"), vec![observation.clone(); n]));
        eprintln!("observations={n} elapsed={:?} answered={}", now.elapsed(), result.is_some());
        if let Some(result) = result {
            assert_eq!(result, vec![Verdict::When { within: 5., dwell_ms: 500 }; n]);
        }
    }
}

#[test]
fn the_rule_guest_reads_only_the_observations_and_returns_one_decision_per_visit() {
    let dir = tempfile::tempdir().unwrap();
    let plugin = example("autofind-lab", dir.path());
    let observation = Observation { category: None, group: None, metres: 2., exact: true, within: 10, elapsed_ms: 0 };
    let answer = plugin
        .0
        .runtime
        .invoke::<Vec<Verdict>>(
            &sdk::wire::Request {
                call: sdk::wire::Call::Extension { input: json!({"kind":"autofind","observations":[observation]}) },
                locale: "en".into(),
                settings: Default::default(),
            },
            crate::runtime::Budget::Rule,
            Instant::now() + Duration::from_secs(30),
            Arc::new(|_, _| panic!()),
        )
        .unwrap();
    assert_eq!(answer, [Verdict::When { within: 5., dwell_ms: 500 }]);
    assert!(block_on(plugin.decide(Locale::new("en"), vec![observation])).is_none_or(|decisions| decisions == answer));
}
