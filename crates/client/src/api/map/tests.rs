use std::rc::Rc;

use futures::executor::block_on;
use model::{Icon, Level, Map, Picture, Point};

use super::*;
use crate::{
    map::{
        Content, Place,
        listing::Search,
        state::{
            Link, PackFile, PackInfo, PackShare, PinEdit, Saved, View,
            tests::{id, map, pin, tied},
        },
    },
    storage::temp_paths,
};

fn content(map: &Rc<Map>, saved: &Saved) -> Content {
    Content::new(map.clone(), Rc::new(saved.clone()), Rc::default())
}

fn project(content: &Content) -> (MapIndex, MapScene) {
    let (index, scene, progress) = block_on(MapIndex::build(content, "Bay".into(), false, |_| "Winter".into())).unwrap();
    assert_eq!(Some(progress), block_on(index.progress(content)));
    (index, scene)
}

#[test]
fn only_a_plane_mark_can_use_the_players_height() {
    let mut m = map();
    m.frame = Some(model::Frame::straight([0, 2, 1], Point { x: 0.5, y: 0.5 }, (1., -1.)));
    m.pins = vec![pin("plane"), pin("exact"), pin("partial")];
    m.pins[1].position = Some([1., 2., 3.]);
    m.pins[2].position = Some([1., f64::NAN, 3.]);
    let mut saved = Saved::default();
    saved.add_pin(m.pins[0].at, None, "Camp".into(), None);
    let current = content(&Rc::new(m), &saved);
    let (index, _) = project(&current);
    let capability = |handle| index.card(&current, handle).unwrap()().teleport;
    assert_eq!(capability(0), None);
    assert_eq!(capability(1), Some(MapTeleport::Position));
    assert_eq!(capability(2), None);
    assert_eq!(capability(3), Some(MapTeleport::NeedsHeight));
}

#[test]
fn the_panel_shares_the_picture_point_but_not_another_games_coordinates() {
    let a = Rc::new(tied("a", 0.5));
    let b = Rc::new(tied("b", -0.5));
    let mut saved = Saved::default();
    saved.add_pin(Point { x: 0.5, y: 0.5 }, Some((&a, [0., 0., 7.])), String::new(), None);
    let card = |map| {
        let current = content(map, &saved);
        let (index, scene) = project(&current);
        assert_eq!(scene.pins[0].at, (0.5, 0.5));
        index.card(&current, 0).unwrap()()
    };
    let (here, there) = (card(&a), card(&b));
    assert_eq!((here.position, here.teleport), (Some([Some(0.), Some(0.), Some(7.)]), Some(MapTeleport::Position)));
    assert_eq!((there.position, there.teleport), (None, Some(MapTeleport::NeedsHeight)));
}

#[test]
fn duplicate_occurrences_and_a_copy_have_distinct_handles_but_one_mark() {
    let mut m = map();
    m.pins = vec![pin("a"), pin("a"), pin("b")];
    m.pins[1].at.x = 0.8;
    let m = Rc::new(m);
    let mut saved = Saved::default();
    let copy = saved.override_pin(&m, &m.pins[0]);
    saved.toggle_hidden("a");
    let loose = saved.add_pin(m.pins[0].at, None, "Camp".into(), None);
    let first = content(&m, &saved);
    let (index, scene) = project(&first);
    let list = index.list((1, 1), &Search::default(), &first, &saved, false);
    assert_eq!((list.available, list.tally), ((0, 5), (0, 3)));
    assert_eq!(scene.pins.len(), 5);
    assert_eq!(scene.pins[1].at.0, 0.8);
    assert_eq!(index.place(&first, 1), Some(&Place::Map(1)));
    assert_eq!(index.handle(&Place::Map(1)), Some(1));
    let target = index.place(&first, 3).unwrap();
    assert_eq!(target, &Place::Mine(copy.clone()));
    assert!(target.set_found(&m, &mut saved, true));
    assert!(!target.set_found(&m, &mut saved, true));
    let marked = content(&m, &saved);
    assert_eq!(block_on(index.progress(&marked)).as_deref(), Some("Cw=="));
    assert_eq!(index.place(&marked, 4), Some(&Place::Mine(loose.clone())));
    saved.move_pin(&copy, Point { x: 0.2, y: 0.6 }, &m);
    let moved = content(&m, &saved);
    assert!(index.card(&moved, 3).is_none());
    assert!(block_on(index.progress(&moved)).is_none());
    saved.delete_pin(&loose);
    assert!(index.place(&content(&m, &saved), 4).is_none());
    saved.toggle_hidden("b");
    assert!(index.place(&content(&m, &saved), 2).is_none());
    let mut fresh = map();
    fresh.pins = vec![pin("replacement")];
    assert!(index.card(&content(&Rc::new(fresh), &saved), 0).is_none());
    assert!(index.card(&first, u32::MAX).is_none());
}

