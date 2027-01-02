use model::market::{Kind, System};
use serde_json::json;

use super::*;

const AT: &str = "https://raw.githubusercontent.com/bonfire/plugins/HEAD/index.json";

fn release(version: &str) -> Value {
    json!({"version": version, "package": format!("finder-{version}.zip"), "size": 41_984, "sha256": "AB".repeat(32)})
}

fn finder() -> Value {
    json!({
        "id": "finder", "name": "Table Finder", "author": "tweak-for-me", "author_url": "https://github.com/tweak-for-me",
        "description": "Finds tables", "icon": "finder/icon.png", "license": "MIT", "readme": "finder/README.md",
        "screenshots": ["https://cdn.example/1.png"],
        "releases": [release("1.2.0"), {
            "version": "1.10.0", "date": "2026-12-28", "package": "https://cdn.example/finder.zip", "size": 7, "sha256": "0".repeat(64),
            "impulse": "0.19", "systems": ["windows", "plan9"],
            "adds": [{"id": "search", "slot": "tables", "title": "A search for tables"}],
            "access": {"hosts": ["api.github.com"], "permissions": ["later.grant"]},
            "withdrawn": {"reason": "It deletes saves", "date": "2026-12-30"}
        }]
    })
}

fn index(plugins: &[Value]) -> Reading {
    let text = serde_json::to_string_pretty(&json!({"index": 1, "name": "Bonfire", "plugins": plugins})).unwrap();
    read(text.as_bytes(), AT).unwrap()
}

#[test]
fn an_entry_is_read_whole_with_its_urls_against_the_index_and_its_newest_release_first() {
    let Reading { index, skipped } = index(&[finder()]);
    assert_eq!(skipped, []);
    let finder = &index.plugins[0];
    assert_eq!(finder.about.icon.as_deref(), Some("https://raw.githubusercontent.com/bonfire/plugins/HEAD/finder/icon.png"));
    let [newest, older] = &finder.releases[..] else { panic!("two releases") };
    assert_eq!((newest.version.to_string(), older.version.to_string()), ("1.10.0".into(), "1.2.0".into()));
    assert_eq!(newest.needs.impulse, Some(Version::new(0, 19, 0)));
    assert_eq!(newest.needs.systems, [System::Windows, System::Other]);
    assert_eq!((&newest.adds[0].place, Kind::of(&newest.adds)), (&Place::Slot(Slot::Tables), vec![Kind::Tables]));
    let archive = older.package.as_ref().unwrap();
    assert_eq!(archive.url, "https://raw.githubusercontent.com/bonfire/plugins/HEAD/finder-1.2.0.zip");
    assert_eq!(archive.sha256, "ab".repeat(32));
}

#[test]
fn only_an_explicitly_hostless_tables_listing_is_a_pack_by_default() {
    let mut entry = finder();
    entry["name"] = json!("Practice tables");
    let latest = &mut entry["releases"][1];
    latest["adds"][0] = json!({"id":"pack", "slot":"tables", "title":"1 tables"});
    latest["access"] = json!({"hosts":[]});
    let listed = index(&[entry.clone()]);
    let part = &listed.index.plugins[0].releases[0].adds[0];
    assert_eq!(part.place, Place::TablePack);
    assert_eq!(part.title, "Practice tables");
    for access in [json!(null), json!({}), json!({"hosts":["example.org"]})] {
        entry["releases"][1]["access"] = access;
        let listed = index(&[entry.clone()]);
        assert!(listed.index.plugins[0].releases[0].adds[0].listens());
    }
}

#[test]
fn the_authors_guide_shows_an_index_that_is_read_whole() {
    let guide = include_str!("../../../../plugins/INDEX.md");
    let example = guide.split("```json").nth(1).and_then(|rest| rest.split("```").next()).unwrap();
    let Reading { index, skipped } = read(example.as_bytes(), AT).unwrap();
    assert_eq!(skipped, []);
    let timer = &index.plugins[0];
    assert!(timer.releases.len() == 2 && timer.releases[1].withdrawn.is_some() && timer.looks[0].changes.colors);
}

