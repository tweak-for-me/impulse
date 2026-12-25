use std::path::PathBuf;

use client::{
    map::state::{Layers, Link, PinEdit},
    storage::Paths,
};
use model::{Category, Frame, Group, Point};

use super::*;
use crate::{Load, map::sidebar::Results, run::Fix};

fn blank() -> Map {
    let frame = Frame { axes: [0, 2, 1], origin: Point { x: 0., y: 0. }, scale: (1., 1.) };
    let group = Group { id: "g".into(), name: String::new(), icon: None };
    Map {
        tile_sets: vec![],
        background: 0,
        categories: vec![Category { id: "c".into(), name: String::new(), color: 0, shown: true, groups: vec![group] }],
        pins: vec![],
        regions: vec![],
        labels: vec![],
        frame: Some(frame),
        teleport: false,
        unfinished: false,
    }
}

#[test]
fn totals_cover_every_page_and_only_order_changes_with_a_fix() {
    let map = Rc::new(blank());
    let mut board = Board::new(Paths::new(""), PathBuf::new());
    board.map = Load::Ready(map.clone());
    let saved = Rc::make_mut(&mut board.saved);
    let ids: Vec<_> = (0..SHOWN * 2)
        .map(|i| {
            let at = Point { x: i as f64, y: 0. };
            saved.add_pin(at, None, i.to_string(), Some(Link::Map("g".into())))
        })
        .collect();
    let last = ids.last().unwrap();
    saved.set_found_mine(last, true);
    board.layers = Rc::new(Layers::new(&map, saved));
    board.card = Some(Place::Mine(last.clone()));
    let matches = Results::new(&map, &board);
    let mut results = Listed::new(&matches, &board);
    assert_eq!((results.places.len(), matches.progress.found), (ids.len(), 1));
    assert_eq!(matches.changes(&board, None, true).len(), ids.len() - 1);
    assert_eq!(matches.changes(&board, None, false).len(), 1);
    assert_eq!(results.selected(&board, SHOWN), None);
    assert_eq!(results.selected(&board, ids.len()), Some(ids.len() - 1));
    board.fixed = true;
    board.player = Some(Fix { position: [ids.len() as f64, 0., 0.], bearing: None, height: true });
    results.order(&board, true);
    assert_eq!(results.selected(&board, SHOWN), Some(0));
    results.order(&board, false);
    assert_eq!(results.selected(&board, SHOWN), None);

    let saved = Rc::make_mut(&mut board.saved);
    saved.view_mut().filters.unfound_only = true;
    saved.edit_pin(&ids[0], PinEdit::Group(None));
    saved.delete_pin(&ids[1]);
    board.layers = Rc::new(Layers::new(&map, saved));
    let sections = Results::new(&map, &board);
    let filtered = Listed::new(&sections, &board);
    assert_eq!((filtered.places.len(), sections.progress.found), (ids.len() - 2, 0));
    assert_eq!(sections.groups[0][0].total, ids.len() - 3);
    assert_eq!(sections.changes(&board, Some((0, None)), true).len(), ids.len() - 3);
    assert_eq!(&*sections.mine, &ids[..1]);
    board.card = Some(Place::Mine(ids[0].clone()));
    assert_eq!(sections.selected(&board, &sections.mine), Some(0));
}

fn pin(id: &str, name: &str, group: (usize, usize)) -> model::Pin {
    model::Pin {
        id: id.into(),
        name: name.into(),
        group,
        at: Point { x: 0., y: 0. },
        description: String::new(),
        image: None,
        video: None,
        position: None,
        level: None,
    }
}

#[test]
fn search_intersects_the_view_across_groups_loose_pins_and_bulk_actions() {
    use client::map::state::{Builtin, Tally};
    let mut map = blank();
    map.categories[0].groups.push(Group { id: "h".into(), name: "Vaults".into(), icon: None });
    map.categories.push(Category {
        id: "other".into(),
        name: "Other".into(),
        color: 0,
        shown: true,
        groups: vec![Group { id: "z".into(), name: "Empty".into(), icon: None }],
    });
    map.pins =
        vec![pin("a", "Silver key", (0, 0)), pin("b", "Gold key", (0, 1)), pin("c", "Gold coin", (0, 1)), pin("d", "Lost key", (1, 0))];
    let map = Rc::new(map);
    let mut board = Board::new(Paths::new(""), PathBuf::new());
    board.map = Load::Ready(map.clone());
    let saved = Rc::make_mut(&mut board.saved);
    saved.set_found("a", true);
    saved.toggle_hidden("d");
    saved.add_pin(map.pins[0].at, None, "My key".into(), Some(Link::Map("h".into())));
    saved.add_pin(map.pins[0].at, None, "Spare key".into(), None);
    board.layers = Rc::new(Layers::new(&map, saved));
    board.search("key");
    let all = Results::new(&map, &board);
    assert_eq!(all.progress, Tally { found: 1, total: 4 });
    assert_eq!(all.categories[0].count, Tally { found: 1, total: 3 });
    assert_eq!(&*all.categories[0].visible, &[0, 1]);
    assert!(all.categories[1].visible.is_empty());
    assert_eq!(all.mine.len(), 1);
    assert_eq!(all.changes(&board, Some((0, Some(1))), true).len(), 2);
    assert_eq!(all.changes(&board, None, true).len(), 3);
    assert_eq!(all.changes(&board, None, false).len(), 1);

    Rc::make_mut(&mut board.saved).view_mut().apply(Builtin::Found, &board.layers);
    let found = Results::new(&map, &board);
    assert_eq!(&*found.categories[0].visible, &[0]);
    assert_eq!(found.progress, Tally { found: 1, total: 1 });
    assert!(found.mine.is_empty());
    assert_eq!(board.listing(&map).available(), all.progress);
    let view = Rc::make_mut(&mut board.saved).view_mut();
    view.apply(Builtin::Unfound, &board.layers);
    view.hide(&Link::Map("h".into()), true);
    let loose = Results::new(&map, &board);
    assert!(loose.categories.iter().all(|category| category.visible.is_empty()));
    assert_eq!(loose.changes(&board, None, true).len(), 1);
    assert!(!board.listing(&map).shows(1));
    Rc::make_mut(&mut board.saved).view_mut().toggle_pins();
    assert!(Results::new(&map, &board).places.is_empty());
}

#[test]
fn copies_share_one_bulk_change_even_when_the_original_was_unhidden() {
    let mut map = blank();
    map.pins.push(pin("a", "Stone", (0, 0)));
    let map = Rc::new(map);
    let mut board = Board::new(Paths::new(""), PathBuf::new());
    board.map = Load::Ready(map.clone());
    let saved = Rc::make_mut(&mut board.saved);
    let id = saved.clone_pin(&map, &map.pins[0]);
    saved.toggle_hidden("a");
    board.layers = Rc::new(Layers::new(&map, saved));
    let all = Results::new(&map, &board);
    assert_eq!(all.places.len(), 2);
    assert_eq!(all.progress.total, 1);
    assert_eq!(all.changes(&board, None, true).len(), 1);
    Rc::make_mut(&mut board.saved).set_found_mine(&id, true);
    let found = Results::new(&map, &board);
    assert_eq!(found.changes(&board, None, false).len(), 1);
    assert!(found.changes(&board, None, true).is_empty());
}