#[test]
fn comparison_and_desktop_filters_do_not_change_the_enabled_pack_stack() {
    let mut m = map();
    m.categories[0].shown = true;
    m.pins = vec![pin("replaced"), pin("visible")];
    let m = Rc::new(m);
    let mut author = Saved::default();
    author.override_pin(&m, &m.pins[0]);
    let export = author.export(&id("map"), "Bay", PackInfo::default(), PackShare { progress: false, views: false });
    let file = PackFile::new(Default::default(), export.json, None, |_| None).unwrap();
    let mut saved = Saved::default();
    saved.add_pack(&m, &file, false).unwrap();
    saved.view_mut().hide(&Link::Map("g".into()), true);
    saved.set_original(true);
    let current = content(&m, &saved);
    let (index, scene) = project(&current);
    assert!(saved.original());
    let phone = Search::own(View::first(&m));
    assert_eq!(index.list((1, 1), &phone, &current, current.saved(), false).hidden, "AA==");
    assert_eq!(scene.pins.len(), 2);
    assert_eq!(index.place(&current, 0), Some(&Place::Map(1)));
    let place = index.place(&current, 1).unwrap();
    assert!(matches!(place, Place::Mine(_)) && !scene.pins[1].mine);
    assert!(place.geometry(&m, &saved).is_some());
    assert!(place.set_found(&m, &mut saved, true));
    assert!(saved.original() && saved.found("replaced"));
    assert!(!place.set_found(&m, &mut saved, true));
    saved.toggle_pack(&file.about.id);
    assert!(place.geometry(&m, &saved).is_none() && !place.set_found(&m, &mut saved, false));
    let off = content(&m, &saved);
    assert!(index.place(&off, 1).is_none());
    let (new, _) = project(&off);
    assert_eq!(new.place(&off, 0), Some(&Place::Map(0)));
}

#[test]
fn only_opted_in_cards_resolve_their_own_ordered_attachments() {
    use crate::{Registry, map::media};
    use image::{ImageFormat, RgbImage};
    use std::io::Cursor;
    let paths = temp_paths();
    let registry = Registry::default();
    let dir = paths.map_media();
    let mut png = Cursor::new(Vec::new());
    RgbImage::new(900, 120).write_to(&mut png, ImageFormat::Png).unwrap();
    let image = media::keep(&dir, png.get_ref()).unwrap();
    let video = media::keep(&dir, b"1234ftypisomabcd").unwrap();
    let mut saved = Saved::default();
    let id = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Camp".into(), None);
    for name in [format!("../{image}"), video.clone(), image.clone()] {
        saved.edit_pin(&id, PinEdit::AddMedia(name));
    }
    let m = Rc::new(map());
    let data = content(&m, &saved);
    let (private, _) = project(&data);
    assert_eq!(private.card(&data, 0).unwrap()().pictures, 0);
    assert!(private.picture(&data, 0, 0).is_none());
    let (index, _, _) = block_on(MapIndex::build(&data, "Bay".into(), true, |_| "Winter".into())).unwrap();
    let card = index.card(&data, 0).unwrap()();
    assert_eq!(card.pictures, 1);
    let json = serde_json::to_string(&card).unwrap();
    assert!(!json.contains(&image) && !json.contains(&video));
    assert!(index.picture(&data, 0, 1).is_none());
    assert!(index.picture(&data, 0, u32::MAX).is_none());
    let crate::media::Fetched::Ready(bytes) = index.picture(&data, 0, 0).unwrap()(&paths, &registry) else { panic!("picture missing") };
    assert_eq!(image::load_from_memory(&bytes).unwrap().width(), 750);
    saved.delete_pin(&id);
    assert!(index.picture(&content(&m, &saved), 0, 0).is_none());
}

