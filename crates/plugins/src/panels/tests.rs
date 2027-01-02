use model::panels::{
    Button, Control, GLYPHS, Kind, Lay, Length, List, Listed, Look, MAX_TEXT, Options, Path, Press, Rows, Scalar, Scope, Snapshot,
};
use serde_json::json;

use super::{controls::MAX_INPUTS, lists::MAX_LISTS, *};

fn text(key: usize) -> Value {
    json!({"kind":"text", "key": key.to_string(), "text":"score"})
}

fn group(children: Vec<Value>) -> Value {
    json!({"kind":"column", "key":"root", "children":children})
}

fn games() -> Value {
    json!({
        "kind":"list", "key":"games", "items":{"path":"games"}, "id":"id", "action":"open",
        "row":{"kind":"row", "children":[
            {"kind":"text", "text":{"path":"row.name"}, "width":"fill"},
            {"kind":"text", "text":{"path":"row.score", "format":"percent"},
             "when":{"and":[{"not":{"path":"run.active"}}, {"gt":[{"path":"row.score"},0]}]}}
        ]}
    })
}

fn covers() -> Value {
    json!({
        "kind":"grid", "key":"covers", "least":123, "items":{"path":"games"}, "id":"game", "action":"open",
        "tile":{"kind":"tile", "picture":{"path":"row.cover"}, "ratio":"8:9", "title":{"path":"row.name"},
            "note":[
                {"when":{"path":"row.ready"}, "icon":"check", "text":{"join":[{"path":"row.mods"}, " mods"]}, "tone":"good"},
                {"icon":"minus", "text":"No table yet", "tone":"quiet"}
            ],
            "corner":{"when":{"path":"row.favorite"}, "icon":"star"}}
    })
}

fn refused(view: Value) -> String {
    format!("{:#}", import(view).unwrap_err())
}

fn with(mut node: Value, key: &str, value: Value) -> Value {
    node[key] = value;
    node
}

fn list(view: View) -> Arc<List> {
    let Body::List(list) = view.root.body else { panic!() };
    list
}

fn control(value: Value) -> Control {
    let Body::Control(control) = import(value).unwrap().root.body else { panic!() };
    *control
}

#[test]
fn template_binds_a_row_and_the_current_topics_without_reimport() {
    let view = import(with(with(games(), "large", true.into()), "back", "up".into())).unwrap();
    assert!(view.large && view.back.as_deref() == Some("up"));
    let list = list(view);
    let games = json!([{"id":"abc", "name":"One", "score":0.75}]);
    let mut data = Snapshot::from_iter([("games", games), ("run", json!({"active":false}))]);
    let rows = Rows::read(&list, Scope::new(&data), 1, None);
    let Body::Group(_, cells) = &list.template.body else { panic!() };
    let Body::Text { text, .. } = &cells[0].body else { panic!() };
    assert_eq!(&*text.read(rows.scope(&data, 0)).text(), "One");
    let Body::Text { text, .. } = &cells[1].body else { panic!() };
    assert!(rows.scope(&data, 0).visible(&cells[1].when));
    assert_eq!(&*text.read(rows.scope(&data, 0)).text(), "75%");
    data.set("run", json!({"active":true}));
    assert!(!rows.scope(&data, 0).visible(&cells[1].when));
}

#[test]
fn a_library_is_a_grid_of_tiles_with_a_lead_and_its_second_action_on_a_button() {
    let lead = json!({"label":"Last played", "text":{"path":"row.played"}});
    let hint = json!({"button":"x", "label":"Launch", "action":"play", "value":{"path":"focus.covers.game"}});
    let mut view = with(covers(), "lead", lead);
    for (key, value) in [("large", json!(true)), ("focus", json!("covers")), ("hints", json!([{"button":"a", "label":"Open"}, hint]))] {
        view = with(view, key, value);
    }
    let view = import(view).unwrap();
    assert!(view.large && view.focus.as_deref() == Some("covers") && view.reads("focus"));
    assert_eq!((view.hints[0].pad, view.hints[1].pad), (Pad::A, Pad::X));
    assert!(view.hints[1].press.as_ref().is_some_and(|press| &*press.action == "play" && press.value.is_some()));
    let list = list(view);
    assert_eq!((list.lay, list.gap), (Lay::Grid { least: 123., height: None }, 16.));
    assert!(list.lead.as_ref().is_some_and(|lead| lead.label.is_some() && lead.text.is_some()));
    let Body::Tile(tile) = &list.template.body else { panic!() };
    assert_eq!((tile.ratio, tile.notes.len(), tile.corners.len()), (8. / 9., 2, 1));
    let say =
        |view: Value| refused(view).contains("its own") || refused(with(covers(), "focus", "nobody".into())).contains("names no node");
    assert!(say(with(covers(), "hints", json!([{"button":"b", "label":"Up", "action":"up"}]))));
}

