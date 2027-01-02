use model::panels::{
    Align, Choice, Comparison, Control, Expr, Flow, Group, Kind, Lay, List, MAX_ROWS, Node, Options, Part, Path, Press, Role, RowId,
    Scalar, Sizing, Tone, Typed,
};
use serde_json::json;

use super::{
    page::{Drawn, Steps},
    *,
};

fn path(of: &str) -> Path {
    let (row, path) = of.strip_prefix("row.").map_or((false, of), |path| (true, path));
    Path { row, parts: path.split('.').map(|name| Part::Name(name.into())).collect() }
}

fn read(of: &str) -> Expr {
    Expr::Read(path(of))
}

fn word(word: &str) -> Expr {
    Expr::Literal(Scalar::Text(word.into()))
}

fn node(key: &str, body: Body) -> Node {
    Node { key: key.into(), when: None, size: Sizing::default(), body }
}

fn text(key: &str, text: Expr) -> Node {
    node(key, Body::Text { text, role: Role::Body, tone: Tone::Normal, lines: 1, align: Align::Start })
}

fn games(keep: Option<Expr>) -> Node {
    let list = List {
        items: path("games"),
        row_id: path("row.id"),
        action: Some("open".into()),
        keep,
        sort: None,
        limit: MAX_ROWS,
        lay: Lay::Rows { height: 40. },
        gap: 0.,
        framed: false,
        template: text("title", read("row.title")),
        lead: None,
        empty: None,
    };
    node("games", Body::List(Arc::new(list)))
}

fn control(key: &str, value: Option<Expr>, kind: Kind) -> Node {
    let control = Control { action: None, label: None, hint: None, value, disabled: None, reason: None, kind };
    node(key, Body::Control(Box::new(control)))
}

fn view(nodes: Vec<Node>) -> View {
    let group = Group { flow: Flow::Column, gap: 0., pad: [0.; 2], align: Align::Spread, stand: Align::Start, scroll: false, shade: false };
    View { large: false, back: None, focus: None, hints: vec![], root: node("root", Body::Group(group, nodes)) }
}

fn rows(order: impl Iterator<Item = usize>) -> Value {
    order.map(|id| json!({"id":id, "title":id.to_string(), "odd":if id % 2 == 1 { "odd" } else { "even" }})).collect()
}

