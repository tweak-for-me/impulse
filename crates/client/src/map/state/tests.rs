use std::fs;

use model::{Category, Frame, Glyph, Group, Icon, Pin, Point, Region, Text, TileSet, Tiles};
use rustc_hash::FxHashSet as HashSet;
use serde_json::json;

use super::*;
use crate::storage::temp_paths;

pub(crate) fn map() -> Map {
    let tiles = Tiles { template: None, flipped: false, size: 256, min_zoom: 0, max_zoom: 0, bounds: None };
    let group = Group { id: "g".to_owned(), name: String::new(), icon: None };
    Map {
        tile_sets: vec![TileSet { id: String::new(), name: Text::Plain(String::new()), tiles }],
        background: 0,
        categories: vec![Category { id: "c".to_owned(), name: String::new(), color: 0, shown: false, groups: vec![group] }],
        pins: Vec::new(),
        regions: Vec::new(),
        labels: Vec::new(),
        frame: None,
        places: model::Places::Trainer,
        tied_to: None,
        teleport: false,
        unfinished: false,
    }
}

pub(crate) fn tied(game: &str, x: f64) -> Map {
    let frame = Frame::straight([0, 1, 2], Point { x, y: 0.5 }, (1. / 1024., 1. / 1024.));
    Map { places: model::Places::Camera, frame: Some(frame), tied_to: Some(game.into()), ..map() }
}

/// A plain pin of the map's one group, in the middle.
pub(crate) fn pin(id: &str) -> Pin {
    Pin {
        id: id.to_owned(),
        at: Point { x: 0.5, y: 0.5 },
        name: String::new(),
        description: String::new(),
        group: (0, 0),
        image: None,
        video: None,
        position: None,
        level: None,
    }
}

pub(crate) fn id(text: &str) -> Ref {
    Ref::parse(&format!("s:{text}")).unwrap()
}

fn older(paths: &Paths, file: &str, value: serde_json::Value) {
    let file = paths.map_state().join("s").join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, value.to_string()).unwrap();
}

