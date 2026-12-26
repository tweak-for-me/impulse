use model::Pin;

use super::*;

const NONE: Include = Include { pictures: false, videos: false };
const VIDEOS: Include = Include { pictures: false, videos: true };

fn url(name: &str) -> String {
    format!("server://cdn/{name}")
}

fn square(id: &str, name: &str, low: (f64, f64), high: (f64, f64)) -> Region {
    let ring =
        vec![Point { x: low.0, y: low.1 }, Point { x: high.0, y: low.1 }, Point { x: high.0, y: high.1 }, Point { x: low.0, y: high.1 }];
    Region { id: id.into(), name: name.into(), color: 0, thickness: 1., outlines: vec![ring], zoom: (0., 20.) }
}

/// A pin whose preview and original are the one picture named like it.
fn shown(id: &str, x: f64, y: f64) -> Pin {
    let mut place = pin(id);
    place.at = Point { x, y };
    place.image = Some(Picture { preview: url(id), full: url(id) });
    place
}

/// `a` and `b` overlap in the middle; `p4` lies in neither.
fn world() -> Map {
    let mut map = map();
    map.regions = vec![square("a", "Camp", (0., 0.), (0.6, 0.5)), square("b", "Camp", (0.4, 0.), (1., 0.5))];
    map.pins = vec![shown("p1", 0.1, 0.2), shown("p2", 0.5, 0.2), shown("p3", 0.9, 0.2), shown("p4", 0.5, 0.9)];
    map
}

fn inspected(map: &Map, paths: &Paths) -> Arc<Catalog> {
    block_on(Catalog::inspect(map, paths.clone(), None))
}

fn scoped(catalog: &Arc<Catalog>, ids: &[&str]) -> Plan {
    block_on(catalog.plan(ids.iter().map(|id| (*id).to_owned()).collect()))
}

