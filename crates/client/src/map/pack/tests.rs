use model::{Map, Point};
use serde_json::json;

use super::*;
use crate::{
    map::state::{
        self, CurrentView, GroupDiff, Layers, Link, PackFit, PackInfo, PackShare, PinEdit, Saved, Tally, pack_of,
        tests::{id, pin},
    },
    storage::temp_paths,
};

const PROGRESS: PackShare = PackShare { progress: true, views: false };

fn map() -> Map {
    Map { pins: vec![pin("p1"), pin("p2")], ..state::tests::map() }
}

fn about(name: &str) -> PackInfo {
    PackInfo { name: name.to_owned(), author: "me".to_owned(), ..PackInfo::default() }
}

/// A zip of `files` by name.
fn zip(file: &Path, files: &[(&str, &[u8])]) {
    let mut zip = ZipWriter::new(File::create(file).unwrap());
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn my_map_travels_as_a_pack_with_its_media_and_its_progress_only_when_asked() {
    let (paths, other) = (temp_paths(), temp_paths());
    let (map, at) = (map(), Point { x: 0.25, y: 0.75 });
    let mut saved = Saved::load(&paths, &id("m"), &map);
    let camp = saved.add_category("Camp".to_owned(), 0xFF0000);
    let icon_name = media::keep_icon(&paths.map_media(), b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>").unwrap();
    let unused = media::keep_icon(&paths.map_media(), b"\x89PNG unused").unwrap();
    let icon = saved.add_icon(&icon_name);
    saved.add_icon(&unused);
    let tents = saved.add_group("Tents".to_owned(), Link::Own(camp.to_string()), None, Some(icon));
    let tent = saved.add_pin(at, None, "Tent".to_owned(), Some(Link::Own(tents.to_string())));
    let shot = media::keep(&paths.map_media(), b"\xFF\xD8\xFF shot").unwrap();
    saved.edit_pin(&tent, PinEdit::AddMedia(shot.clone()));
    let loose = saved.add_pin(at, None, "Loose".to_owned(), None);
    let gone = saved.add_pin(at, None, "Gone".to_owned(), None);
    saved.delete_pin(&gone);
    saved.toggle_hidden("p2");
    saved.toggle_found("p1");
    saved.toggle_found_mine(&loose);

    let export = saved.reserve(&id("m"), "Rivers", about("Camps"), PROGRESS);
    assert_eq!((export.counts.categories, export.counts.groups, export.counts.pins, export.counts.hidden), (1, 1, 2, 1));
    assert_eq!(export.media.len(), 2, "the shot and the icon worn, not the other");
    let first = saved.exported().unwrap().clone();
    assert_eq!((first.revision, first.id.len()), (1, 32));
    let export = saved.reserve(&id("m"), "Rivers", about("Camps"), PackShare::default());
    assert_eq!((&saved.exported().unwrap().id, saved.exported().unwrap().revision), (&first.id, 2), "the same pack, one on");
    let file = paths.root().join("camps.impack");
    write(&file, &export, &paths.map_media()).unwrap();
    assert!(size(&export, &paths.map_media()) > 0);
    assert!(!read(&file).unwrap().has_progress(), "no progress unasked");

    let export = saved.reserve(&id("m"), "Rivers", about("Camps"), PROGRESS);
    write(&file, &export, &paths.map_media()).unwrap();
    let offer = read(&file).unwrap();
    assert_eq!((offer.about.revision, offer.about.name.as_str(), offer.title.as_str(), offer.has_progress()), (3, "Camps", "Rivers", true));
    assert_eq!(saved.fit(&offer, &id("m")), PackFit::Own);
    assert_eq!(saved.fit(&offer, &id("n")), PackFit::Elsewhere);

    let mut friend = Saved::load(&other, &id("m"), &map);
    assert_eq!(friend.fit(&offer, &id("m")), PackFit::New);
    install(&offer, &other.map_media(), &other.map_files(&id("m"))).unwrap();
    assert!(other.map_media().join(&shot).is_file() && other.map_media().join(&icon_name).is_file());
    assert!(!other.map_media().join(&unused).exists());
    friend.add_pack(&map, &offer, true).unwrap();
    assert!(friend.found("p1") && !friend.hidden("p2"), "found marks come, the pack's hides stay the pack's");
    friend.flush();
    let back = Saved::load(&other, &id("m"), &map);
    let [pack] = back.packs() else { panic!("one pack, got {}", back.packs().len()) };
    assert_eq!(
        (&pack.about, pack.hidden.iter().map(String::as_str).collect::<Vec<_>>(), pack.updated > 0),
        (&offer.about, vec!["p2"], true)
    );
    assert!(back.found("p1"));

    let preview = saved.export(&id("m"), "Rivers", about("Camps"), PackShare::default());
    assert_eq!(saved.exported().unwrap().revision, 3, "a look at it bumps nothing");
    zip(&file, &[(PACK, &preview.json)]);
    assert_eq!(back.fit(&read(&file).unwrap(), &id("m")), PackFit::Newer(3));
}

#[test]
fn a_pack_is_a_layer_of_its_own_over_the_map() {
    let (paths, other) = (temp_paths(), temp_paths());
    let map = map();
    let mut author = Saved::load(&paths, &id("m"), &map);
    let camp = author.add_category("Camp".to_owned(), 0xFF0000);
    let tents = author.add_group("Tents".to_owned(), Link::Own(camp.to_string()), None, None);
    let tent = author.add_pin(Point { x: 0.25, y: 0.25 }, None, "Tent".to_owned(), Some(Link::Own(tents.to_string())));
    let theirs = author.override_pin(&map, &map.pins[0]);
    author.toggle_hidden("p2");
    author.toggle_found_mine(&tent);
    let file = paths.root().join("camp.impack");
    write(&file, &author.reserve(&id("m"), "Rivers", about("Camp Spots"), PROGRESS), &paths.map_media()).unwrap();
    let offer = read(&file).unwrap();
    let mut friend = Saved::load(&other, &id("m"), &map);
    let own_copy = friend.override_pin(&map, &map.pins[0]);
    install(&offer, &other.map_media(), &other.map_files(&id("m"))).unwrap();
    friend.add_pack(&map, &offer, true).unwrap();

    let pack = offer.about.id.clone();
    let key = |own: &str| format!("{pack}/{own}");
    assert!(friend.pin(&key(&tent)).is_some_and(|pin| friend.found_mine(pin)), "its pins under its keys, found as the author's");
    let layers = Layers::new(&map, &friend);
    let at = layers.at(&Link::Own(key(&tents))).expect("its group, in its category");
    assert!(layers.group(at).id.pack() == Some(pack.as_str()) && !layers.categories[at.0].takes_groups());
    assert!(layers.hides(1) && !friend.hidden("p2"), "the pack hides p2, the friend did not");
    assert_eq!(layers.group((0, 0)).tally.total, 1, "p1 counts once, through the friend's copy on top");
    assert_eq!(layers.packs[pack.as_str()], Tally { total: 2, found: 1 });
    assert_eq!(layers.group((0, 0)).diff, GroupDiff { added: 1, hidden: 1 }, "its copy of p1; p2 it hides, p1 the friend does");
    assert_eq!(layers.pack_hides[pack.as_str()], 1);
    friend.set_original(true);
    assert!(friend.pin(&key(&tent)).is_none() && !friend.hides("p2") && friend.pack_on(&pack), "ORIGINAL: no pack shows, its switch kept");
    friend.set_original(false);
    let changes = friend.pack(&pack).unwrap().changes(&map);
    assert_eq!(changes.categories, [("Camp".to_owned(), 1, 1)]);
    let added: Vec<_> = changes.added.iter().map(|added| (added.pins, added.new)).collect();
    assert_eq!((added, changes.hidden, changes.moved), (vec![(1, false)], vec![1], vec![0]), "p1 stood in for, p2 hidden");

    friend.edit_pin(&own_copy, PinEdit::Group(Some(Link::Own(key(&tents)))));
    assert!(friend.pin(&own_copy).unwrap().group == Some(Link::Map("g".to_owned())), "a pack's group is never My map's");
    friend.show_anyway("p2");
    let shown = Layers::new(&map, &friend);
    assert!(!shown.hides(1) && shown.pack_hides[pack.as_str()] == 0, "shown anyway: the pack hides nothing now");
    friend.toggle_hidden("p2");
    friend.toggle_hidden("p2");
    assert!(friend.hides("p2"), "hidden again, then shown: the pack hides it again");

    let copy = friend.adopt(&map, &layers, &key(&tent)).unwrap();
    let kept = friend.pin(&copy).unwrap();
    assert!(pack_of(&kept.id).is_none() && kept.group.is_none() && kept.color == 0xFF0000 && kept.name == "Tent");
    assert_eq!(friend.adopt(&map, &layers, &key(&theirs)).unwrap(), own_copy, "the friend's own in place of p1 is kept");
    friend.toggle_pack(&pack);
    assert!(friend.pin(&key(&tent)).is_none() && !friend.hides("p2"), "off, all of it goes");
    friend.remove_pack(&other.map_files(&id("m")), &pack).unwrap();
    friend.flush();
    let back = Saved::load(&other, &id("m"), &map);
    assert!(back.packs().is_empty() && back.pin(&copy).is_some() && back.pack_on(&pack));
    assert_eq!(back.fit(&offer, &id("m")), PackFit::New, "taken in again as new");
}

#[test]
fn my_own_export_puts_my_map_back_as_it_was() {
    let paths = temp_paths();
    let (map, at) = (map(), Point { x: 0.5, y: 0.5 });
    let mut saved = Saved::load(&paths, &id("m"), &map);
    let camp = saved.add_category("Camp".to_owned(), 0xFF0000);
    let kept = saved.add_pin(at, None, "Kept".to_owned(), None);
    let edited = saved.add_pin(at, None, "Before".to_owned(), None);
    let dropped = saved.add_pin(at, None, "Dropped".to_owned(), None);
    saved.toggle_hidden("p1");
    saved.toggle_found_mine(&dropped);
    saved.save_view("Kept".to_owned(), false);
    let file = paths.root().join("mine.impack");
    write(&file, &saved.reserve(&id("m"), "Rivers", about("Mine"), PackShare { progress: true, views: true }), &paths.map_media()).unwrap();
    let stamp = saved.pin(&kept).unwrap().updated;

    saved.edit_pin(&edited, PinEdit::Name("After".to_owned()));
    saved.toggle_found_mine(&dropped);
    saved.delete_pin(&dropped);
    saved.delete_category(&camp);
    let later = saved.add_pin(at, None, "Later".to_owned(), None);
    saved.toggle_hidden("p1");
    saved.toggle_hidden("p2");
    saved.delete_view();
    let offer = read(&file).unwrap();
    assert!(saved.fit(&offer, &id("m")).takes());
    saved.restore(&map, &offer, true).unwrap();

    let name = |id: &str| saved.pin(id).map(|pin| pin.name.clone());
    assert_eq!((name(&edited).unwrap(), name(&dropped).unwrap(), name(&later)), ("Before".to_owned(), "Dropped".to_owned(), None));
    assert_eq!(saved.pin(&kept).unwrap().updated, stamp, "unchanged since: its stamp stays");
    assert!(saved.categories().any(|category| category.id == camp), "the category back");
    assert!(saved.hidden("p1") && !saved.hidden("p2"), "hidden as then");
    assert!(saved.pin(&dropped).is_some_and(|pin| saved.found_mine(pin)), "found only added");
    assert_eq!(saved.views().iter().map(|view| view.name.as_str()).collect::<Vec<_>>(), ["Kept"], "the view back");
}

#[test]
fn a_pack_brings_its_authors_views_which_show_while_it_is_on() {
    let (paths, other) = (temp_paths(), temp_paths());
    let map = map();
    let mut author = Saved::load(&paths, &id("m"), &map);
    let camp = author.add_category("Camp".to_owned(), 0xFF0000);
    let tents = author.add_group("Tents".to_owned(), Link::Own(camp.to_string()), None, None);
    let layers = Layers::new(&map, &author);
    author.view_mut().show_only(&[Link::Own(tents.to_string())], &layers);
    author.save_view("Tents only".to_owned(), false);
    let file = paths.root().join("tents.impack");
    let export = author.reserve(&id("m"), "Rivers", about("Tents"), PackShare { progress: false, views: true });
    assert_eq!(export.counts.views, 1);
    write(&file, &export, &paths.map_media()).unwrap();
    let offer = read(&file).unwrap();
    let mut friend = Saved::load(&other, &id("m"), &map);
    install(&offer, &other.map_media(), &other.map_files(&id("m"))).unwrap();
    friend.add_pack(&map, &offer, false).unwrap();

    let pack = offer.about.id.clone();
    let (layers, theirs_group) = (Layers::new(&map, &friend), Link::Own(format!("{pack}/{tents}")));
    friend.apply_pack_view(0, 0);
    assert_eq!(friend.current(&map, &layers, false), CurrentView::Pack { pack: 0, at: 0, changed: false });
    assert!(!friend.view().hides(&theirs_group) && friend.view().hides(&Link::Map("g".to_owned())), "its groups under its keys");
    friend.view_mut().hide(&theirs_group, true);
    assert!(matches!(friend.current(&map, &layers, false), CurrentView::Pack { changed: true, .. }));
    friend.reset_view();
    assert!(friend.views().is_empty() && friend.active_view().is_some_and(|view| view.name == "Tents only"), "never the user's");
    friend.toggle_pack(&pack);
    assert!(friend.active_view().is_none(), "off, its views go");
    friend.toggle_pack(&pack);
    assert!(friend.active_view().is_none(), "on again, its view stays off");
    friend.apply_pack_view(0, 0);
    friend.remove_pack(&other.map_files(&id("m")), &pack).unwrap();
    assert!(friend.view().active.is_none());
}

#[test]
fn an_odd_or_damaged_pack_is_refused() {
    let paths = temp_paths();
    let file = paths.root().join("odd.impack");
    let pin = |id: &str, media: &[&str]| json!({"id": id, "at": [0.5, 0.5], "color": 0, "media": media});
    let pack = |pins: serde_json::Value| {
        json!({"format": 1, "id": "0123456789abcdef0123456789abcdef", "revision": 1, "name": "P", "map": "s:m", "title": "M", "pins": pins})
            .to_string()
    };
    let refused = |files: &[(&str, &[u8])]| {
        zip(&file, files);
        read(&file).is_err()
    };
    assert!(refused(&[(PACK, pack(json!([pin("a", &[]), pin("a", &[])])).as_bytes())]), "an id twice");
    assert!(refused(&[(PACK, pack(json!([pin("a", &["../x.png"])])).as_bytes())]), "a file of an odd name");
    assert!(refused(&[(PACK, pack(json!([])).replace("\"format\":1", "\"format\":2").as_bytes())]), "a newer format");
    assert!(refused(&[("other.json", b"{}")]), "no pack in it");

    let lie = format!("{}.jpg", "0".repeat(64));
    zip(
        &file,
        &[(PACK, pack(json!([pin("a", &[lie.as_str()]), pin("b", &[])])).as_bytes()), (&format!("{MEDIA}{lie}"), b"\xFF\xD8\xFF lie")],
    );
    let offer = read(&file).unwrap();
    let files = paths.map_files(&id("m"));
    assert!(install(&offer, &paths.map_media(), &files).is_err(), "a file not of its name");
    assert!(!files.pack(&offer.about.id).exists() && !paths.map_media().join(&lie).exists());

    zip(&file, &[(PACK, pack(json!([pin("a", &[lie.as_str()])])).as_bytes())]);
    let offer = read(&file).unwrap();
    zip(&file, &[(PACK, pack(json!([])).as_bytes())]);
    assert!(install(&offer, &paths.map_media(), &files).is_err(), "the file changed since it was read");
    zip(&file, &[(PACK, pack(json!([pin("a", &[lie.as_str()])])).as_bytes())]);
    install(&read(&file).unwrap(), &paths.map_media(), &files).unwrap();
    assert!(files.pack(&offer.about.id).is_file(), "a file it names but lacks shows nothing");
}
