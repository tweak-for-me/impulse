use serde_json::{Value, json};

use super::{expr::MAX_SAFE_INTEGER, *};

fn read(path: &str) -> Expr {
    let (row, path) = path.strip_prefix("row.").map_or((false, path), |path| (true, path));
    Expr::Read(Path { row, parts: path.split('.').map(|name| Part::Name(name.into())).collect() })
}

fn path(of: &str) -> Path {
    let Expr::Read(path) = read(of) else { unreachable!() };
    path
}

fn node(key: &str, when: Option<Expr>, body: Body) -> Node {
    Node { key: key.into(), when, size: Sizing::default(), body }
}

fn text(key: &str, text: Expr) -> Node {
    node(key, None, Body::Text { text, role: Role::Body, tone: Tone::Normal, lines: 1, align: Align::Start })
}

fn list() -> List {
    List {
        items: path("games"),
        row_id: path("row.id"),
        action: None,
        keep: None,
        sort: None,
        limit: MAX_ROWS,
        lay: Lay::Rows { height: 40. },
        gap: 0.,
        framed: false,
        template: text("name", read("row.name")),
        lead: None,
        empty: None,
    }
}

fn games(count: usize) -> Value {
    (0..count).map(|id| json!({"id":id})).collect()
}

fn picked(list: &List, topics: &Snapshot) -> Option<Vec<RowId>> {
    Some(list.pick(Scope::new(topics))?.into_iter().map(|(id, _)| id).collect())
}

#[test]
fn a_bound_button_preserves_a_handle_as_an_integer() {
    let handle = Scalar::number(&json!(MAX_SAFE_INTEGER)).unwrap();
    assert_eq!(Value::from(&handle).as_u64(), Some(MAX_SAFE_INTEGER));
    assert_eq!(Value::from(&Scalar::Number(4.5)), json!(4.5));
}

#[test]
fn one_binding_reads_each_projection_and_only_its_own_row() {
    fn send_sync<T: Send + Sync + std::fmt::Debug>() {}
    send_sync::<View>();
    let visible = Expr::And(vec![read("row.enabled"), Expr::Not(Box::new(read("run.active")))]);
    let games = json!([{"id":1, "enabled":true},{"id":2, "enabled":false}]);
    let mut topics = Snapshot::from_iter([("games", games), ("run", json!({"active":false}))]);
    let rows = Rows::read(&Arc::new(list()), Scope::new(&topics), 1, None);
    assert!(visible.read(rows.scope(&topics, 0)).is_true());
    assert!(!visible.read(rows.scope(&topics, 1)).is_true());
    topics.set("run", json!({"active":true}));
    assert!(!visible.read(rows.scope(&topics, 0)).is_true());
}

#[test]
fn missing_values_never_compare_equal_or_expose_whole_objects() {
    let topics = Snapshot::from_iter([("run", json!({"active":true}))]);
    let scope = Scope::new(&topics);
    assert_eq!(read("run").read(scope), Scalar::Missing);
    assert!(!Expr::Compare(Comparison::Eq, Box::new([read("run"), read("run")])).read(scope).is_true());
    let condition = Some(Expr::And(vec![read("run"), Expr::Literal(Scalar::Bool(true))]));
    assert!(!scope.visible(&condition));
    assert!(scope.disabled(&condition));
}

#[test]
fn a_path_reaches_into_a_list_by_position() {
    let topics = Snapshot::from_iter([("values", json!({"values":[1, 2.5]}))]);
    let at = |at: &str| read(&format!("values.values.{at}")).read(Scope::new(&topics));
    assert_eq!([at("1"), at("2"), at("x")], [Scalar::Number(2.5), Scalar::Missing, Scalar::Missing]);
}

#[test]
fn a_row_finds_its_value_in_another_topic_and_its_group_in_a_list_of_them() {
    let mut topics = Snapshot::default();
    topics.set("values", json!({ "values": [false, 7] }));
    topics.set(INPUT, json!({ "tab": "12" }));
    let row = json!({ "cheat": 1, "in": [12, 15] });
    let scope = Scope::new(&topics).of(&row);
    let of = |at: &str| {
        let Path { mut parts, .. } = path("values.values");
        parts.push(Part::At(path(at)));
        Expr::Read(Path { row: false, parts })
    };
    assert_eq!(of("row.cheat").read(scope), Scalar::Number(7.));
    assert_eq!(of("row.gone").read(scope), Scalar::Missing);
    assert_eq!(of("row.cheat").read(Scope::new(&topics)), Scalar::Missing, "there is no row");
    let (old, mut new) = (topics.clone(), topics.clone());
    new.set(INPUT, json!({ "tab": "1" }));
    assert!(of("input.tab").changed(&old, &new), "what leads there has changed");
    let has = |list: &str, one: Expr| Expr::Compare(Comparison::Has, Box::new([read(list), one])).read(scope);
    assert_eq!(has("row.in", read("input.tab")), Scalar::Bool(true));
    assert_eq!(has("row.in", Expr::Literal(Scalar::Number(1.))), Scalar::Bool(false), "12 has a 1 in it, the list has not");
    assert_eq!(has("row.in", read("input.gone")), Scalar::Bool(true), "nothing is chosen yet");
}