#[test]
fn a_saved_region_title_hides_every_region_of_that_name() {
    let region = |id: &str, name: &str| Region {
        id: id.to_owned(),
        name: name.to_owned(),
        outlines: Vec::new(),
        color: 0,
        thickness: 1.,
        zoom: (0., 20.),
    };
    let regions = [region("a", "Camp"), region("b", "Camp"), region("c", "Keep")];
    let hidden = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<HashSet<String>>();
    // An older build's file: titles under `hidden_regions`.
    let mut view: View = serde_json::from_str(r#"{"hidden_regions": ["Camp", "Gone", "Keep"], "hidden_region_ids": ["Camp"]}"#).unwrap();
    view.resolve(&regions);
    // 0.7 saved "Camp" as the id of a region without one: now the regions of that name.
    assert_eq!((view.filters.hidden_regions, view.hidden_labels), (hidden(&["a", "b", "c"]), hidden(&["Gone"])));
}

#[test]
fn state_survives_a_round_trip_and_a_delete_leaves_a_tombstone() {
    let paths = temp_paths();
    let mut saved = Saved::load(&paths, &id("../aB"), &map());
    assert!(saved.view().filters.hidden_groups.contains("g"), "a new map hides what its source hides");
    saved.toggle_found("p1");
    saved.toggle_found("p2");
    saved.toggle_found("p2");
    saved.view_mut().camera = Some((0.5, 0.25, 4096.));
    let kept = saved.add_pin(Point { x: 0.5, y: 0.5 }, Some((&map(), [1., 2., 3.])), String::new(), None);
    let gone = saved.add_pin(Point { x: 0.1, y: 0.1 }, None, String::new(), None);
    saved.edit_pin(&kept, PinEdit::Name("Camp".to_owned()));
    saved.delete_pin(&gone);
    saved.flush();

    assert!(Saved::load(&paths, &id("../ab"), &map()).pins().next().is_none());
    let back = Saved::load(&paths, &id("../aB"), &map());
    assert_eq!((back.found("p1"), back.found("p2"), back.view().camera), (true, false, Some((0.5, 0.25, 4096.))));
    let source = map();
    let pins: Vec<_> = back.pins().map(|pin| (pin.name.as_str(), pin.position_on(&source))).collect();
    assert_eq!(pins, [("Camp", Some([1., 2., 3.]))]);
    assert!(back.mine.pins.iter().any(|pin| pin.id == gone && pin.deleted && pin.updated > pin.created));
}

#[test]
fn an_older_file_is_taken_over_once_with_the_same_ids_anywhere() {
    let mark = json!({"at": [0.5, 0.5], "position": [1., 2., 3.], "name": "Camp", "note": "fire", "color": 7});
    let old = json!({"found": ["x"], "hidden": [], "view": [0.5, 0.25, 64.], "marks": [mark, mark], "marks_shown": false});
    let paths = temp_paths();
    older(&paths, "old-map.json", old.clone());
    let saved = Saved::load(&paths, &id("old-map"), &map());
    assert!(saved.found("x") && !saved.view().pins_shown() && saved.view().filters.hidden_groups.is_empty());
    assert_eq!(saved.view().camera, Some((0.5, 0.25, 64.)));
    let pins: Vec<_> = saved.pins().map(|pin| (pin.id.clone(), pin.description.as_str(), pin.created)).collect();
    assert_eq!((pins[0].1, pins[0].2, pins[1].2), ("fire", 0, 1));
    assert_ne!(pins[0].0, pins[1].0);
    // The older file stays as it was, and the folder wins from now on.
    let file = paths.map_state().join("s").join("old-map.json");
    assert_eq!(fs::read_to_string(&file).unwrap(), old.to_string());
    older(&paths, "old-map.json", json!({"found": ["y"]}));
    assert!(Saved::load(&paths, &id("old-map"), &map()).found("x"));

    let other = temp_paths();
    older(&other, "old-map.json", old);
    let again: Vec<_> = Saved::load(&other, &id("old-map"), &map()).pins().map(|pin| pin.id.clone()).collect();
    assert_eq!(again, [pins[0].0.clone(), pins[1].0.clone()]);
}

#[test]
fn the_older_file_wins_over_the_v1_one_unless_it_is_no_map_state() {
    let paths = temp_paths();
    for (name, v2) in [("oldmap", json!({"found": ["v2"]})), ("badmap", json!({"found": 7}))] {
        older(&paths, &format!("{name}.json"), v2);
        older(&paths, &format!("v1/{name}.json"), json!({"found": ["v1"]}));
    }
    assert!(Saved::load(&paths, &id("oldmap"), &map()).found("v2"));
    assert!(Saved::load(&paths, &id("badmap"), &map()).found("v1"));
    // v1 kept letters and digits only: the file may be another map's.
    older(&paths, "v1/OldMap.json", json!({"found": ["v"]}));
    assert!(Saved::load(&paths, &id("OldMap"), &map()).found("v"));
    assert!(!Saved::load(&paths, &id("Old-Map"), &map()).found("v"));
}

#[test]
fn an_older_file_not_taken_over_shows_from_memory_and_nothing_is_written() {
    let paths = temp_paths();
    older(&paths, "m.json", json!({"found": ["x"]}));
    // A file where the staged folder goes.
    let staged = paths.map_files(&id("m")).staged();
    fs::create_dir_all(staged.dir().parent().unwrap()).unwrap();
    fs::write(staged.dir(), "").unwrap();
    let mut saved = Saved::load(&paths, &id("m"), &map());
    assert!(saved.found("x"));
    fs::remove_file(staged.dir()).unwrap();
    saved.toggle_found("y");
    saved.flush();
    assert!(!paths.map_files(&id("m")).dir().exists());
    let again = Saved::load(&paths, &id("m"), &map());
    assert!(again.found("x") && !again.found("y"));

    // One that is there but cannot be read: not taken for missing.
    fs::create_dir_all(paths.map_state().join("s").join("locked.json")).unwrap();
    let mut locked = Saved::load(&paths, &id("locked"), &map());
    assert!(locked.view().filters.hidden_groups.contains("g"));
    locked.toggle_found("y");
    locked.flush();
    assert!(!paths.map_files(&id("locked")).dir().exists());
}

#[test]
fn a_copy_hides_its_original_and_a_move_keeps_the_height() {
    let paths = temp_paths();
    let mut saved = Saved::load(&paths, &id("m"), &map());
    let pin = |id: &str| Pin {
        id: id.to_owned(),
        at: Point { x: 0.25, y: 0.5 },
        name: "Chest".to_owned(),
        description: "gold".to_owned(),
        group: (0, 0),
        image: None,
        video: None,
        // Up is the game's y here.
        position: Some([10., 7., 20.]),
        level: None,
    };
    let map = Map { pins: vec![pin("chest"), pin("gone"), pin("tree")], ..map() };
    saved.view_mut().toggle_pins();
    let copy = saved.override_pin(&map, &map.pins[0]);
    assert!(!saved.view().pins_shown(), "a copy in a group leaves MY PINS as they were");
    saved.toggle_hidden("gone");
    saved.toggle_found_mine(&copy);
    assert!(saved.found("chest"), "a copy's found is its original's");
    let total = |saved: &Saved| -> Tally { Layers::new(&map, saved).groups().map(|group| &group.tally).sum() };
    assert_eq!(total(&saved), Tally { found: 1, total: 2 }, "the copy counts in its group, the hidden one not");
    saved.toggle_hidden("chest");
    assert_eq!(total(&saved), Tally { found: 1, total: 2 }, "the original shown again: one place still");
    assert_eq!(saved.override_pin(&map, &map.pins[0]), copy, "one pin in place of the original, never two");
    assert!(saved.hidden("chest") && saved.my_pins().filter(|pin| pin.stands_for() == Some("chest")).count() == 1);
    let pin = saved.pin(&copy).unwrap();
    let group = Some(Link::Map("g".to_owned()));
    assert_eq!((pin.name.as_str(), pin.description.as_str(), &pin.group, pin.stands_for()), ("Chest", "gold", &group, Some("chest")));

    let frame = Frame::straight([0, 2, 1], Point { x: 0., y: 0. }, (0.025, 0.025));
    let placed = frame.to_map([1., 2., 3.]);
    let framed = Map { frame: Some(frame), ..map.clone() };
    saved.move_pin(&copy, Point { x: 0.5, y: 0.75 }, &framed);
    assert_eq!(saved.pin(&copy).unwrap().position_on(&framed), Some([20., 7., 30.]));
    saved.place_pin(&copy, [1., 2., 3.], &framed);
    let pin = saved.pin(&copy).unwrap();
    assert_eq!((pin.drawn_on(&framed), pin.position_on(&framed)), (placed, Some([1., 2., 3.])));
    let at = Point { x: 0.1, y: 0.1 };
    saved.move_pin(&copy, at, &map);
    let pin = saved.pin(&copy).unwrap();
    assert_eq!((pin.drawn_on(&map), pin.position_on(&map)), (at, None));
    saved.flush();
    let mut back = Saved::load(&paths, &id("m"), &map);
    assert!(back.hidden("chest") && back.hidden("gone") && back.pin(&copy).unwrap().stands_for() == Some("chest"));
    back.delete_pin(&copy);
    assert_eq!(total(&back), Tally { found: 0, total: 1 }, "with its copy gone, the original stays hidden");
}

#[test]
fn a_long_ids_folder_from_0_7_moves_to_its_bounded_name() {
    let paths = temp_paths();
    let long = id(&"A".repeat(61));
    let full = paths.unbounded_map_dir(&long).expect("61 capitals escape past the bound");
    let mut saved = Saved::load(&paths, &long, &map());
    saved.toggle_found("p1");
    saved.flush();
    // Where 0.7 kept it.
    fs::rename(paths.map_files(&long).dir(), &full).unwrap();
    let back = Saved::load(&paths, &long, &map());
    assert!(paths.map_files(&long).dir().is_dir() && !full.exists() && back.found("p1"));
}

#[test]
fn a_builtin_view_sets_the_filters_it_is_told_by() {
    let map = map();
    let layers = Layers::new(&map, &Saved::default());
    let mut view = View::first(&map);
    view.look.labels = false;
    view.apply(Builtin::Nothing, &layers);
    assert_eq!(view.builtin(&map, &layers, map.teleport), Some(Builtin::Nothing));
    view.apply(Builtin::Found, &layers);
    assert_eq!(view.builtin(&map, &layers, map.teleport), Some(Builtin::Found));
    view.apply(Builtin::Unfound, &layers);
    assert_eq!(view.builtin(&map, &layers, map.teleport), Some(Builtin::Unfound));
    assert!(!view.filters.found_only, "found and unfound at once show nothing");
    view.filters.hidden_groups.insert("g".to_owned());
    view.filters.unfound_only = false;
    assert_eq!(view.builtin(&map, &layers, map.teleport), Some(Builtin::Nothing));
    view.filters.unfound_only = true;
    assert_eq!(view.builtin(&map, &layers, map.teleport), None);
    view.hidden_labels.insert("Old title".to_owned());
    view.apply(Builtin::Everything, &layers);
    assert_eq!(view.builtin(&map, &layers, map.teleport), Some(Builtin::Everything));
    assert!(view.hidden_labels.is_empty(), "an old build's hidden title would hide its region again");
    assert!(!view.look.labels, "a layer is no part of a view");
}

#[test]
fn a_kept_view_comes_back_tells_a_change_and_survives_a_round_trip() {
    let (paths, map) = (temp_paths(), map());
    let layers = Layers::new(&map, &Saved::default());
    let mut saved = Saved::load(&paths, &id("v"), &map);
    let current = |saved: &Saved| saved.current(&map, &layers, false);
    saved.view_mut().filters.unfound_only = true;
    saved.save_view("Bosses".to_owned(), false);
    assert_eq!(current(&saved), CurrentView::Own { at: 0, changed: false });
    saved.view_mut().look.labels = false;
    assert_eq!(current(&saved), CurrentView::Own { at: 0, changed: false }, "a view without its layers ignores them");
    saved.view_mut().filters.unfound_only = false;
    assert_eq!(current(&saved), CurrentView::Own { at: 0, changed: true });
    saved.reset_view();
    assert!(saved.view().filters.unfound_only);
    saved.view_mut().apply(Builtin::Everything, &layers);
    assert_eq!(current(&saved), CurrentView::Builtin(Builtin::Everything));
    saved.apply_view(0);
    saved.view_mut().filters.teleport_only = true;
    saved.update_view();
    saved.flush();
    let mut back = Saved::load(&paths, &id("v"), &map);
    assert_eq!((back.views()[0].name.as_str(), back.views()[0].filters.teleport_only), ("Bosses", true));
    assert_eq!(back.current(&map, &layers, false), CurrentView::Own { at: 0, changed: false });
    assert!(!back.keeps_look());
    back.save_view("Bare".to_owned(), true);
    assert!(back.keeps_look());
    back.delete_view();
    assert!(!back.keeps_look());
    back.apply_view(0);
    back.delete_view();
    assert!(back.views().is_empty() && back.view().active.is_none() && back.view().filters.teleport_only, "the filters stay");
}

#[test]
fn setting_found_twice_keeps_the_first_stamp() {
    let mut saved = Saved::default();
    saved.set_found("a", true);
    let stamp = saved.progress.found["a"].updated;
    saved.set_found("a", true);
    assert_eq!(saved.progress.found["a"].updated, stamp);
    saved.set_found("a", false);
    assert!(!saved.found("a"));
}

#[test]
fn the_users_groups_sit_in_the_maps_categories_and_their_own_and_count_their_pins() {
    let paths = temp_paths();
    let map = map();
    let mut saved = Saved::load(&paths, &id("m"), &map);
    let camp = saved.add_category("Camp".to_owned(), 0x00FF00);
    let caves = Link::Own(saved.add_group("Caves".to_owned(), Link::Map("c".to_owned()), None, None).to_string());
    let tents = Link::Own(saved.add_group("Tents".to_owned(), Link::Own(camp.to_string()), None, None).to_string());
    let lost = Link::Own(saved.add_group("Lost".to_owned(), Link::Own("gone".to_owned()), None, None).to_string());
    let at = Point { x: 0.5, y: 0.5 };
    let [a, b, loose] = [(); 3].map(|_| saved.add_pin(at, None, String::new(), None));
    saved.edit_pin(&a, PinEdit::Group(Some(caves.clone())));
    saved.edit_pin(&b, PinEdit::Group(Some(lost)));
    saved.toggle_found_mine(&a);
    saved.flush();
    let saved = Saved::load(&paths, &id("m"), &map);

    let layers = Layers::new(&map, &saved);
    let names: Vec<Vec<&str>> =
        layers.categories.iter().map(|category| category.groups.iter().map(|group| group.name.as_str()).collect()).collect();
    assert_eq!(names, [vec!["", "Caves"], vec!["Tents"]], "a group whose category is gone waits");
    let group = layers.group((0, 1));
    assert_eq!((group.tally, group.mine, group.color), (Tally { found: 1, total: 1 }, true, 0), "of its category's color");
    assert_eq!((layers.group((1, 0)).color, layers.group((1, 0)).mine), (0x00FF00, false));
    let of = |id: &str| layers.group_of(saved.pin(id).unwrap());
    assert_eq!((of(&a), of(&b), of(&loose)), (Some((0, 1)), None, None));

    let mut view = View::default();
    view.apply(Builtin::Nothing, &layers);
    assert!(view.hides(&caves) && view.hides(&Link::Map("g".to_owned())));
    assert_eq!(view.builtin(&map, &layers, false), Some(Builtin::Nothing));
    view.hide(&tents, false);
    assert_eq!(view.builtin(&map, &layers, false), None);
}

#[test]
fn a_deleted_category_takes_its_groups_and_leaves_their_pins_of_no_group() {
    let paths = temp_paths();
    let map = map();
    let mut saved = Saved::load(&paths, &id("m"), &map);
    let camp = saved.add_category("Camp".to_owned(), 0x00FF00);
    let tents = saved.add_group("Tents".to_owned(), Link::Own(camp.to_string()), None, None);
    let caves = saved.add_group("Caves".to_owned(), Link::Map("c".to_owned()), None, None);
    let pin = saved.add_pin(Point { x: 0.5, y: 0.5 }, None, String::new(), Some(Link::Own(tents.to_string())));
    saved.edit_group(&caves, "Grottos".to_owned(), Link::Own(camp.to_string()), Some(1), None);
    saved.edit_category(&camp, "Base".to_owned(), 2);
    let layers = Layers::new(&map, &saved);
    assert_eq!((layers.categories[1].name.as_str(), layers.group((1, 1)).name.as_str()), ("Base", "Grottos"));

    saved.delete_category(&camp);
    assert!(saved.categories().next().is_none() && saved.groups().next().is_none(), "its groups go with it");
    assert_eq!(saved.pin(&pin).unwrap().group, None, "the pin stays");
    saved.flush();
}

#[test]
fn a_pin_wears_its_own_icon_else_its_groups_and_an_icon_gone_none() {
    let mut map = map();
    map.categories[0].groups[0].icon = Some(Icon::Glyph(Glyph { path: String::new() }));
    let mut saved = Saved::default();
    let star = saved.add_icon("star.png");
    assert_eq!(saved.add_icon("star.png"), star, "the same file is one icon");
    let chest = Some(IconRef::Group("g".to_owned()));
    let caves = Link::Own(saved.add_group("Caves".to_owned(), Link::Map("c".to_owned()), None, chest).to_string());
    let at = Point { x: 0.5, y: 0.5 };
    let [plain, starred, gone] = [(); 3].map(|_| saved.add_pin(at, None, String::new(), Some(caves.clone())));
    saved.edit_pin(&starred, PinEdit::Icon(Some(star)));
    saved.edit_pin(&gone, PinEdit::Icon(Some(IconRef::Own("gone".into()))));
    let loose = saved.add_pin(at, None, String::new(), None);

    let layers = Layers::new(&map, &saved);
    assert_eq!(layers.group((0, 1)).face, Some(Face::Map((0, 0))), "an own group in a built-in group's icon");
    let face = |id: &str| layers.face_of(saved.pin(id).unwrap()).cloned();
    let chest = Some(Face::Map((0, 0)));
    assert_eq!(
        [face(&plain), face(&starred), face(&gone), face(&loose)],
        [chest.clone(), Some(Face::Mine("star.png".into())), chest, None]
    );
}

#[test]
fn pin_slots_follow_the_first_live_copy_and_do_not_change_an_older_snapshot() {
    let mut saved = Saved::default();
    let pin = |name: &str| UserPin { id: "same".into(), name: name.into(), ..Default::default() };
    saved.mine.get_mut().pins = vec![pin("first"), pin("second")];
    assert_eq!(saved.pin("same").unwrap().name, "first");
    let snapshot = saved.clone();
    saved.delete_pin("same");
    assert_eq!(saved.pin("same").unwrap().name, "second");
    saved.edit_pin("same", PinEdit::Name("edited".into()));
    assert_eq!(saved.pin("same").unwrap().name, "edited");
    assert_eq!(snapshot.pin("same").unwrap().name, "first");
}

#[test]
fn an_import_adds_found_and_the_accounts_pins_once_and_never_unmarks() {
    let frame = Frame::straight([0, 2, 1], Point { x: 0.5, y: 0.5 }, (0.001, 0.001));
    let map = Map { pins: vec![pin("a"), pin("b")], frame: Some(frame), ..map() };
    let account_pin = |id: &str, at: Option<Point>, position: Option<[f64; 3]>| model::AccountPin {
        id: id.to_owned(),
        at,
        position,
        name: id.to_owned(),
        description: String::new(),
        color: None,
        found: true,
    };
    let account = model::AccountMap {
        found: vec!["a".to_owned(), "junk".to_owned()],
        pins: vec![
            account_pin("flat", Some(Point { x: 0.1, y: 0.2 }), None),
            account_pin("game", None, Some([100., 5., -200.])),
            account_pin("nowhere", None, None),
            account_pin("far", Some(Point { x: f64::INFINITY, y: 0. }), None),
        ],
    };
    let mut saved = Saved::default();
    saved.toggle_found("b");
    assert_eq!(saved.import(&map, &account), Imported { found: 3, added: 2, updated: 0 });
    assert!(saved.found("a") && saved.found("b") && !saved.found("junk"), "a union of the map's pins only");
    let game = saved.pins().find(|pin| pin.name == "game").unwrap();
    assert_eq!((game.at, game.position_on(&map)), ((0.6, 0.3), Some([100., 5., -200.])));
    assert!(saved.view().pins_shown() && saved.pins().all(|pin| saved.found_mine(pin)));

    let flat = saved.pins().find(|pin| pin.name == "flat").unwrap().id.clone();
    saved.set_found_mine(&flat, false);
    saved.edit_pin(&flat, PinEdit::Name("Mine now".to_owned()));
    let game = saved.pins().find(|pin| pin.name == "game").unwrap().id.clone();
    saved.delete_pin(&game);
    let again = saved.import(&map, &account);
    assert_eq!(again, Imported { found: 1, added: 0, updated: 1 }, "no copies; a deleted one stays deleted");
    assert_eq!(saved.pins().map(|pin| pin.name.as_str()).collect::<Vec<_>>(), ["flat"]);
    assert_eq!(saved.import(&map, &account), Imported::default());
    let town = || account_pin("town", Some(Point { x: 0.25, y: 0.25 }), None);
    let repeated = model::AccountMap { found: vec![], pins: vec![town(), town()] };
    assert_eq!(saved.import(&map, &repeated), Imported { found: 1, added: 1, updated: 0 });
    let town = saved.my_pins().next_back().unwrap();
    assert!(saved.pin(&town.id).is_some_and(|pin| saved.found_mine(pin)));
}

#[test]
fn a_maps_folder_names_its_map_and_a_folder_from_before_is_named_at_load() {
    let paths = temp_paths();
    let (first, second) = (id("a-long-id-".repeat(30).as_str()), id("b"));
    let mut saved = Saved::load(&paths, &first, &map());
    saved.toggle_found("p");
    saved.set_title("Embervale");
    saved.flush();
    let listed = |paths: &Paths| {
        let mut all: Vec<_> = known(paths).unwrap().into_iter().map(|known| (known.id.to_string(), known.title)).collect();
        all.sort();
        all
    };
    assert_eq!(listed(&paths), [(first.to_string(), "Embervale".to_owned())], "a long id is named whole, not by its hashed folder");
    // A folder 0.9 made has no identity file.
    let older = paths.map_files(&second);
    fs::create_dir_all(older.dir()).unwrap();
    fs::write(older.progress(), "{}").unwrap();
    assert_eq!(known(&paths).unwrap().len(), 2, "named by its folders' names");
    assert!(!older.ident().exists());
    drop(Saved::load(&paths, &second, &map()));
    assert!(older.ident().exists());
    let ids: Vec<_> = listed(&paths).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, [first.to_string(), second.to_string()]);
}