#[test]
fn scene_and_card_do_not_serialize_resolvers_or_private_attachments() {
    let mut m = map();
    m.tile_sets[0].tiles.template = Some("private-tiles".into());
    m.categories[0].groups[0].id = "private-group".into();
    let mut shown = pin("private-id");
    shown.description = "Follow [steps](pin:private-id) to ![gate](https://private.test/file).\n\n**South**\n\n<https://private.test>\n\n<img src='private'>".into();
    shown.position = Some([1., f64::NAN, 3.]);
    shown.level = Some(Level::Below);
    shown.image = Some(Picture { preview: "https://private.test/preview".into(), full: "https://private.test/photo".into() });
    shown.video = Some("https://private.test/video".into());
    m.pins.push(shown);
    let mut saved = Saved::default();
    let mine = saved.add_pin(m.pins[0].at, None, "Camp".into(), None);
    saved.edit_pin(&mine, PinEdit::AddMedia("private-screen.png".into()));
    let current = content(&Rc::new(m), &saved);
    let (index, scene) = project(&current);
    assert_eq!(scene.sets[0].name, "Winter");
    assert_eq!(scene.pins[0].above, Some(false));
    assert!(scene.pins[1].mine);
    let text = String::from_utf8(scene.encode().unwrap()).unwrap();
    assert!(!text.contains("private") && !text.contains("steps") && !text.contains(&*mine));
    let card = index.card(&current, 0).unwrap()();
    let json = serde_json::to_string(&card).unwrap();
    assert!(json.contains("Follow <span>steps</span> to gate."));
    assert!(json.contains("<strong>South</strong>"));
    assert_eq!(card.position, Some([Some(1.), None, Some(3.)]));
    assert_eq!(card.pictures, 1);
    assert!(index.picture(&current, 0, 1).is_none());
    let local = index.card(&current, 1).unwrap()();
    assert_eq!(local.pictures, 0);
    assert!(!serde_json::to_string(&(card, local)).unwrap().contains("private"));
}

#[test]
fn a_video_only_pin_has_no_gallery_and_a_still_without_a_preview_uses_the_public_photo() {
    let mut m = map();
    m.pins = vec![pin("video"), pin("photo")];
    m.pins[0].video = Some("https://private.test/clip".into());
    m.pins[1].image = Some(Picture { preview: String::new(), full: "https://private.test/photo".into() });
    m.categories[0].groups[0].icon = Some(Icon::Glyph(model::Glyph { path: String::new() }));
    let data = content(&Rc::new(m), &Saved::default());
    let (index, scene) = project(&data);
    assert_eq!(scene.icons, [MapIcon::Glyph]);
    assert_eq!(index.card(&data, 0).unwrap()().pictures, 0);
    assert!(index.picture(&data, 0, 0).is_none());
    assert_eq!(index.card(&data, 1).unwrap()().pictures, 1);
    assert!(index.picture(&data, 1, 0).is_some());
}

#[test]
fn a_pin_in_place_of_the_maps_shows_its_photo_until_it_has_its_own() {
    let mut m = map();
    m.pins = vec![pin("photo")];
    m.pins[0].image = Some(Picture { preview: "https://private.test/preview".into(), full: String::new() });
    let m = Rc::new(m);
    let mut saved = Saved::default();
    let mine = saved.override_pin(&m, &m.pins[0]);
    let pictures = |saved: &Saved| {
        let data = content(&m, saved);
        project(&data).0.card(&data, 0).unwrap()().pictures
    };
    assert_eq!(pictures(&saved), 1);
    saved.edit_pin(&mine, PinEdit::AddMedia("own.png".into()));
    assert_eq!(pictures(&saved), 0, "its own, which this phone is not shown");
}

#[test]
fn adding_or_unhiding_a_pin_needs_a_new_scene_not_just_progress() {
    let mut m = map();
    m.pins = vec![pin("a"), pin("b")];
    let m = Rc::new(m);
    let mut saved = Saved::default();
    saved.toggle_hidden("a");
    let (index, _) = project(&content(&m, &saved));
    saved.toggle_hidden("a");
    assert!(block_on(index.progress(&content(&m, &saved))).is_none());
    let (index, _) = project(&content(&m, &saved));
    saved.add_pin(m.pins[0].at, None, "Camp".into(), None);
    assert!(block_on(index.progress(&content(&m, &saved))).is_none());
}

#[test]
fn a_short_ring_does_not_drop_the_map_and_card_tables_keep_their_cells() {
    let mut m = map();
    let mut gate = pin("gate");
    gate.description = "Gate | Count\n--- | ---\nNorth | 12".into();
    m.pins.push(gate);
    m.regions.push(model::Region {
        id: "invalid".into(),
        name: "Bay".into(),
        color: 1,
        thickness: 1.,
        zoom: (0., 1.),
        outlines: vec![vec![]],
    });
    let data = content(&Rc::new(m), &Saved::default());
    let (index, scene) = project(&data);
    assert!(scene.regions.is_empty());
    let card = String::from_utf8(index.card(&data, 0).unwrap()().encode().unwrap()).unwrap();
    assert!(card.contains("<th>Gate</th>") && card.contains("<td>North</td>") && card.contains("<td>12</td>"));
}

