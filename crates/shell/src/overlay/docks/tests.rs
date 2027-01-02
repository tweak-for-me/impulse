use super::*;
use crate::overlay::layout::{DOCKS, MODS_DOCK, plugin_dock};

const SCREEN: Size<Pixels> = size(px(1920.), px(1080.));

fn dock(id: &str) -> Spec {
    plugin_dock(id.to_owned().into(), "Route".into(), Credit::new("Roads", None))
}

#[test]
fn a_new_plugin_dock_leaves_the_session_and_the_game_controls_clear() {
    let temp = tempfile::tempdir().unwrap();
    let docks = Docks::load(&Paths::new(temp.path()), &DOCKS);
    let plugin = dock("plugin-test/counter");
    for screen in [size(px(1024.), px(640.)), SCREEN] {
        let session = docks.bounds(&crate::overlay::layout::SESSION_DOCK, screen);
        let bounds = docks.bounds(&plugin, screen);
        assert_eq!(bounds.right(), session.right());
        assert!(bounds.top() > session.bottom() && bounds.bottom() <= screen.height);
        assert!(bounds.left() > docks.bounds(&MODS_DOCK, screen).right());
    }
}

#[test]
fn a_plugins_dock_comes_back_where_it_was() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::new(temp.path());
    let route = dock("author.plugin/route");
    let told = |docks: &Docks| (docks.is_shown(&route), docks.bounds(&route, SCREEN));
    let kept = (true, Bounds::new(point(px(40.), px(120.)), size(px(500.), px(300.))));

    let mut docks = Docks::load(&paths, &DOCKS);
    docks.list(vec![route.clone()]);
    assert_eq!(told(&docks), (true, (route.first)(SCREEN)));
    docks.placed.edit(|placed| entry(placed, &route.id).bounds = Some([40., 120., 500., 300.]));
    assert_eq!(told(&docks), kept);

    docks.list(Vec::new());
    docks.list(vec![dock("author.plugin/other"), route.clone()]);
    assert_eq!(told(&docks), kept);

    // Ours are moved in a start without the plugin.
    Docks::load(&paths, &DOCKS).placed.edit(|placed| raise(placed, &MODS_DOCK.id));
    let mut docks = Docks::load(&paths, &DOCKS);
    docks.list(vec![route.clone()]);
    assert_eq!(told(&docks), kept);
}

#[test]
fn new_plugin_docks_show_apart_until_one_is_hidden() {
    let temp = tempfile::tempdir().unwrap();
    let mut docks = Docks::load(&Paths::new(temp.path()), &DOCKS);
    let two = [dock("a/one"), dock("b/two")];
    docks.list(two.to_vec());
    assert_eq!(docks.drawn.len(), 2);
    let heads = two.each_ref().map(|spec| docks.bounds(spec, SCREEN).top());
    assert!(heads[1] - heads[0] >= px(HEADER));

    docks.placed.edit(|placed| entry(placed, "a/one").shown = false);
    docks.list(two.to_vec());
    assert_eq!(docks.drawn.len(), 1);
    assert!(!docks.is_shown(&two[0]) && docks.is_shown(&two[1]));
}

#[test]
fn the_native_layout_keeps_its_order_and_shape_across_a_roster_change() {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::new(temp.path());
    let original = serde_json::json!([
        {"id":"mods","shown":false,"bounds":[40.0,120.0,500.0,300.0]},
        {"id":"toasts","shown":true,"bounds":null,"left":true}
    ]);
    std::fs::write(paths.docks(), original.to_string()).unwrap();
    let mut docks = Docks::load(&paths, &DOCKS);
    assert!(!docks.is_shown(&MODS_DOCK));
    docks.list(vec![dock("plugin-test/route")]);
    docks.list(vec![]);
    docks.placed.edit(|placed| raise(placed, "toasts"));
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(paths.docks()).unwrap()).unwrap();
    assert_eq!(saved, original);
}

#[test]
fn plugins_docks_come_after_ours_and_leave_them_be() {
    let temp = tempfile::tempdir().unwrap();
    let mut docks = Docks::load(&Paths::new(temp.path()), &DOCKS);
    let told = |docks: &Docks| DOCKS.map(|spec| (docks.is_shown(spec), docks.bounds(spec, SCREEN)));
    let before = told(&docks);

    docks.list(vec![dock("b/one"), dock("a/two")]);

    assert_eq!(told(&docks), before);
    let listed: Vec<_> = docks.specs.iter().map(|spec| spec.id.as_str()).collect();
    let (ours, plugins) = listed.split_at(docks.ours);
    assert_eq!(ours, DOCKS.map(|spec| spec.id.as_str()));
    assert_eq!(plugins, ["b/one", "a/two"]);
}

#[test]
fn thousands_of_closed_docks_add_no_frames() {
    let temp = tempfile::tempdir().unwrap();
    let mut docks = Docks::load(&Paths::new(temp.path()), &DOCKS);
    docks.placed.edit(|placed| {
        placed.extend((0..4_000).map(|i| Placed { shown: i == 42, ..Placed::new(&format!("author/{i}")) }));
    });
    docks.list((0..4_000).map(|i| dock(&format!("author/{i}"))).collect());
    let stack = docks.stacked();
    assert_eq!(stack.len(), DOCKS.len() + 1);
    assert_eq!(stack.last().unwrap().id, "author/42");
}

#[test]
fn a_dock_that_goes_lets_go_of_its_drag_and_toggle() {
    let temp = tempfile::tempdir().unwrap();
    let mut docks = Docks::load(&Paths::new(temp.path()), &DOCKS);
    let route = dock("author.plugin/route");
    let at = docks.bounds(&route, SCREEN);
    docks.toggles.extend([(route.id.clone(), at), (MODS_DOCK.id.clone(), at)]);
    docks.grab = Some(Grab { spec: Rc::new(route.clone()), resize: false, from: at.origin, start: at, now: Some((at, false)) });

    docks.list(vec![route]);
    assert!(docks.grab.is_some(), "a new list keeps the drag of a dock still in it");

    docks.list(Vec::new());
    assert!(docks.grab.is_none());
    assert_eq!(docks.toggles.keys().collect::<Vec<_>>(), [&MODS_DOCK.id]);
}