#[test]
fn a_shelf_of_covers_filters_sorts_and_lies_over_a_hero() {
    let shelf = json!({
        "kind":"shelf", "key":"recent", "least":150, "tall":225, "items":{"path":"games"}, "id":"game",
        "action":"open", "filter":{"has":[{"path":"row.name"}, {"path":"input.find"}]}, "sort":{"by":"played", "down":true}, "limit":20,
        "tile":{"kind":"picture", "src":{"path":"row.cover"}, "alt":{"path":"row.name"}, "ratio":"none"}, "empty":"Nothing yet"
    });
    let hero = json!({"kind":"stack", "key":"hero", "height":"40%", "children":[
        {"kind":"picture", "src":{"path":"focus.recent.hero"}, "alt":{"path":"focus.recent.name"}, "look":"plain"},
        {"kind":"column", "stand":"end", "shade":true, "pad":[18, "wide"], "children":[
            {"kind":"text", "role":"title", "text":{"path":"focus.recent.name"}},
            {"kind":"button", "label":"Play", "action":"play", "value":{"path":"focus.recent.game"}, "look":"main"}
        ]}
    ]});
    let view = import(with(group(vec![hero, shelf]), "scroll", true.into())).unwrap();
    assert!(view.reads("focus") && view.reads("input"));
    let Body::Group(Group { flow: Flow::Column, scroll: true, .. }, nodes) = view.root.body else { panic!() };
    assert_eq!(nodes[0].size.height, Some(Length::Part(0.4)));
    let Body::Group(_, hero) = &nodes[0].body else { panic!() };
    assert!(matches!(hero[1].body, Body::Group(Group { pad: [18., 16.], shade: true, .. }, _)));
    let Body::List(list) = &nodes[1].body else { panic!() };
    assert_eq!((list.lay, list.gap, list.limit), (Lay::Shelf { width: 150., height: Some(225.) }, 16., 20));
    assert!(list.empty.as_ref().is_some_and(|empty| empty.text.is_none()));
    assert!(list.sort.as_ref().is_some_and(|sort| sort.by.row && sort.down) && list.keep.is_some());
}

#[test]
fn template_cannot_evade_key_scope_or_create_nested_controls() {
    for template in [text(1), games(), json!({"kind":"input", "action":"note"}), json!({"kind":"button", "label":"Run", "action":"run"})] {
        assert!(import(group(vec![text(1), with(games(), "row", template)])).is_err());
    }
    assert!(import(with(games(), "id", "".into())).is_err());
    assert!(refused(with(games(), "row", json!({"kind":"progress"}))).contains("a text or a picture"));
    assert!(refused(with(text(1), "key", "here".into())).contains("never a key"));
    let twice = with(covers()["tile"].clone(), "action", "open".into());
    assert!(refused(with(covers(), "tile", twice)).contains("not both"));
    let card = json!({"kind":"card", "action":"open", "children":[{"kind":"button", "label":"Run", "action":"run"}]});
    assert!(refused(card).contains("one button"));
}

#[test]
fn a_row_of_mods_holds_a_switch_or_steps_by_its_kind() {
    let cell = |kind: &str, more: Value| {
        let mut cell = json!({"kind":kind, "when":{"eq":[{"path":"row.kind"}, kind]}, "width":"fill", "label":{"path":"row.name"},
            "hint":{"path":"row.hint"}, "value":{"path":"row.value"}, "action":"set"});
        cell.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        cell
    };
    let steps = json!({"min":{"path":"row.min"}, "max":{"path":"row.max"}, "step":1});
    let picks = json!({"options":{"items":{"path":"row.options"}, "id":"value", "label":"name"}});
    let row = json!({"kind":"row", "children":[{"kind":"text", "text":{"path":"row.name"}, "width":1}, 
        cell("toggle", json!({})), cell("steps", steps), cell("select", picks)]});
    let mods = with(with(with(games(), "row", row), "rows", "large".into()), "look", "framed".into());
    let mods = list(import(with(mods, "action", Value::Null)).unwrap());
    assert!(mods.framed && mods.action.is_none() && mods.lay == Lay::Rows { height: 56. });
}

