use std::sync::Arc;

use model::market::Listed;

use super::world::{Answer, World, listed};
use crate::{
    media,
    plugins::{Address, Readme, between, tests::host::plugin},
};

const README: &str = "https://raw.githubusercontent.com/maria/plugins/HEAD/a/README.md";

fn read(world: &World, address: &Address, listed: &Listed) -> Readme {
    world.plugins.documents(address, listed, None).readme.unwrap()
}

/// A plugin with a page on GitHub, and that page.
fn page() -> (World, Address, Listed, Readme) {
    let world = World::new();
    let one = Listed {
        readme: Some(README.into()),
        changelog: Some("https://one.test/a/CHANGELOG.md".into()),
        ..listed("a", &["1.2.0", "1.1.0", "1.0.0"])
    };
    world.answer(README, Answer::Body("# A\u{202e}\u{7}\n![map](map.png)".into()));
    world.answer("https://one.test/a/CHANGELOG.md", Answer::Body("# Changes\n\n## 1.2.0\nC\n\n## 1.1.0\nB\n\n## 1.0.0\nA\n".into()));
    let address = world.follow("one", vec![one.clone()]);
    let readme = read(&world, &address, &one);
    (world, address, one, readme)
}

#[test]
fn a_page_is_asked_for_once_and_shows_nothing_unseen() {
    let (world, address, one, readme) = page();
    assert_eq!(readme.text, "# A\n![map](map.png)");
    world.asked();
    assert!(world.again().plugins.documents(&address, &one, None).readme.is_some());
    assert!(world.asked().is_empty());
    assert!(world.plugins.documents(&address, &Listed { id: "b".into(), ..one }, None).failed.is_some(), "only what the repository lists");
}

#[test]
fn a_megabyte_readme_is_available_without_reading_any_of_its_pictures() {
    let world = World::new();
    let one = Listed { readme: Some(README.into()), ..listed("a", &["1.0.0"]) };
    let mut body = "![map](map.png)\n\n".repeat(50);
    body.push_str(&"a".repeat((1 << 20) - body.len()));
    world.answer(README, Answer::Body(body));
    let address = world.follow("one", vec![one.clone()]);
    world.asked();
    let readme = read(&world, &address, &one);
    assert_eq!(readme.text.len(), 1 << 20);
    assert_eq!(world.asked(), [README]);
}

#[test]
fn a_repository_read_anew_has_its_texts_anew() {
    let (world, address, one, _) = page();
    world.answer(README, Answer::Body("# New".into()));
    world.offer("one", "one again", vec![one.clone()]);
    world.plugins.check_one(&address);
    assert_eq!(read(&world, &address, &one).text, "# New");
}

#[test]
fn a_changelog_gives_the_versions_between_two() {
    let (world, address, one, _) = page();
    let all = world.plugins.documents(&address, &one, None).changes;
    let missed = between(&all, "1.0.0", "1.2.0");
    assert_eq!((all.len(), missed.iter().map(|one| one.text.trim()).collect::<Vec<_>>()), (3, vec!["C", "B"]));
}

#[test]
fn a_page_shows_pictures_of_its_own_host_and_of_github_only() {
    let (world, _, _, readme) = page();
    let shows = |named: &str| world.plugins.readme_picture(&readme, named);
    let raw = "https://raw.githubusercontent.com/maria/plugins/HEAD/a/map.png";
    assert_eq!(shows("map.png").unwrap(), format!("market://picture/1.2.0/{}", &raw["https://".len()..]));
    assert_eq!(shows("./map.png"), shows("map.png"));
    for good in [
        "https://github.com/maria/plugins/blob/HEAD/a/map.png",
        "https://github.com/user-attachments/assets/1",
        "https://user-images.githubusercontent.com/1/a.png",
    ] {
        assert!(shows(good).is_some(), "{good}");
    }
    assert!(shows("https://github.com/maria/plugins/blob/HEAD/a/map.png").unwrap().contains("/raw/HEAD/"));
    for bad in [
        "https://spy.test/a.png",
        "http://raw.githubusercontent.com/a.png",
        "https://evilgithubusercontent.com/a.png",
        "https://u:p@raw.githubusercontent.com/a.png",
        "//spy.test/a.png",
        "file:///c:/a.png",
        "data:image/png;base64,AA",
        "https://github.com/maria/plugins",
    ] {
        assert_eq!(shows(bad), None, "{bad}");
    }
}

#[test]
fn a_link_of_a_page_opens_only_over_https() {
    let (_, _, _, readme) = page();
    assert_eq!(readme.link("docs/a.md").unwrap(), "https://raw.githubusercontent.com/maria/plugins/HEAD/a/docs/a.md");
    assert!(readme.link("https://a.test/").is_some());
    for bad in ["#part", "javascript:alert(1)", "http://a.test", "file:///c:/", "https://u@a.test"] {
        assert_eq!(readme.link(bad), None, "{bad}");
    }
}

#[test]
fn only_an_address_the_market_made_is_fetched() {
    let (world, _, one, _) = page();
    let cache = world.paths.pictures();
    let made = world.plugins.picture(&one, "https://one.test/a.png").unwrap();
    world.answer("https://one.test/a.png", Answer::Body("png".into()));
    world.asked();
    assert!(media::picture(&cache, "market://picture/1.2.0/one.test/b.png", &world.registry).is_err());
    assert!(media::picture(&cache, "market://file/plugin-a/digest/..\\secret", &world.registry).is_err());
    assert!(world.asked().is_empty());
    for _ in 0..2 {
        assert_eq!(media::picture(&cache, &made, &world.registry).unwrap().unwrap(), b"png");
    }
    assert_eq!(world.asked(), ["https://one.test/a.png"]);
    assert_eq!(world.plugins.picture(&one, "http://one.test/a.png"), None);
}

#[test]
fn an_installed_plugins_page_has_its_own_files_and_no_others() {
    let world = World::new();
    let own = model::Installed { files: ["README.md", "map.png"].map(str::to_owned).to_vec(), ..plugin("plugin-a") };
    let address = world.follow("one", vec![]);
    let docs = world.plugins.documents(&address, &listed("a", &["1.0.0"]), Some(&own));
    assert!(docs.failed.is_some() && docs.changes.is_empty());
    let readme = docs.readme.unwrap();
    assert_eq!(readme.text, "README.md", "the store gave it");
    let shown = world.plugins.readme_picture(&readme, "./map.png").unwrap();
    assert_eq!(shown, world.plugins.own_picture(&own, "map.png"));
    assert_eq!(media::picture(&world.paths.pictures(), &shown, &world.registry).unwrap().unwrap(), b"map.png");
    for other in ["../map.png", "other.png", "https://raw.githubusercontent.com/a.png"] {
        assert_eq!(world.plugins.readme_picture(&readme, other), None);
    }
    assert!(Arc::strong_count(&world.plugins) == 1);
}