#[test]
fn deleting_a_maps_data_turns_marks_off_and_records_into_tombstones_and_leaves_other_maps() {
    let paths = temp_paths();
    let (gone, kept_map) = (id("gone"), id("kept"));
    let mut saved = Saved::load(&paths, &gone, &map());
    saved.toggle_found("p");
    saved.add_category("Camps".to_owned(), 0xFF0000);
    saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
    saved.flush();
    let mut other = Saved::load(&paths, &kept_map, &map());
    other.toggle_found("q");
    other.flush();
    assert!(kept(&paths, &gone));

    claim(&gone).unwrap().erase(&paths).unwrap();
    assert!(!kept(&paths, &gone) && kept(&paths, &kept_map));
    assert!(!paths.map_files(&gone).view().exists());
    let written: serde_json::Value = serde_json::from_slice(&fs::read(paths.map_files(&gone).preset("mine")).unwrap()).unwrap();
    assert_eq!(written["pins"][0]["deleted"], true);
    assert_eq!(known(&paths).unwrap().len(), 2, "the folder stays, named, with its tombstones");

    let back = Saved::load(&paths, &gone, &map());
    assert!(!back.found("p") && back.pins().next().is_none());
    assert!(Saved::load(&paths, &kept_map, &map()).found("q"));
}