#[test]
fn a_choice_without_an_action_is_the_screens_own_and_a_switch_always_tells() {
    let options = json!([{"id":"all", "label":"All", "count":{"path":"games", "format":"count"}}, {"id":"ready", "label":"Ready"}]);
    let tabs = json!({"kind":"tabs", "key":"kind", "value":"all", "options":options});
    let Control { action: None, kind: Kind::Tabs(Options { said: choices, read: None, .. }), value: Some(_), .. } = control(tabs.clone())
    else {
        panic!()
    };
    assert_eq!((choices.len(), &*choices[1].id), (2, "ready"));
    let rows = json!({"items":{"path":"collections"}, "id":"id", "label":"name", "count":"mods"});
    let Kind::Tabs(Options { read: Some(Listed { count: Some(Path { row: true, .. }), .. }), most: 8, .. }) =
        control(with(tabs.clone(), "options", rows)).kind
    else {
        panic!()
    };
    let led = json!({"first":[{"id":"all", "label":"All"}], "items":{"path":"collections"}, "id":"id", "label":"name"});
    let Kind::Tabs(Options { said, read: Some(_), .. }) = control(with(tabs.clone(), "options", led)).kind else { panic!() };
    assert_eq!(said.len(), 1, "one of its own before those of the topic");
    assert!(refused(with(tabs.clone(), "options", json!([{"id":"all", "label":"All"}]))).contains("2 to 8"));
    let twice = json!([{"id":"all", "label":"All"}, {"id":"all", "label":"All"}]);
    assert!(refused(with(tabs, "options", twice)).contains("have the id all"));
    assert!(refused(json!({"kind":"toggle", "value":true})).contains("action is missing"));
    let field = control(json!({"kind":"input", "type":"number", "placeholder":"1 to 99", "limit":2}));
    assert!(matches!(field.kind, Kind::Input { limit: 2, .. }) && field.action.is_none());
}

#[test]
fn a_field_of_the_row_may_lead_into_another_topic_only_in_a_list() {
    let value = json!({"path":["values.values", {"path":"row.cheat"}]});
    assert!(refused(json!({"kind":"text", "text":value})).contains("only in a list"));
    assert!(import(json!({"kind":"text", "text":{"path":["values.values", {"path":"focus.mods.cheat"}]}})).is_ok());
    assert!(import(json!({"kind":"text", "text":{"tally":[{"path":"games"}, {"path":"row.favorite"}]}})).is_ok());
    let list = json!({"kind":"list", "items":{"path":"sheet.cheats"}, "id":"cheat", "row":{"kind":"text", "text":value}});
    assert!(import(list).is_ok());
}

#[test]
fn words_of_the_design_read_as_they_are_written() {
    for (node, takes) in [
        (json!({"kind":"markdown", "text":"# One\n- two"}), true),
        (json!({"kind":"markdown", "text":{"path":"state.notes"}}), true),
        (json!({"kind":"markdown", "text":{"join":["a", "b"]}}), false),
        (json!({"kind":"stat", "label":"Best", "value":{"path":"state.best", "format":"clock"}, "look":"line"}), true),
        (json!({"kind":"progress", "label":"Reading the save"}), true),
        (json!({"kind":"progress", "value":{"div":[{"path":"state.at"}, 3]}, "number":true}), true),
        (json!({"kind":"progress", "value":true}), false),
        (json!({"kind":"callout", "tone":"warning", "title":"No heights", "action":{"label":"Why", "action":"why"}}), true),
        (json!({"kind":"callout", "tone":"good", "text":"Done"}), false),
        (json!({"kind":"callout"}), false),
        (json!({"kind":"empty", "icon":"clock", "title":"No tries yet", "actions":[{"label":"How it counts", "action":"how"}]}), true),
        (json!({"kind":"empty", "title":"Nothing", "actions":[]}), false),
        (json!({"kind":"badge", "label":"New", "tone":"accent", "icon":"check", "look":"outline"}), true),
        (json!({"kind":"icon", "name":"zap", "tone":"accent"}), true),
        (json!({"kind":"icon", "name":"wand"}), false),
        (json!({"kind":"button", "icon":"star", "action":"keep"}), false),
        (json!({"kind":"button", "icon":"star", "alt":"Favorite", "action":"keep"}), true),
        (json!({"kind":"divider", "label":"Bosses"}), true),
    ] {
        assert_eq!(import(node.clone()).is_ok(), takes, "{node}");
    }
    assert!(GLYPHS.is_sorted());
}