fn of(topics: impl IntoIterator<Item = (&'static str, Value)>) -> Snapshot {
    topics.into_iter().collect()
}

fn said(page: &Page, key: &str) -> String {
    let Some(Face::Text { text, .. }) = page.face(key) else { panic!("{key} is no text") };
    text.to_string()
}

#[test]
fn a_moving_player_rebinds_its_line_and_leaves_the_large_list_beside_it() {
    let view = view(vec![text("place", read("player.x")), games(None)]);
    let mut kept = Kept::default();
    let mut topics = of([("games", rows(0..MAX_ROWS)), ("player", json!({"x":1}))]);
    let still = Page::default().next(&view, topics.clone(), &mut kept);
    topics.set("player", json!({"x":2}));
    let moved = still.next(&view, topics, &mut kept);
    assert_eq!([said(&still, "place"), said(&moved, "place")], ["1", "2"]);
    let [before, after] = [&still, &moved].map(|page| &page.lists["games"]);
    assert!(Arc::ptr_eq(&before.ids, &after.ids));
    assert_eq!(before.revision, after.revision, "the rows on screen keep their cells");
    assert_ne!(still.revision, moved.revision, "a press drawn before is of another page");
}

#[test]
fn a_list_reads_the_tab_over_it_and_the_words_beside_it_read_the_chosen_row() {
    let choice = |id: &str| Choice { id: id.into(), label: word(id), count: None };
    let tabs = control("kind", None, Kind::Tabs(Options { said: vec![choice("odd"), choice("even")], read: None, most: 8 }));
    let keep = Expr::Compare(Comparison::Eq, Box::new([read("row.odd"), read("input.kind")]));
    let view = view(vec![text("hero", read("focus.games.title")), tabs, games(Some(keep))]);
    let (mut kept, topics) = (Kept::default(), of([("games", rows(1..9))]));
    let page = Page::default().next(&view, topics.clone(), &mut kept);
    assert_eq!((page.lists["games"].ids.len(), &*said(&page, "hero")), (4, "1"), "the first tab and the first row lead");
    assert!(kept.choose(&"games".into(), &page.lists["games"], 2) && !kept.choose(&"games".into(), &page.lists["games"], 2));
    let page = page.next(&view, topics.clone(), &mut kept);
    assert_eq!(said(&page, "hero"), "5");
    assert!(kept.hold(&"kind".into(), "even") && !kept.hold(&"kind".into(), "even"));
    let page = page.next(&view, topics, &mut kept);
    assert_eq!(said(&page, "hero"), "6", "the row that came in the place of the one filtered out");
    assert_eq!(*kept.input(), json!({"kind":"even"}));
}

#[test]
fn a_full_page_under_a_dialog_does_not_claim_focus_when_its_view_arrives() {
    let mut cx = gpui_kit::TestAppContext::single();
    let mut screen = view(vec![games(None)]);
    screen.focus = Some("games".into());
    let screen = Arc::new(screen);
    for autofocus in [false, true] {
        let panel = cx.new(|cx| Panel::new(Space::Whole, Rc::new(|_, _| None), cx));
        panel.update(&mut cx, |panel, cx| {
            panel.show(screen.clone(), Arc::default(), Arc::default(), autofocus, cx);
            assert_eq!(panel.want.take().is_some(), autofocus);
            panel.show(screen.clone(), Arc::default(), Arc::default(), autofocus, cx);
            assert!(panel.want.is_none());
        });
    }
}

#[test]
fn picking_in_two_rows_tells_both_ids_without_writing_the_shared_template_key() {
    let mut cx = gpui_kit::TestAppContext::single();
    let panel = cx.new(|cx| Panel::new(Space::Whole, Rc::new(|_, _| None), cx));
    let sent = Rc::new(std::cell::RefCell::new(Vec::new()));
    let _events = cx.update(|cx| {
        let sent = sent.clone();
        cx.subscribe(&panel, move |_, action: &Action, _| sent.borrow_mut().push(action.clone()))
    });
    panel.update(&mut cx, |panel, cx| {
        let choice = |id: &str| Choice { id: id.into(), label: word(id), count: None };
        let kind = Kind::Tabs(Options { said: vec![choice("one"), choice("two")], read: None, most: 8 });
        panel.show(Arc::new(view(vec![control("tab", None, kind)])), Arc::default(), Arc::default(), false, cx);
        panel.pick(&"tab".into(), None, "two", None, cx);
        let Some(Face::Control(tab)) = panel.page.face("tab") else { panic!() };
        assert!(matches!(&tab.kind, KindFace::Tabs(options) if options.current == Some(1)));
        for row in [9, 4] {
            panel.pick(&"pick".into(), Some("change"), "one", Some(&RowId::Number(row)), cx);
        }
    });
    let sent = sent.borrow();
    assert_eq!(sent.iter().map(|event| event.row.clone()).collect::<Vec<_>>(), [Some(json!(9)), Some(json!(4))]);
    assert!(sent.iter().all(|event| event.value == "one" && *event.input == json!({"tab":"two"})));
}

#[test]
fn the_chosen_row_is_followed_by_its_id() {
    let view = view(vec![games(None)]);
    let mut kept = Kept::default();
    let page = Page::default().next(&view, of([("games", rows(0..10_000))]), &mut kept);
    assert!(kept.choose(&"games".into(), &page.lists["games"], 9_998));
    let page = page.next(&view, of([("games", rows((0..10_000).rev()))]), &mut kept);
    assert_eq!((kept.chosen("games"), &page.lists["games"].ids[1]), (Some(1), &RowId::Number(9_998)));
    let page = page.next(&view, of([("games", rows(0..1))]), &mut kept);
    assert_eq!(kept.chosen("games"), Some(0));
    page.next(&view, of([("games", rows(0..0))]), &mut kept);
    assert_eq!(kept.chosen("games"), Some(0), "an empty list forgets nothing");
}

#[test]
fn a_field_keeps_what_was_typed_until_the_plugin_says_another_value() {
    let field = Kind::Input { typed: Typed::Text, placeholder: None, error: None, limit: 200 };
    let view = view(vec![control("name", Some(read("state.name")), field)]);
    let mut kept = Kept::default();
    let named = |name: &str| of([(STATE, json!({"name":name}))]);
    let page = Page::default().next(&view, named("one"), &mut kept);
    assert_eq!(&*kept.value("name"), "one");
    kept.hold(&"name".into(), "typed");
    let page = page.next(&view, named("one"), &mut kept);
    assert_eq!(&*kept.value("name"), "typed");
    page.next(&view, named("two"), &mut kept);
    assert_eq!(&*kept.value("name"), "two");
}

#[test]
fn what_lacks_its_value_takes_no_press() {
    let press = |value| Press { action: "go".into(), value, disabled: None, reason: None };
    let button = |value| {
        let (look, label) = (model::panels::Look::Usual, Some(word("Go")));
        Body::Button(model::panels::Button { press: press(value), label, icon: None, alt: None, look, bad: false, busy: None })
    };
    let toggle = |value| control("toggle", Some(read(value)), Kind::Toggle);
    let view = view(vec![node("go", button(Some(read("game.id")))), node("free", button(None)), toggle("watch")]);
    let off = |topics| {
        let page = Page::default().next(&view, topics, &mut Kept::default());
        let disabled = |key| match page.face(key) {
            Some(Face::Button(button)) => button.press.disabled,
            Some(Face::Control(control)) => control.disabled,
            _ => panic!("{key}"),
        };
        [disabled("go"), disabled("free"), disabled("toggle")]
    };
    assert_eq!(off(Snapshot::default()), [true, false, true]);
    assert_eq!(off(of([("game", json!({"id":4})), ("watch", true.into())])), [false; 3]);
}

#[test]
fn a_number_moves_by_whole_steps_and_shows_as_many_digits_as_they_have() {
    let steps = |min, max, step| Steps { min, max, step, unit: None };
    assert_eq!([0.3, 2.96, 9., -4.].map(|value| steps(0.5, 3., 0.1).settle(value)), [0.5, 3., 3., 0.5]);
    assert_eq!(steps(0., 1., 0.1).settle(0.1 + 0.2), 0.3);
    assert_eq!(steps(-0.3, 0.4, 0.1).stops(), Some(8));
    assert_eq!(steps(0., 1., 0.3).stops(), None);
    assert_eq!(steps(0., 1., 0.3).settle(1.), 1.);
    assert_eq!(steps(0., 255., 1.).stops(), None);
    assert_eq!([steps(0., 9., 1.).words(2.), steps(0., 9., 0.5).words(2.), steps(0., 9., 0.25).words(2.)], ["2", "2.0", "2.00"]);
    assert_eq!(Steps { unit: Some("m".into()), ..steps(0., 9., 1.) }.words(3.), "3 m");
}

#[test]
fn boxes_around_nothing_are_nothing() {
    let empty = |view: &View, topics| Page::default().next(view, topics, &mut Kept::default()).is_empty();
    let list = view(vec![games(None), node("line", Body::Divider { label: None })]);
    assert!(empty(&list, Snapshot::default()));
    assert!(!empty(&list, of([("games", rows(0..1))])));
    let hidden = Node { when: Some(read("run.active")), ..text("live", word("Live")) };
    assert!(empty(&view(vec![hidden]), Snapshot::default()));
    assert!(Page::default().is_empty());
}

#[test]
fn every_glyph_a_plugin_may_name_is_drawn() {
    assert!(model::panels::GLYPHS.iter().all(|name| crate::ui::assets::Icon::named(name).is_some()));
}

#[test]
fn a_row_is_bound_in_its_own_scope() {
    let view = view(vec![games(None)]);
    let page = Page::default().next(&view, of([("games", rows(5..7))]), &mut Kept::default());
    let rows = &page.lists["games"];
    let Some(Drawn { face: Face::Text { text, .. }, .. }) = Drawn::bind(&rows.list.template, rows.scope(&page.topics, 1)) else { panic!() };
    assert_eq!(text, "6");
}

#[test]
fn what_cannot_be_seen_is_not_drawn_and_an_id_keeps_it() {
    let hidden = "gpj.\u{202e}exe";
    let press = Press { action: "go".into(), value: Some(read("game.name")), disabled: None, reason: None };
    let button = model::panels::Button {
        press,
        label: Some(read("game.name")),
        icon: None,
        alt: None,
        look: model::panels::Look::Usual,
        bad: false,
        busy: None,
    };
    let view = view(vec![node("go", Body::Button(button))]);
    let page = Page::default().next(&view, of([("game", json!({"name": hidden}))]), &mut Kept::default());
    let Some(Face::Button(button)) = page.face("go") else { panic!() };
    assert_eq!((button.name.as_str(), &button.press.value), ("gpj.exe", &json!(hidden)));
}

#[test]
fn tabs_whose_rows_come_later_start_on_the_first() {
    let read_rows = model::panels::Listed { items: path("state.folders"), id: path("row.id"), label: path("row.id"), count: None };
    let view = view(vec![control("folder", None, Kind::Tabs(Options { said: vec![], read: Some(read_rows), most: 8 }))]);
    let mut kept = Kept::default();
    let folders = |names: &[&str]| of([(STATE, json!({"folders": names.iter().map(|id| json!({"id": id})).collect::<Vec<_>>()}))]);
    let page = Page::default().next(&view, folders(&[]), &mut kept);
    assert_eq!(&*kept.value("folder"), "");
    let page = page.next(&view, folders(&["one", "two"]), &mut kept);
    assert_eq!(&*kept.value("folder"), "one");
    kept.hold(&"folder".into(), "two");
    page.next(&view, folders(&["zero", "one", "two"]), &mut kept);
    assert_eq!(&*kept.value("folder"), "two");
}

#[test]
fn a_list_of_a_former_view_keeps_its_row_but_not_any_number_of_them() {
    let named = |name: usize| {
        let Body::List(list) = games(None).body else { unreachable!() };
        view(vec![node(&format!("games{name}"), Body::List(list))])
    };
    let (mut kept, topics) = (Kept::default(), of([("games", rows(0..9))]));
    let mut page = Page::default().next(&named(0), topics.clone(), &mut kept);
    assert!(kept.choose(&"games0".into(), &page.lists["games0"], 4));
    for name in [1, 0] {
        page = page.next(&named(name), topics.clone(), &mut kept);
    }
    assert_eq!(kept.chosen("games0"), Some(4));
    for name in 1..200 {
        page = page.next(&named(name), topics.clone(), &mut kept);
    }
    assert!(page.topics.get(model::panels::FOCUS).unwrap().as_object().unwrap().len() <= 65);
}

#[test]
fn the_focus_goes_with_its_row_and_to_the_field_a_view_names() {
    let (mut cx, _) = crate::plugins::test_window();
    let panel = cx.new(|cx| Panel::new(Space::Whole, Rc::new(|_, _| None), cx));
    let shown = panel.clone();
    struct Root(gpui_kit::Entity<Panel>);
    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.0.clone())
        }
    }
    let window = cx.open_window(gpui_kit::size(gpui_kit::px(800.), gpui_kit::px(600.)), |_, _| Root(shown)).into();
    let draw = |cx: &mut gpui_kit::TestAppContext| {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window, |_, w, cx| {
                w.draw(cx).clear(cx);
                w.simulate_next_frame(cx);
            })
            .unwrap();
        }
    };
    let field = Kind::Input { typed: Typed::Search, placeholder: None, error: None, limit: 20 };
    let mut screen = view(vec![games(None), control("query", None, field)]);
    screen.focus = Some("query".into());
    let topics = |order: Vec<usize>| Arc::new(of([("games", rows(order.into_iter()))]));
    panel.update(&mut cx, |panel, cx| panel.show(Arc::new(screen), Arc::default(), topics((0..8).collect()), true, cx));
    draw(&mut cx);
    cx.update_window(window, |_, w, cx| assert!(panel.read(cx).is_typing(w, cx))).unwrap();
    panel.update(&mut cx, |panel, cx| {
        panel.choose(&"games".into(), &RowId::Number(5), cx);
        panel.want = Some("games".into());
        cx.notify();
    });
    draw(&mut cx);
    let stood = |cx: &mut gpui_kit::TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let (focus, list) = panel.read(cx).stood.clone().unwrap();
            assert!(focus.is_focused(w) && panel.read(cx).focus.contains_focused(w, cx));
            list
        })
        .unwrap()
    };
    assert_eq!(stood(&mut cx), "games");
    panel.update(&mut cx, |panel, cx| panel.bind(topics(vec![0, 1, 5, 2, 3, 4, 6, 7]), cx));
    draw(&mut cx);
    assert_eq!(stood(&mut cx), "games");
    cx.update(|cx| assert_eq!(panel.read(cx).kept.chosen("games"), Some(2)));
}