fn listed(plan: &Plan, group: usize) -> Vec<String> {
    let mut urls: Vec<_> = plan.groups[group].urls.iter().map(|url| url.trim_start_matches("server://cdn/").to_owned()).collect();
    urls.sort();
    urls
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn overlapping_regions_select_a_shared_pin_once_and_ids_not_names_pick_pieces() {
    let (paths, _, _) = served();
    let catalog = inspected(&world(), &paths);
    assert_eq!(listed(&scoped(&catalog, &["a"]), 0), ["p1", "p2"]);
    assert_eq!(listed(&scoped(&catalog, &["b"]), 0), ["p2", "p3"]);
    assert_eq!(listed(&scoped(&catalog, &["b", "a", "a"]), 0), ["p1", "p2", "p3"]);
    assert_eq!(listed(&scoped(&catalog, &[]), 0), ["p1", "p2", "p3", "p4"]);
    assert_eq!(scoped(&catalog, &["Camp"]).pictures(), 0, "a name is not an id");
}

#[test]
fn regional_counts_cover_every_batch_of_ten_thousand_pins() {
    let (paths, _, server) = served();
    let mut map = world();
    map.regions.push(square("south", "South", (0., 0.5), (1., 1.)));
    map.pins = (0..10_000)
        .map(|i| {
            let mut place = pin(&i.to_string());
            place.at = Point { x: (i % 100) as f64 / 100. + 0.005, y: i as f64 / 10_000. };
            place.image = Some(Picture { preview: url(&format!("column-{}", i % 100)), full: url(&format!("row-{}", i / 100)) });
            place
        })
        .collect();
    let catalog = inspected(&map, &paths);
    assert_eq!(scoped(&catalog, &["a"]).pictures(), 110);
    assert_eq!(scoped(&catalog, &["b"]).pictures(), 110);
    assert_eq!(scoped(&catalog, &["a", "b"]).pictures(), 150);
    assert_eq!(scoped(&catalog, &["a", "b", "south"]).pictures(), 200);
    assert_eq!(asked(&server), 0);
}

#[test]
fn records_sharing_a_piece_id_keep_all_their_outlines() {
    let (paths, _, _) = served();
    let mut map = world();
    map.regions[1].id = "a".into();
    let catalog = inspected(&map, &paths);
    assert_eq!(listed(&scoped(&catalog, &["a", "a"]), 0), ["p1", "p2", "p3"]);
}

#[test]
fn a_region_of_several_outlines_selects_every_part_and_nothing_between() {
    let (paths, _, _) = served();
    let mut map = map();
    let mut isles = square("m", "Isles", (0., 0.), (0.2, 0.2));
    isles.outlines.push(square("", "", (0.8, 0.8), (1., 1.)).outlines.remove(0));
    map.regions = vec![isles];
    map.pins = vec![shown("west", 0.1, 0.1), shown("east", 0.9, 0.9), shown("between", 0.5, 0.5)];
    let catalog = inspected(&map, &paths);
    assert_eq!(listed(&scoped(&catalog, &["m"]), 0), ["east", "west"]);
}

#[test]
fn an_unknown_or_empty_scope_selects_nothing_instead_of_the_whole_map() {
    let (paths, registry, server) = served();
    let mut map = world();
    map.regions.push(square("empty", "Void", (0.7, 0.7), (0.8, 0.8)));
    map.pins[0].video = Some(url("clip"));
    let catalog = inspected(&map, &paths);
    for ids in [&["gone"][..], &["empty"], &["gone", "empty"], &[""]] {
        let nothing = scoped(&catalog, ids);
        assert_eq!((nothing.pictures(), nothing.videos(), nothing.total(BOTH)), (0, 0, 0), "{ids:?}");
    }
    assert_eq!(scoped(&catalog, &["gone", "a"]).pictures(), 2);
    let result = block_on(scoped(&catalog, &["gone"]).run(BOTH, Arc::new(registry), Arc::default(), |_| {}));
    assert_eq!((result.total, result.done, asked(&server)), (0, 0, 0));
    assert!(!paths.pictures().exists() && !paths.videos().exists());
}

#[test]
fn a_url_shared_with_an_excluded_pin_keeps_the_role_it_has_in_the_scope() {
    let (paths, registry, server) = served();
    let mut map = map();
    map.regions = vec![square("a", "Camp", (0., 0.), (0.5, 0.5))];
    let (mut inside, mut outside, mut far) = (pin("in"), pin("out"), shown("far", 0.9, 0.9));
    inside.at = Point { x: 0.2, y: 0.2 };
    outside.at = Point { x: 0.8, y: 0.8 };
    // `shared` is an original inside and a preview outside; `swapped` the other way round.
    inside.image = Some(Picture { preview: url("swapped"), full: url("shared") });
    outside.image = Some(Picture { preview: url("shared"), full: url("swapped") });
    inside.video = Some(url("clip"));
    outside.video = Some(url("clip"));
    far.video = Some(url("far-clip"));
    map.pins = vec![inside, outside, far];
    let catalog = inspected(&map, &paths);
    let all = scoped(&catalog, &[]);
    assert_eq!(listed(&all, 0), ["far", "shared", "swapped"]);
    assert_eq!((listed(&all, 1), listed(&all, 2)), (names(&[]), names(&["clip", "far-clip"])));
    let part = scoped(&catalog, &["a"]);
    assert_eq!((listed(&part, 0), listed(&part, 1), listed(&part, 2)), (names(&["swapped"]), names(&["shared"]), names(&["clip"])));
    let result = block_on(part.run(BOTH, Arc::new(registry), Arc::default(), |_| {}));
    assert_eq!((result.total, result.done, asked(&server)), (3, 3, 3));
    assert!(!file(&paths.pictures(), &url("far")).exists() && !file(&paths.videos(), &url("far-clip")).exists());
}

#[test]
fn rescoping_reuses_the_inspection_so_later_cache_changes_wait_for_a_new_one() {
    let (paths, _, _) = served();
    let map = world();
    disk::replace(&file(&paths.pictures(), &url("p1")), &[1; 5]).unwrap();
    let first = inspected(&map, &paths);
    fs::remove_file(file(&paths.pictures(), &url("p1"))).unwrap();
    disk::replace(&file(&paths.pictures(), &url("p3")), &[1; 5]).unwrap();
    let counts = |catalog: &Arc<Catalog>, ids: &[&str]| {
        let plan = scoped(catalog, ids);
        (plan.pictures(), plan.progress(PICTURES).cached)
    };
    assert_eq!(counts(&first, &["a"]), (1, 1));
    assert_eq!(counts(&first, &["b"]), (2, 0));
    assert_eq!(counts(&first, &[]), (3, 1));
    let second = inspected(&map, &paths);
    assert_eq!(counts(&second, &["a"]), (2, 0));
    assert_eq!(counts(&second, &["b"]), (1, 1));
}

#[test]
fn only_videos_downloads_clips_and_no_pictures() {
    let (paths, registry, server) = served();
    let registry = Arc::new(registry);
    let mut map = world();
    map.pins[0].video = Some(url("v1"));
    map.pins[1].video = Some(url("v2"));
    let catalog = inspected(&map, &paths);
    let part = scoped(&catalog, &["b"]);
    assert_eq!((part.total(VIDEOS), part.total(PICTURES), part.videos()), (1, 2, 1));
    let result = block_on(scoped(&catalog, &[]).run(VIDEOS, registry.clone(), Arc::default(), |_| {}));
    assert_eq!((result.total, result.done, result.failed, asked(&server)), (2, 2, 0, 2));
    assert!(!paths.pictures().exists());
    assert!(path(&paths.videos(), &url("v1"), &registry).is_ok());
    let after = scoped(&inspected(&map, &paths), &[]);
    assert_eq!((after.total(VIDEOS), after.progress(VIDEOS).cached), (0, 2));
    assert_eq!((after.total(PICTURES), after.progress(PICTURES).cached), (4, 0));
}

#[test]
fn each_choice_counts_only_its_kind_and_choosing_neither_does_nothing() {
    let (paths, registry, server) = served();
    let mut map = map();
    // `p1` is cached, `p2` is known missing, `p3` is still to fetch; each with a clip.
    for (id, state) in [("p1", Some(5)), ("p2", Some(0)), ("p3", None)] {
        let mut place = shown(id, 0.5, 0.5);
        place.video = Some(url(&format!("{id}-clip")));
        map.pins.push(place);
        let Some(size) = state else { continue };
        for (dir, name) in [(paths.pictures(), id.to_owned()), (paths.videos(), format!("{id}-clip"))] {
            fs::create_dir_all(&dir).unwrap();
            fs::write(file(&dir, &url(&name)), vec![1; size * 40]).unwrap();
        }
    }
    let default = Include::default();
    assert!(default.pictures && !default.videos);
    let catalog = inspected(&map, &paths);
    let all = scoped(&catalog, &[]);
    assert_eq!((all.pictures(), all.videos()), (1, 1));
    for (include, expected) in [(NONE, 0), (PICTURES, 1), (VIDEOS, 1), (BOTH, 2)] {
        let step = all.progress(include);
        assert_eq!((all.total(include), step.total, step.cached, step.unavailable), (expected, expected, expected, expected));
    }
    assert_eq!([PICTURES, VIDEOS, BOTH].map(|include| all.progress(include).estimate), [Some(200), Some(200), Some(400)]);
    let registry = Arc::new(registry);
    let nothing = block_on(scoped(&catalog, &[]).run(NONE, registry.clone(), Arc::default(), |_| {}));
    assert_eq!((nothing.total, nothing.done, nothing.bytes, asked(&server)), (0, 0, 0, 0));
    let clips = block_on(all.run(VIDEOS, registry, Arc::default(), |_| {}));
    assert_eq!((clips.total, clips.done, asked(&server)), (1, 1, 1));
    assert!(!file(&paths.pictures(), &url("p3")).exists() && file(&paths.videos(), &url("p3-clip")).exists());
}

#[test]
fn a_background_refresh_follows_pins_and_region_ids_names_and_shapes() {
    let build = |id: &str, name: &str, high: f64| {
        let mut map = world();
        map.regions = vec![square(id, name, (0., 0.), (high, 0.5))];
        map
    };
    let first = build("a", "Camp", 0.6);
    assert!(same_media(&first, &build("a", "Camp", 0.6)));
    assert!(!same_media(&first, &build("c", "Camp", 0.6)));
    assert!(!same_media(&first, &build("a", "Keep", 0.6)));
    assert!(!same_media(&first, &build("a", "Camp", 0.7)));
    let mut more = build("a", "Camp", 0.6);
    more.regions[0].outlines.push(square("", "", (0.8, 0.8), (1., 1.)).outlines.remove(0));
    assert!(!same_media(&first, &more));
    let mut none = build("a", "Camp", 0.6);
    none.regions.clear();
    assert!(!same_media(&first, &none));
    let mut moved = build("a", "Camp", 0.6);
    moved.pins[3].at.x = 0.1;
    assert!(!same_media(&first, &moved));
}
