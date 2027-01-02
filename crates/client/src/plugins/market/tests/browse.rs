use model::{
    extensions::Slot,
    market::{Day, Kind, Listed, Part, Place, System, Withdrawn},
};

use super::world::{World, listed, version};
use crate::plugins::{
    Search, Standing,
    tests::host::{id, part},
};

fn names(world: &World, search: &Search) -> Vec<String> {
    let catalog = world.plugins.catalog();
    catalog.search(search).rows.iter().map(|&at| catalog.entries()[at].listed().name.clone()).collect()
}

#[test]
fn a_plugin_of_two_repositories_is_one_entry_from_the_one_it_is_installed_from() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["2.0.0"])]);
    let two = world.follow("two", vec![listed("a", &["1.5.0"])]);
    let catalog = world.plugins.catalog();
    assert_eq!((catalog.entries().len(), catalog.repositories), (1, 2));
    assert_eq!((catalog.entries()[0].from(), catalog.entries()[0].elsewhere[0].address.clone()), (&one, two.clone()));
    world.have("a", "1.0.0", &two);
    world.overview();
    let catalog = world.plugins.catalog();
    let entry = catalog.find(&id("plugin-a")).unwrap();
    assert_eq!((entry.from(), &entry.standing), (&two, &Standing::Update(version("1.5.0"))));
    assert_eq!((entry.elsewhere[0].repository.as_str(), &entry.elsewhere[0].version), ("one", &version("2.0.0")));
}

#[test]
fn one_from_a_file_gets_no_update_from_a_repository_with_its_id() {
    let world = World::new();
    world.follow("one", vec![listed("a", &["2.0.0"])]);
    world.host.installed.lock().push(crate::plugins::tests::host::plugin("plugin-a"));
    assert!(world.row("a", |row| row.update.is_none() && row.from.is_none() && row.elsewhere.len() == 1));
    assert_eq!(world.plugins.catalog().entries()[0].standing, Standing::Installed);
}

#[test]
fn every_way_a_plugin_stands_is_told() {
    let world = World::new();
    let mut newer = listed("newer", &["3.0.0", "2.0.0"]);
    newer.releases[0].needs.impulse = Some(version("2.5.0"));
    let mut never = listed("never", &["1.0.0"]);
    never.releases[0].needs.impulse = Some(version("9.0.0"));
    let mut linux = listed("linux", &["1.0.0"]);
    linux.releases[0].needs.systems = vec![System::Linux];
    let reason = Withdrawn { reason: "It broke saves".into(), date: None };
    let mut gone = listed("gone", &["1.0.0"]);
    gone.releases[0].withdrawn = Some(reason.clone());
    let mut back = listed("back", &["2.0.0", "1.0.0"]);
    back.releases[0].withdrawn = Some(reason.clone());
    let beta = listed("beta", &["2.0.0-beta.1", "1.0.0"]);
    let plain = ["new", "here", "off"].map(|name| listed(name, &["1.0.0"]));
    let one = world.follow("one", [newer, never, linux, gone, back, beta, listed("update", &["1.1.0"])].into_iter().chain(plain).collect());
    for (name, number) in [("here", "1.0.0"), ("off", "1.0.0"), ("update", "1.0.0"), ("back", "1.0.0"), ("beta", "1.0.0")] {
        world.have(name, number, &one);
    }
    world.plugins.set_enabled(&id("plugin-off"), false).unwrap();
    world.overview();
    let catalog = world.plugins.catalog();
    let of = |name: &str| catalog.entries().iter().find(|entry| entry.listed().id == name).unwrap();
    for (name, standing, works) in [
        ("new", Standing::New, true),
        ("here", Standing::Installed, true),
        ("off", Standing::Off, true),
        ("update", Standing::Update(version("1.1.0")), true),
        ("back", Standing::Installed, true),
        ("beta", Standing::Installed, true),
        ("newer", Standing::NeedsNewer { needs: version("2.5.0"), older: Some(version("2.0.0")) }, true),
        ("never", Standing::NeedsNewer { needs: version("9.0.0"), older: None }, false),
        ("linux", Standing::NotHere(vec![System::Linux]), false),
        ("gone", Standing::Withdrawn(reason), false),
    ] {
        assert_eq!((&of(name).standing, of(name).works), (&standing, works), "{name}");
    }
}