#[test]
fn rows_are_counted_by_what_holds_for_them() {
    let mut topics = Snapshot::default();
    topics.set("games", json!([{ "ready": true }, { "ready": false }, {}, { "ready": true }]));
    let tally = |of: &str| Expr::Tally(path(of), Box::new(read("row.ready"))).read(Scope::new(&topics));
    assert_eq!((tally("games"), tally("gone")), (Scalar::Number(2.), Scalar::Missing));
}

#[test]
fn joined_words_leave_out_what_is_missing() {
    let topics = Snapshot::from_iter([("game", json!({"mods":12}))]);
    let words = Expr::Join(vec![read("game.mods"), Expr::Literal(Scalar::Text(" mods".into())), read("game.note")]);
    assert_eq!(&*words.read(Scope::new(&topics)).text(), "12 mods");
}

#[test]
fn oversize_projections_never_offer_a_partial_list() {
    let ids = |count| picked(&list(), &Snapshot::from_iter([("games", games(count))]));
    assert!(ids(MAX_ROWS + 1).is_none());
    assert_eq!(ids(MAX_ROWS).unwrap().len(), MAX_ROWS);
}

#[test]
fn list_rejects_missing_ambiguous_or_lossy_identities() {
    for rows in [json!([{}]), json!([{"id":""}]), json!([{"id":1},{"id":1}]), json!([{"id":9007199254740992u64}])] {
        assert!(picked(&list(), &Snapshot::from_iter([("games", rows)])).is_none());
    }
    let ids = picked(&list(), &Snapshot::from_iter([("games", json!([{"id":1},{"id":"1"}]))]));
    assert_eq!(ids.unwrap(), [RowId::Number(1), RowId::Text("1".into())]);
}

#[test]
fn a_list_keeps_what_was_typed_sorts_any_mix_and_cuts_after_both() {
    let has = Expr::Compare(Comparison::Has, Box::new([read("row.name"), read("input.find")]));
    let by = |by: &str, down| Some(Sort { by: path(&format!("row.{by}")), down });
    let mut list = List { keep: Some(has), sort: by("name", false), ..list() };
    let rows = json!([
        {"id":1, "name":"Warframe", "at":3}, {"id":2, "name":"elden ring", "at":"x"}, {"id":3, "name":"Elden Ring II"},
        {"id":4, "name":"Hades", "at":true}, {"id":5, "at":1}
    ]);
    let mut topics = Snapshot::from_iter([("games", rows)]);
    let mut ids = |list: &List, typed: Option<&str>| -> Vec<u64> {
        topics.set("input", typed.map_or(Value::Null, |typed| json!({"find":typed})));
        let number = |id| if let RowId::Number(id) = id { id } else { unreachable!() };
        picked(list, &topics).unwrap().into_iter().map(number).collect()
    };
    assert_eq!(ids(&list, None), [2, 3, 4, 1, 5], "nothing typed keeps all; a row without the value is last");
    assert_eq!(ids(&list, Some(" ELDEN")), [2, 3]);
    (list.sort, list.limit) = (by("at", true), 4);
    assert_eq!(ids(&list, None), [2, 1, 5, 4], "the last one is cut once sorted");
}

#[test]
fn a_replaced_topic_leaves_the_others_shared_and_the_older_snapshot_as_it_was() {
    let old = Snapshot::from_iter([("games", games(2)), ("player", json!({"x":1}))]);
    let mut new = old.clone();
    new.set("player", json!({"x":2}));
    assert!(new.shares(&old, "games") && new.shares(&old, "sheet"));
    assert!(!new.shares(&old, "player"));
    assert_eq!(old.get("player"), Some(&json!({"x":1})));
    assert_eq!(serde_json::to_value(&new).unwrap(), json!({"games":[{"id":0},{"id":1}],"player":{"x":2}}));
}

#[test]
fn rows_are_walked_again_only_for_another_choice_and_bound_again_only_for_what_they_read() {
    let watching = || Arc::new(List { template: text("state", read("run.state")), ..list() });
    let spec = watching();
    let mut old = Snapshot::from_iter([("games", games(MAX_ROWS)), ("run", Value::Null), ("player", Value::Null)]);
    let first = Rows::read(&spec, Scope::new(&old), 1, None);
    let mut next = |topic, value, spec: &Arc<List>| {
        let mut topics = old.clone();
        topics.set(topic, value);
        let rows = Rows::read(spec, Scope::new(&topics), 2, Some((&first, &old)));
        old = topics;
        (Arc::ptr_eq(&rows.ids, &first.ids), rows.revision)
    };
    assert_eq!(next("player", json!({"x":1}), &spec), (true, 1));
    assert_eq!(next("run", json!({"state":"live"}), &spec), (true, 2));
    assert_eq!(next("player", json!({"x":2}), &watching()), (true, 2), "a new view of the same rows");
    let filtered = Arc::new(List { keep: Some(read("row.id")), ..list() });
    assert_eq!(next("player", json!({"x":3}), &filtered), (false, 2), "another choice of the same rows");
    assert_eq!(next("games", games(2), &spec), (false, 2));
}

