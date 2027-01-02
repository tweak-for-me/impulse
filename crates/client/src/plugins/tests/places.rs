use std::{fs, sync::Arc};

use model::{extensions::Slot, market::Part};

use super::host::{Fake, id, part, plugin};
use crate::{
    plugins::Plugins,
    storage::{Paths, temp_paths},
};

/// Two plugins with parts of several places, both running.
fn two(paths: &Paths) -> Plugins {
    let host = Fake::with(&[]);
    for (name, parts) in [
        ("plugin-a", [part(Slot::Dock, "radar"), part(Slot::Home, "home"), part(Slot::Panel, "notes")]),
        ("plugin-b", [part(Slot::Dock, "timer"), part(Slot::Info, "wiki"), part(Slot::Panel, "friends")]),
    ] {
        host.installed.lock().push(model::Installed { parts: parts.into(), ..plugin(name) });
    }
    let plugins = Plugins::new(host, Arc::default(), paths);
    plugins.load_layout();
    plugins.start(|_| {});
    plugins.refresh();
    plugins
}

fn ids(plugins: &Plugins, slot: Slot, own: &[&str]) -> Vec<String> {
    plugins.place(slot, own).into_iter().map(|placed| placed.id).collect()
}

#[test]
fn a_place_has_impulses_own_first_and_then_the_users_order() {
    let paths = temp_paths();
    let plugins = two(&paths);
    let own = ["mods", "session"];
    assert_eq!(ids(&plugins, Slot::Dock, &own), ["mods", "session", "plugin-a/radar", "plugin-b/timer"]);
    let order = ["plugin-b/timer", "mods", "plugin-a/radar", "session"].map(str::to_owned);
    plugins.reorder(Slot::Dock, order.to_vec()).unwrap();
    assert_eq!(ids(&two(&paths), Slot::Dock, &own), order);
    assert_eq!(ids(&plugins, Slot::Panel, &[]), ["plugin-a/notes", "plugin-b/wiki", "plugin-b/friends"], "another place keeps its own");
    let mut rows = ["session", "new", "mods", "plugin-b/timer"];
    plugins.arrange(Slot::Dock, &mut rows, |row| row);
    assert_eq!(rows, ["plugin-b/timer", "mods", "session", "new"]);
}

#[test]
fn a_part_switched_off_keeps_its_row_and_one_that_was_away_its_place() {
    let paths = temp_paths();
    let plugins = two(&paths);
    plugins.reorder(Slot::Dock, ["plugin-b/timer", "mods", "plugin-a/radar"].map(str::to_owned).to_vec()).unwrap();
    plugins.choose(&id("plugin-a"), Slot::Dock, "radar", false).unwrap();
    let on: Vec<_> = plugins.place(Slot::Dock, &["mods"]).into_iter().map(|placed| placed.on).collect();
    assert_eq!(on, [true, true, false]);
    plugins.set_enabled(&id("plugin-b"), false).unwrap();
    assert_eq!(ids(&plugins, Slot::Dock, &["mods"]), ["mods", "plugin-a/radar"]);
    plugins.reorder(Slot::Dock, ["plugin-a/radar", "mods"].map(str::to_owned).to_vec()).unwrap();
    plugins.set_enabled(&id("plugin-b"), true).unwrap();
    assert_eq!(ids(&plugins, Slot::Dock, &["mods"]), ["plugin-a/radar", "mods", "plugin-b/timer"]);
}

#[test]
fn one_part_takes_a_whole_place_and_gives_it_back() {
    let paths = temp_paths();
    let plugins = two(&paths);
    let on = || plugins.place(Slot::Home, &["library"]).into_iter().map(|placed| placed.on).collect::<Vec<_>>();
    assert_eq!(on(), [true, false]);
    plugins.choose(&id("plugin-a"), Slot::Home, "home", true).unwrap();
    assert_eq!(on(), [false, true]);
    plugins.choose_own(Slot::Home).unwrap();
    assert_eq!(on(), [true, false]);
}

#[test]
fn replacements_are_explicit_and_survive_missing_plugins() {
    let paths = temp_paths();
    let make = || {
        let plugins = Plugins::new(Fake::with(&[]), Arc::default(), &paths);
        plugins.load_layout();
        plugins
    };
    let (a, b) = (id("plugin-a"), id("plugin-b"));
    let plugins = make();
    assert!(!plugins.chosen(&a, Slot::Home, "surface") && plugins.chosen(&a, Slot::Dock, "surface"));
    plugins.choose(&a, Slot::Home, "surface", true).unwrap();
    plugins.choose(&b, Slot::Home, "surface", false).unwrap();
    assert!(make().chosen(&a, Slot::Home, "surface"));
    plugins.choose(&b, Slot::Home, "surface", true).unwrap();
    assert!(make().chosen(&b, Slot::Home, "surface") && !make().chosen(&a, Slot::Home, "surface"));
}

#[test]
fn a_removed_plugin_gives_up_the_place_it_took_and_is_new_again() {
    let paths = temp_paths();
    let plugins = Plugins::new(Fake::with(&["plugin-a"]), Arc::default(), &paths);
    let (gone, near) = (id("plugin-a"), id("plugin-ab"));
    plugins.choose(&gone, Slot::Home, "surface", true).unwrap();
    plugins.choose(&near, Slot::Session, "surface", true).unwrap();
    plugins.note_shown(&gone, "surface");
    assert!(plugins.was_shown(&gone, "surface") && !plugins.was_shown(&near, "surface"));
    plugins.remove(&gone, true).unwrap();
    assert!(!plugins.chosen(&gone, Slot::Home, "surface") && !plugins.was_shown(&gone, "surface"), "installed again it asks anew");
    assert!(plugins.chosen(&near, Slot::Session, "surface"));
}

#[test]
fn the_one_order_of_an_older_build_becomes_each_places() {
    let paths = temp_paths();
    fs::write(
        paths.plugin_layout(),
        r#"{"version":2,"hidden":["plugin-a/notes"],"selected":{"home":"plugin-a/home"},"order":["plugin-b/timer","plugin-b/friends"]}"#,
    )
    .unwrap();
    let plugins = two(&paths);
    let parts = |slot| plugins.place(slot, &[]).into_iter().filter(|placed| placed.on).map(|placed| placed.id).collect::<Vec<_>>();
    assert_eq!(parts(Slot::Dock), ["plugin-b/timer", "plugin-a/radar"]);
    assert_eq!(parts(Slot::Panel), ["plugin-b/friends", "plugin-b/wiki"]);
    assert_eq!(parts(Slot::Home), ["plugin-a/home"]);
    plugins.reorder(Slot::Dock, ["plugin-a/radar", "plugin-b/timer"].map(str::to_owned).to_vec()).unwrap();
    let kept = fs::read_to_string(paths.plugin_layout()).unwrap();
    assert!(!kept.contains("\"order\""), "{kept}");
    assert_eq!(ids(&two(&paths), Slot::Panel, &[])[0], "plugin-b/friends", "the others keep theirs");
}

#[test]
fn a_titles_part_is_found_by_its_place() {
    let paths = temp_paths();
    let rows = two(&paths).place(Slot::Info, &[]);
    let parts: Vec<&Part> = rows.iter().filter_map(|placed| placed.part.as_ref().map(|(_, part)| part)).collect();
    assert_eq!(parts.len(), 3, "results stand among the panels");
}