#[test]
fn works_here_keeps_a_withdrawn_install_visible_but_does_not_offer_it_to_others() {
    let world = World::new();
    let mut item = listed("gone", &["1.0.0"]);
    item.releases[0].withdrawn = Some(Withdrawn { reason: "No longer supported".into(), date: None });
    let repo = world.follow("one", vec![item]);
    let search = Search { works: true, ..Search::default() };
    assert!(names(&world, &search).is_empty());
    world.have("gone", "1.0.0", &repo);
    world.plugins.set_enabled(&id("plugin-gone"), false).unwrap();
    world.overview();
    assert_eq!(names(&world, &search), ["gone"]);
    assert!(matches!(world.plugins.catalog().entries()[0].standing, Standing::Withdrawn(_)));
}

#[test]
fn a_search_reads_names_authors_and_descriptions_and_counts_the_kinds_beside_its_own() {
    let world = World::new();
    let named = |name: &str| Listed { name: name.into(), ..listed(&name.to_lowercase(), &["1.0.0"]) };
    let mut theme = named("Snow");
    theme.releases[0].adds = vec![Part { place: Place::Look, ..part(Slot::Dock, "snow") }];
    theme.about.author = Some("Maria Ek".into());
    let mut dock = named("Radar");
    dock.releases[0].adds = vec![part(Slot::Dock, "radar"), part(Slot::Command, "find")];
    dock.about.description = Some("Shows SNOW on the map".into());
    let one = world.follow("one", vec![theme, dock]);
    world.follow("two", vec![named("Atlas")]);
    let search = |text: &str| Search { text: text.into(), ..Search::default() };
    assert_eq!(names(&world, &search("")), ["Atlas", "Radar", "Snow"]);
    assert_eq!(names(&world, &search(" snow ")), ["Radar", "Snow"]);
    assert_eq!(names(&world, &search("ek snow")), ["Snow"], "each word, in any place");
    assert_eq!(names(&world, &Search { repository: Some(one), ..Search::default() }), ["Radar", "Snow"]);
    let found = world.plugins.catalog().search(&Search { kind: Some(Kind::Themes), ..search("snow") });
    let count = |kind| found.kinds[Kind::ALL.iter().position(|at| *at == kind).unwrap()];
    assert_eq!((found.rows.len(), found.every), (1, 2));
    assert_eq!([Kind::Themes, Kind::Interface, Kind::Tools, Kind::Maps].map(count), [1, 1, 1, 0]);
}

#[test]
fn the_newest_are_first_and_one_without_a_date_last() {
    let world = World::new();
    let dated = |name: &str, day: Option<u8>| {
        let mut one = listed(name, &["1.0.0"]);
        one.releases[0].date = day.map(|day| Day { year: 2026, month: 12, day });
        one
    };
    world.follow("one", vec![dated("a", Some(1)), dated("b", None), dated("c", Some(9))]);
    assert_eq!(names(&world, &Search { newest: true, ..Search::default() }), ["c", "a", "b"]);
}

#[test]
fn the_page_is_about_the_version_that_runs_here() {
    let world = World::new();
    let mut one = listed("a", &["3.0.0", "2.0.0"]);
    one.releases[0].needs.impulse = Some(version("9.0.0"));
    world.follow("one", vec![one]);
    let catalog = world.plugins.catalog();
    assert_eq!(catalog.entries()[0].release(world.plugins.here()).version, version("2.0.0"));
}

#[test]
fn thousands_of_entries_keep_the_filtered_total_and_stable_ids_in_both_orders() {
    let world = World::new();
    let plugins = (0..5000).rev().map(|n| listed(&format!("entry-{n:04}"), &["1.0.0"])).collect();
    let repo = world.follow("many", plugins);
    world.have("entry-4938", "0.9.0", &repo);
    world.have("entry-0000", "1.0.0", &repo);
    let overview = world.overview();
    assert!(overview.row(&id("plugin-entry-4938")).unwrap().update.is_some());
    assert!(overview.row(&id("plugin-entry-0000")).unwrap().update.is_none());
    let catalog = world.plugins.catalog();
    for newest in [false, true] {
        let result = catalog.search(&Search { text: "entry-49".into(), newest, ..Default::default() });
        assert_eq!((result.total, result.rows.len(), result.every), (5000, 100, 100));
        assert_eq!(catalog.entries()[result.rows[38]].id, id("plugin-entry-4938"));
    }
}