#[test]
fn a_filtered_row_reads_its_own_item() {
    let list = Arc::new(List { keep: Some(read("row.on")), ..list() });
    let topics = Snapshot::from_iter([("games", json!([{"id":1}, {"id":2, "on":true, "name":"Two"}]))]);
    let rows = Rows::read(&list, Scope::new(&topics), 1, None);
    assert_eq!(rows.ids[..], [RowId::Number(2)]);
    assert_eq!(rows.row(&topics, 0).unwrap()["name"], "Two");
}

#[test]
fn numbers_add_up_choose_and_read_as_a_clock_or_not_at_all() {
    let topics = Snapshot::from_iter([(TIME, json!({"now":4000})), (STATE, json!({"since":260, "tries":[1, 2]}))]);
    let is = |expr: Expr| expr.read(Scope::new(&topics));
    let passed = || Expr::Math(Math::Sub, Box::new([read("time.now"), read("state.since")]));
    let clock = |expr| is(Expr::Show(Box::new(expr), Format::Clock)).text().to_string();
    assert_eq!(clock(passed()), "1:02:20");
    assert_eq!(clock(read("state.since")), "04:20");
    assert_eq!(is(Expr::Count(path("state.tries"))), Scalar::Number(2.));
    assert_eq!(is(Expr::Math(Math::Div, Box::new([passed(), Expr::Literal(Scalar::Number(0.))]))), Scalar::Missing);
    let late = Expr::Compare(Comparison::Gt, Box::new([passed(), Expr::Literal(Scalar::Number(60.))]));
    let word = |word: &str| Expr::Literal(Scalar::Text(word.into()));
    assert_eq!(&*is(Expr::If(Box::new([late, word("late"), word("early")]))).text(), "late");
    assert_eq!(&*is(Expr::If(Box::new([read("state.none"), word("late"), word("early")]))).text(), "early");
}

#[test]
fn prose_is_read_whole_and_bounded() {
    let topics = Snapshot::from_iter([(STATE, json!({"notes":"# One\ntwo", "long":"x".repeat(MAX_PROSE + 1), "bell":"\u{7}"}))]);
    let prose = |at: &str| path(at).prose(Scope::new(&topics)).map(str::to_owned);
    assert_eq!(prose("state.notes").as_deref(), Some("# One\ntwo"));
    assert_eq!([prose("state.long"), prose("state.bell"), prose("state")], [None, None, None]);
}

#[test]
fn a_view_changes_with_any_topic_it_reads_and_no_other() {
    let press = Press { action: "go".into(), value: Some(read("values")), disabled: Some(read("settings")), reason: None };
    let button = Button { press, label: Some(read("game.name")), icon: None, alt: None, look: Look::Main, bad: false, busy: None };
    let range = |min| Range { min, max: read("player"), step: read("sheet"), unit: None };
    let control = Control {
        action: Some("set".into()),
        label: None,
        hint: None,
        value: None,
        disabled: None,
        reason: None,
        kind: Kind::Steps(range(read("collections"))),
    };
    let group = Group { flow: Flow::Column, gap: 0., pad: [0.; 2], align: Align::Spread, stand: Align::Start, scroll: false, shade: false };
    let list = List { keep: Some(read("input.find")), ..list() };
    let nodes = vec![
        node("go", Some(Expr::Not(Box::new(read("map")))), Body::Button(button)),
        node("list", Some(read("run")), Body::List(Arc::new(list))),
        node("steps", None, Body::Control(Box::new(control))),
    ];
    let hint = Hint { pad: Pad::A, label: read("time.now"), when: None, press: None };
    let view = View { large: false, back: None, focus: None, hints: vec![hint], root: node("root", None, Body::Group(group, nodes)) };
    let old = Snapshot::default();
    let changed = |topic| view.changed(&old, &Snapshot::from_iter([(topic, Value::Null)]));
    assert!(["values", "settings", "map", "run", "games", "game", "player", "sheet", "collections", INPUT, TIME].into_iter().all(changed));
    assert!(![FOCUS, STATE, "friends"].into_iter().any(changed));
    assert!(view.reads(INPUT) && view.reads(TIME) && !view.reads(FOCUS));
}

#[test]
fn a_list_kept_by_another_walks_no_further_than_one_bind_may() {
    let mut list = list();
    list.keep = Some(Expr::Compare(Comparison::Has, Box::new([read("state.marked"), read("row.id")])));
    let marked: Value = (0..10_000).collect();
    let topics: Snapshot = [("games", games(10_000)), ("state", json!({ "marked": marked }))].into_iter().collect();
    let walks = std::cell::Cell::new(WALKS);
    let kept = list.pick(Scope::new(&topics).within(&walks)).unwrap();
    assert_eq!((kept.len(), walks.get()), (WALKS / 10_000, 0));
    let count = Expr::Tally(path("games"), Box::new(Expr::Literal(Scalar::Bool(true))));
    assert_eq!(count.read(Scope::new(&topics).within(&walks)), Scalar::Missing);
    assert_eq!(count.read(Scope::new(&topics)), Scalar::Number(10_000.));
}