#[test]
fn a_tile_is_in_grid_and_in_coverage_before_the_row_flips() {
    let mut m = map();
    m.tile_sets[0].tiles = model::Tiles {
        template: Some("{z}/{x}/{y}".into()),
        flipped: true,
        size: 256,
        min_zoom: 1,
        max_zoom: 2,
        bounds: Some([Point { x: 0., y: 0. }, Point { x: 0.5, y: 0.5 }]),
    };
    let (index, _) = project(&content(&Rc::new(m), &Saved::default()));
    assert_eq!(index.tile(0, 2, 0, 1).as_deref(), Some("2/0/2"));
    for (set, z, x, y) in [(1, 1, 0, 0), (0, 0, 0, 0), (0, 1, 0, 1), (0, 2, 2, 0), (0, 255, 0, 0), (0, 2, 0, u32::MAX)] {
        assert!(index.tile(set, z, x, y).is_none());
    }
}

#[test]
fn invalid_geometry_cannot_turn_a_required_number_into_json_null() {
    let mut m = map();
    m.tile_sets[0].tiles.bounds = Some([Point { x: f64::NAN, y: 0. }, Point { x: 1., y: 1. }]);
    let data = content(&Rc::new(m), &Saved::default());
    assert!(block_on(MapIndex::build(&data, String::new(), false, |_| String::new())).is_err());
}

#[test]
fn the_group_limit_is_checked_before_projecting_places() {
    let groups = |count| {
        let mut map = map();
        map.categories[0].groups = (0..count).map(|id| model::Group { id: id.to_string(), name: String::new(), icon: None }).collect();
        map.pins.push(pin("a"));
        content(&Rc::new(map), &Saved::default())
    };
    assert_eq!(project(&groups(4096)).1.categories[0].groups.len(), 4096);
    assert!(block_on(MapIndex::build(&groups(4097), String::new(), false, |_| panic!("over budget"))).is_err());
}

#[test]
fn the_place_limit_includes_the_users_additions() {
    let mut m = map();
    m.pins = (0..100_000).map(|_| pin("same")).collect();
    let m = Rc::new(m);
    let mut saved = Saved::default();
    let current = content(&m, &saved);
    let (index, scene) = project(&current);
    assert_eq!(scene.pins.len(), 100_000);
    let found = block_on(index.progress(&current)).unwrap();
    assert_eq!(found.len(), 16_668);
    assert!(found.starts_with("AAAA"));
    drop((index, scene));
    saved.add_pin(m.pins[0].at, None, "One more".into(), None);
    assert!(block_on(MapIndex::build(&content(&m, &saved), String::new(), false, |_| String::new())).is_err());
}

#[test]
fn a_large_scene_reuses_icons_and_bounds_the_encoded_body() {
    let mut m = map();
    m.categories[0].groups[0].icon = Some(Icon::Image { url: "private".into(), cell: None });
    m.pins = (0..10_000).map(|i| pin(&i.to_string())).collect();
    let current = content(&Rc::new(m), &Saved::default());
    let (index, mut scene) = project(&current);
    assert_eq!(scene.pins.len(), 10_000);
    assert_eq!(scene.categories[0].groups[0].icon, Some(0));
    assert!(scene.pins.iter().all(|pin| pin.icon == Some(0)));
    assert!(index.icon(0).is_some() && index.icon(1).is_none());
    assert_eq!(scene.icons, [MapIcon::Picture]);
    assert_eq!(block_on(index.progress(&current)).unwrap().len(), 1668);
    assert!(scene.encode().is_ok());
    scene.name = "\0".repeat(3 << 20);
    assert!(scene.encode().is_err());
}