#[test]
fn a_bad_entry_is_skipped_with_its_line_and_the_rest_stays() {
    type Breaks = (&'static str, fn(&mut Value));
    let broken: [Breaks; 12] = [
        ("id", |json| json["id"] = json!("plugin one")),
        ("name: has a character that cannot be seen", |json| json["name"] = json!("exe\u{202e}gpj")),
        ("name: is missing", |json| drop(json.as_object_mut().unwrap().remove("name"))),
        ("author: invalid type: integer `3`, expected a string", |json| json["author"] = json!(3)),
        ("description: has a character that cannot be seen", |json| json["description"] = json!("a\u{7}")),
        ("icon: is not an https address", |json| json["icon"] = json!("http://a.example/icon.png")),
        ("icon: is not an https address", |json| json["icon"] = json!("data:image/png;base64,AA")),
        ("source: is not an https address", |json| json["source"] = json!("file:///c:/windows")),
        ("readme: has a name or a password in it", |json| json["readme"] = json!("https://me:pw@a.example/r.md")),
        ("screenshots: more than 12", |json| json["screenshots"] = json!(vec!["a.png"; 13])),
        ("no release that can be read", |json| json["releases"] = json!([])),
        ("the id is listed twice", |json| json["id"] = json!("other")),
    ];
    for (why, breaks) in broken {
        let mut entry = finder();
        breaks(&mut entry);
        let mut other = finder();
        other["id"] = json!("other");
        let Reading { index, skipped } = index(&[other, entry]);
        assert_eq!(index.plugins.len(), 1, "{why}");
        assert!(skipped[0].why.starts_with(why), "{why}: {skipped:?}");
        assert!(skipped[0].line > 20, "{skipped:?}");
    }
}

#[test]
fn a_bad_release_is_skipped_alone() {
    type Breaks = (&'static str, fn(&mut Value));
    let broken: [Breaks; 10] = [
        ("version", |json| json["version"] = json!("1.3")),
        ("date", |json| json["date"] = json!("yesterday")),
        ("package", |json| json["package"] = json!("http://cdn.example/a.zip")),
        ("package", |json| drop(json.as_object_mut().unwrap().remove("package"))),
        ("size", |json| json["size"] = json!(PACKAGE + 1)),
        ("size", |json| json["size"] = json!(-1)),
        ("sha256", |json| json["sha256"] = json!("abc")),
        ("access", |json| json["access"] = json!({"hosts": ["*"]})),
        ("access", |json| json["access"] = json!({"permissions": ["Reads\u{202e} nothing"]})),
        ("withdrawn.reason", |json| json["withdrawn"] = json!({"reason": "a\nb"})),
    ];
    for (field, breaks) in broken {
        let mut bad = release("1.3.0");
        breaks(&mut bad);
        let mut entry = finder();
        entry["releases"].as_array_mut().unwrap().push(bad);
        let Reading { index, skipped } = index(&[entry]);
        assert_eq!(index.plugins[0].releases.len(), 2, "{field}");
        assert!(skipped[0].entry.starts_with("finder ") && skipped[0].why.starts_with(&format!("releases.2.{field}")), "{skipped:?}");
    }
}

#[test]
fn a_reason_tells_the_line_of_the_field() {
    let text = "{\"index\": 1, \"name\": \"B\", \"plugins\": [\n{\"id\": \"a\",\n\"name\": \"A\",\n\"license\": [],\n\"releases\": []}]}";
    let skipped = read(text.as_bytes(), AT).unwrap().skipped;
    assert_eq!((skipped[0].entry.as_str(), skipped[0].line), ("a", 4));
}

#[test]
fn what_is_not_an_index_is_refused_and_a_later_format_is_told_apart() {
    let kind = |text: &str| read(text.as_bytes(), AT).unwrap_err().kind;
    for bad in ["", "[]", "{}", "{\"index\": 1}", "<html>", "{\"index\": 1, \"name\": \"a\\u0007\"}"] {
        assert_eq!(kind(bad), FailureKind::Refused, "{bad}");
    }
    assert_eq!(kind(r#"{"index": 2, "plugins": {}}"#), FailureKind::Unsupported);
}

#[test]
fn ten_thousand_bad_entries_tell_a_hundred_reasons() {
    let plugins = vec![json!({"id": "a"}); 10_000];
    let Reading { index, skipped } = index(&plugins);
    assert_eq!((index.plugins.len(), skipped.len(), skipped[TOLD].entry.as_str()), (0, TOLD + 1, "9900 more"));
}

#[test]
fn a_lone_manifest_is_listed_as_an_index_would() {
    let manifest = json!({
        "id": "night", "name": "Night", "api": sdk::API, "version": "1.2", "locales": ["en"], "author": "Ilse", "icon": "icon.png",
        "looks": [{"id": "lagoon", "title": "Lagoon", "picture": "assets/lagoon.webp", "patch": {"accent": "#45C8DA"}}]
    });
    let at = "https://raw.githubusercontent.com/ilse/night/HEAD/manifest.json";
    let night = alone(&serde_json::to_vec(&manifest).unwrap(), at).unwrap();
    assert_eq!(night.looks[0].id, "lagoon");
    assert_eq!(night.looks[0].picture.as_deref(), Some("https://raw.githubusercontent.com/ilse/night/HEAD/assets/lagoon.webp"));
    assert_eq!((&night.releases[0].version, Kind::of(&night.releases[0].adds)), (&Version::new(1, 2, 0), vec![Kind::Themes]));
}

#[test]
fn a_listing_describes_a_moving_stage_and_its_faces_without_opening_a_package() {
    let mut row = finder();
    row["looks"] = json!([{"id":"night", "title":"Night", "background":"assets/night.webp", "layers":[
        {"at":"behind", "shader":"assets/water.wgsl"}, {"at":"panel", "shader":"assets/edge.wgsl", "numbers":["speed"]}
    ]}]);
    let Reading { index, skipped } = index(&[row]);
    assert_eq!(skipped, []);
    let look = &index.plugins[0].looks[0];
    assert!(look.changes.background && look.changes.effects == ["behind", "panel"]);
    assert_eq!(look.patch["stage"], "image");
}

#[test]
fn an_answer_with_no_list_or_a_wrong_one_is_no_empty_repository_and_is_not_quoted_whole() {
    for plugins in [json!(null), json!({}), json!("x")] {
        assert!(read(&serde_json::to_vec(&json!({"index": 1, "name": "Bonfire", "plugins": plugins})).unwrap(), AT).is_err());
    }
    assert!(read(br#"{"index": 1, "name": "Bonfire"}"#, AT).is_err());
    let long = json!({"index": "x".repeat(1 << 20), "name": "Bonfire", "plugins": []});
    assert!(read(&serde_json::to_vec(&long).unwrap(), AT).unwrap_err().detail.len() <= 400);
}