#[test]
fn tree_budgets_include_the_root_and_the_last_leaf() {
    let mut deep = text(0);
    for n in 1..MAX_DEPTH {
        deep = json!({"kind":"column", "key":n.to_string(), "children":[deep]});
    }
    assert!(import(deep.clone()).is_ok());
    assert!(import(group(vec![deep])).is_err());
    assert!(import(group((1..MAX_NODES).map(text).collect())).is_ok());
    assert!(import(group((0..MAX_NODES).map(text).collect())).is_err());
    let row = |count: usize| with(games(), "row", group((1..count).map(text).collect()));
    assert!(import(row(MAX_IN_ROW)).is_ok());
    assert!(import(row(MAX_IN_ROW + 1)).is_err());
    let lists = |count: usize| {
        let list = |n: usize| with(with(games(), "key", format!("list{n}").into()), "row", text(n));
        group((0..count).map(list).collect())
    };
    assert!(import(lists(MAX_LISTS)).is_ok());
    assert!(import(lists(MAX_LISTS + 1)).is_err());
}

#[test]
fn malformed_bindings_are_rejected_even_when_hidden() {
    let mut deep = Value::Bool(true);
    for _ in 0..8 {
        deep = json!({"not":deep});
    }
    for expr in [
        deep,
        json!({"or":[true]}),
        json!({"lt":[true,1]}),
        json!({"eq":[1]}),
        json!({"path":"row.id"}),
        json!({"path":"run..active"}),
        json!({"path":"run", "extra":0}),
        json!({"script":"guest"}),
        json!({"join":["a", "b"]}),
        json!({"if":[true, 1]}),
        json!({"sub":["a", 1]}),
        json!({"sub":[2, 1], "format":"count"}),
        json!("true"),
    ] {
        let root = group(vec![with(text(0), "when", expr)]);
        assert!(import(with(root, "when", false.into())).is_err());
    }
}

#[test]
fn expression_cost_is_bounded_per_binding_and_per_panel() {
    let wide = json!({"and":vec![json!({"or":[true,true,true,true,true,true,true,true]});8]});
    assert!(import(with(text(0), "when", wide)).is_err());
    let most = json!({"and":vec![json!({"or":[true,true,true,true,true,true,true]});7]});
    let rows = (1..MAX_NODES).map(|i| with(text(i), "when", most.clone()));
    assert!(import(group(rows.collect())).is_err());
}

#[test]
fn an_error_names_the_node_and_what_it_takes_and_never_echoes_a_free_text() {
    let input = |i: usize| json!({"kind":"input", "key":i.to_string()});
    assert!(import(group((0..=MAX_INPUTS).map(input).collect())).is_err());
    let button = json!({"kind":"button", "key":"mark", "action":"set", "label":"Mark", "value":{"path":"run.id"}});
    let body = import(button.clone()).unwrap().root.body;
    let Body::Button(Button { press: Press { value: Some(value), .. }, look: Look::Usual, .. }) = body else { panic!() };
    assert_eq!(value.read(Scope::new(&Snapshot::from_iter([("run", json!({"id":42}))]))), Scalar::Number(42.));
    for (key, value, said) in [
        ("action", json!("invalid action"), "in root: in mark: action is 1 to 64"),
        ("label", json!("x".repeat(MAX_TEXT + 1)), "in root: in mark: in label: a text is one line"),
        ("extra", json!(0), "in root: in mark: button has no extra"),
        ("no space", json!(0), "in root: in mark: button has no such property"),
        ("look", json!("glass"), "in root: in mark: look is one of main, usual, quiet"),
        ("width", json!("half"), "in root: in mark: width is fit, fill, a number"),
    ] {
        let error = refused(group(vec![with(button.clone(), key, value)]));
        assert!(error.starts_with(said), "{error}");
        assert!(!error.contains("invalid action") && error.len() < 200);
    }
}