#[test]
fn a_screen_lists_by_its_own_filters_in_scene_handles_and_leaves_the_desktop_alone() {
    let mut m = map();
    m.pins = vec![pin("a"), pin("b"), pin("c")];
    m.pins[1].name = "Gate".into();
    let m = Rc::new(m);
    let mut saved = Saved::default();
    saved.set_found("a", true);
    saved.add_pin(m.pins[0].at, None, "Tent".into(), Some(Link::Map("g".into())));
    let current = content(&m, &saved);
    let (index, _) = project(&current);
    let mut phone = Search::own(View::first(&m));
    let list = |phone: &Search| index.list((1, 1), phone, &current, &saved, false);
    let first = list(&phone);
    assert_eq!((first.places.as_str(), first.hidden.as_str(), first.tally), ("AA==", "AQ==", (0, 0)), "the map's default hides g");
    let apply = |phone: &mut Search, command| index.apply(phone, command, &current, &saved);
    apply(&mut phone, MapCommand::Group { category: 0, group: 0, shown: true });
    let shown = list(&phone);
    assert_eq!((shown.places.as_str(), shown.tally, shown.groups.clone()), ("Dw==", (1, 4), vec![(1, 4)]));
    assert_eq!(shown.view, Some(MapPick::Builtin { view: MapBuiltin::Everything }));
    apply(&mut phone, MapCommand::View { view: MapPick::Builtin { view: MapBuiltin::Unfound } });
    apply(&mut phone, MapCommand::Scope { group: Some((0, 0)) });
    apply(&mut phone, MapCommand::Group { category: 0, group: 0, shown: false });
    let scoped = list(&phone);
    assert_eq!((scoped.places.as_str(), scoped.stage.as_deref()), ("Dg==", Some("AA==")), "a scoped list inspects a group that is off");
    apply(&mut phone, MapCommand::Query { query: " GATE ".into() });
    assert_eq!((list(&phone).places.as_str(), list(&phone).query.as_str()), ("Ag==", "gate"));
    apply(&mut phone, MapCommand::Scope { group: Some((5, 0)) });
    assert_eq!(list(&phone).scope, None);
    apply(&mut phone, MapCommand::Labels { on: false });
    apply(&mut phone, MapCommand::Clusters { on: false });
    assert_eq!(list(&phone).look, MapLook { labels: false, regions: true, clusters: false });
    assert!(current.saved().view().look == View::default().look);
    assert!(current.saved().view().filters == View::default().filters);
}

#[test]
fn a_screen_keeps_explicit_layer_choices_by_id_not_preset_overrides_or_tile_indices() {
    use crate::{remote::Devices, storage::Stored};
    let mut devices = Stored::<Devices>::default();
    devices.get_mut().add("Android");
    let bay = id("bay");
    let mut m = map();
    let mut winter = map().tile_sets.remove(0);
    winter.id = "winter".into();
    m.tile_sets.push(winter);
    let m = Rc::new(m);
    let mut saved = Saved::default();
    saved.view_mut().look.labels = false;
    saved.save_view("Quiet".into(), true);
    let current = content(&m, &saved);
    let (index, _) = project(&current);
    let mut phone = Search::own(devices.map_view(0, &bay, &m));
    let preset = MapPick::Saved { id: saved.views()[0].id.clone() };
    assert!(index.apply(&mut phone, MapCommand::View { view: preset }, &current, &saved).is_none());
    for command in [MapCommand::Style { set: 1 }, MapCommand::Regions { on: false }] {
        let change = index.apply(&mut phone, command, &current, &saved).unwrap();
        Devices::save_layer(&mut devices, 0, &bay, change);
    }
    assert!(index.apply(&mut phone, MapCommand::Style { set: 2 }, &current, &saved).is_none());
    let list = index.list((1, 1), &phone, &current, &saved, false);
    assert_eq!(list.set, 1);
    assert!(!list.look.labels && !list.look.regions);
    let restored = devices.map_view(0, &bay, &m);
    assert!(restored.look.labels && !restored.look.regions);
    assert_eq!(restored.tile_set_of(&m).0, 1);
    let other = devices.map_view(0, &id("cave"), &m);
    assert_eq!(other.look, restored.look);
    assert_eq!(other.tile_set_of(&m).0, 0);
    let mut newer = map();
    for id in ["spring", "winter"] {
        let mut set = map().tile_sets.remove(0);
        set.id = id.into();
        newer.tile_sets.push(set);
    }
    assert_eq!(restored.tile_set_of(&newer).0, 2);
}

#[test]
fn a_view_is_picked_by_id_from_the_newest_catalog() {
    let m = Rc::new(map());
    let mut saved = Saved::default();
    let current = content(&m, &saved);
    let (index, _) = project(&current);
    saved.save_view("Mine".into(), false);
    let id = saved.views()[0].id.clone();
    let mut phone = Search::own(View::first(&m));
    let pick = |id: &str| MapCommand::View { view: MapPick::Saved { id: id.into() } };
    index.apply(&mut phone, pick("gone"), &current, &saved);
    assert_eq!(index.list((1, 1), &phone, &current, &saved, false).view, Some(MapPick::Builtin { view: MapBuiltin::Nothing }));
    index.apply(&mut phone, pick(&id), &current, &saved);
    let list = index.list((1, 1), &phone, &current, &saved, false);
    assert_eq!((list.view, list.changed), (Some(MapPick::Saved { id: id.clone() }), false));
    assert_eq!(list.views[0].name, "Mine");
    index.apply(&mut phone, MapCommand::Group { category: 0, group: 0, shown: false }, &current, &saved);
    assert!(index.list((1, 1), &phone, &current, &saved, false).changed);
}
