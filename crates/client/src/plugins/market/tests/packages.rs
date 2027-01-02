use std::{sync::Arc, time::Duration};

use futures::StreamExt;
use model::{
    FailureKind, Mistake, PluginHost, PluginOrigin,
    market::{System, Withdrawn},
};

use parking_lot::Mutex;

use super::world::{Answer, World, hosts, listed, package, version};
use crate::{
    plugins::{Look, Problem, Step, UpdateStep, tests::host::id},
    storage::temp_paths,
};

/// One plugin `a` listed at `one`, its package there.
fn offered() -> (World, crate::plugins::Address) {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.1.0", "1.0.0"])]);
    world.pack("a", "1.1.0", |_| {});
    world.pack("a", "1.0.0", |_| {});
    (world, one)
}

#[test]
fn a_release_waits_for_approval_and_is_installed_with_where_it_came_from() {
    let (world, one) = offered();
    let steps = world.plugins.download(one.clone(), id("plugin-a"), None);
    let steps = futures::executor::block_on(steps.collect::<Vec<_>>());
    assert!(matches!(steps[0], Step::Downloading { done: 4, total: Some(7) }), "{steps:?}");
    let Some(Step::Ready(package)) = steps.into_iter().last() else { panic!() };
    assert!(world.versions().is_empty() && world.brought() == 1);
    world.plugins.install_package(&package).unwrap();
    assert_eq!(world.versions(), [("plugin-a".into(), "1.1.0".into())]);
    assert_eq!(world.host.installed.lock()[0].origin, PluginOrigin::Repository { address: one.url().into() });
    drop(package);
    assert_eq!(world.brought(), 0);
}

#[test]
fn an_older_version_can_be_installed_over_a_newer_one() {
    let (world, one) = offered();
    for number in ["1.1.0", "1.0.0"] {
        let package = world.bring(&one, "a", Some(number)).unwrap();
        world.plugins.install_package(&package).unwrap();
    }
    assert_eq!(world.versions(), [("plugin-a".into(), "1.0.0".into())]);
}

#[test]
fn following_another_repository_keeps_the_plugin_and_changes_where_it_is_from() {
    let (world, one) = offered();
    world.have("a", "1.0.0", &super::world::at("two"));
    world.host.installed.lock()[0].settings = vec![];
    let package = world.bring(&one, "a", None).unwrap();
    assert!(package.approval.replaces.is_some());
    world.plugins.install_package(&package).unwrap();
    assert!(world.row("a", |row| row.from.as_ref().unwrap().address == one));
    assert_eq!(world.versions().len(), 1);
}

#[test]
fn every_failure_of_a_download_is_its_own_and_leaves_nothing() {
    let (world, one) = offered();
    let url = package("a", "1.1.0");
    let fail = |answer: Answer| {
        world.answer(&url, answer);
        world.bring(&one, "a", None).unwrap_err()
    };
    assert!(matches!(fail(Answer::Silent), Problem::Offline { host } if host == "files.test"));
    assert!(matches!(fail(Answer::Status(500)), Problem::Server { status: 500, .. }));
    assert!(matches!(fail(Answer::Cut("a 1.1.0".into(), 4)), Problem::Broken { done: 4, total: Some(7), .. }));
    assert!(matches!(fail(Answer::Body("a 1.1.9".into())), Problem::Differs { .. }), "other bytes of the same size");
    assert!(matches!(fail(Answer::Body("a 1".into())), Problem::Differs { .. }), "fewer");
    world.net.answers.lock().remove(&url);
    assert!(matches!(world.bring(&one, "a", None), Err(Problem::Missing { host }) if host == "files.test"));
    assert_eq!(world.brought(), 0);
}

#[test]
fn a_package_bigger_than_its_listing_stops_at_that_size() {
    let (world, one) = offered();
    world.answer(&package("a", "1.1.0"), Answer::Body("a 1.1.0 and far more".into()));
    assert!(matches!(world.bring(&one, "a", None), Err(Problem::Differs { .. })));
}

#[test]
fn a_package_that_is_not_what_was_listed_is_refused() {
    let (world, one) = offered();
    world.pack("a", "1.1.0", |approval| approval.id = id("plugin-b"));
    assert!(matches!(world.bring(&one, "a", None), Err(Problem::Other(failure)) if failure.kind == FailureKind::Refused));
    world.pack("a", "1.1.0", |approval| approval.version = "1.0.0".into());
    assert!(matches!(world.bring(&one, "a", None), Err(Problem::Differs { .. })), "another version");
    world.host.picks.lock().remove("a 1.1.0");
    assert!(matches!(world.bring(&one, "a", None), Err(Problem::Refused(refusal)) if refusal.mistakes == [] as [Mistake; 0]));
    assert_eq!(world.brought(), 0);
}

#[test]
fn what_does_not_run_here_says_what_it_needs_before_anything_is_downloaded() {
    let world = World::new();
    let mut newer = listed("newer", &["2.0.0", "1.0.0"]);
    newer.releases[0].needs.impulse = Some(version("3.0.0"));
    let mut linux = listed("linux", &["1.0.0"]);
    linux.releases[0].needs.systems = vec![System::Linux];
    let mut gone = listed("gone", &["1.0.0"]);
    gone.releases[0].withdrawn = Some(Withdrawn { reason: "no".into(), date: None });
    let one = world.follow("one", vec![newer, linux, gone]);
    world.asked();
    let Err(Problem::NeedsNewer { needs, older }) = world.bring(&one, "newer", Some("2.0.0")) else { panic!() };
    assert_eq!((needs, older), (version("3.0.0"), Some(version("1.0.0"))));
    assert!(matches!(world.bring(&one, "linux", None), Err(Problem::NotHere { .. })));
    assert!(matches!(world.bring(&one, "gone", None), Err(Problem::Withdrawn(_))));
    assert!(world.asked().is_empty());
}

#[test]
fn a_package_that_needs_more_than_its_index_said_is_refused_too() {
    let (world, one) = offered();
    world.pack("a", "1.1.0", |approval| approval.needs.impulse = Some(version("9.0.0")));
    assert!(matches!(world.bring(&one, "a", None), Err(Problem::NeedsNewer { .. })));
}

#[test]
fn dropping_a_download_stops_it() {
    let (world, one) = offered();
    drop(world.plugins.download(one, id("plugin-a"), None));
    // The worker ends by itself; whatever it brought goes with it.
    let waited = std::time::Instant::now();
    while world.brought() > 0 || std::sync::Arc::strong_count(&world.plugins) > 1 {
        assert!(waited.elapsed().as_secs() < 10);
        std::thread::yield_now();
    }
}

#[test]
fn what_a_crash_left_is_swept_at_the_next_start() {
    let paths = temp_paths();
    let dir = paths.plugin_cache().join("market");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("0011.zip"), "left").unwrap();
    let world = World::over(paths.into(), Default::default(), Default::default());
    assert_eq!(world.brought(), 0);
}

fn update(world: &World, names: &[&str]) -> Vec<(String, String)> {
    let ids = names.iter().map(|name| id(&format!("plugin-{name}"))).collect();
    world.overview();
    let steps = futures::executor::block_on(world.plugins.update(ids).collect::<Vec<_>>());
    let told = steps.into_iter().filter(|(_, step)| !matches!(step, UpdateStep::Downloading { .. } | UpdateStep::Waiting));
    told.map(|(id, step)| (id.as_str().trim_start_matches("plugin-").to_owned(), format!("{step:?}"))).collect()
}

#[test]
fn update_all_takes_those_that_ask_for_nothing_new_by_their_own_package() {
    let world = World::new();
    let mut asks = listed("asks", &["1.1.0"]);
    asks.releases[0].access = hosts(&["new.test"]);
    let one = world.follow("one", vec![listed("calm", &["1.1.0"]), asks, listed("liar", &["1.1.0"]), listed("broken", &["1.1.0"])]);
    for name in ["calm", "asks", "liar", "broken"] {
        world.have(name, "1.0.0", &one);
    }
    world.pack("calm", "1.1.0", |_| {});
    world.pack("liar", "1.1.0", |approval| approval.access = hosts(&["new.test"]));
    let told = update(&world, &["calm", "asks", "liar", "broken"]);
    assert_eq!(told[0], ("asks".into(), "Review".into()));
    assert_eq!(told[1], ("calm".into(), r#"Updated { from: "1.0.0", to: "1.1.0" }"#.into()));
    assert_eq!(told[2], ("liar".into(), "Review".into()), "the index said it asks for nothing");
    assert!(told[3].0 == "broken" && told[3].1.starts_with("Failed(Missing"), "{told:?}");
    let number = |name: &str| world.row(name, |row| row.plugin.version.clone());
    assert_eq!(["calm", "asks", "liar", "broken"].map(number), ["1.1.0", "1.0.0", "1.0.0", "1.0.0"]);
}

#[test]
fn an_update_leaves_a_plugin_that_is_off_off() {
    let (world, one) = offered();
    world.have("a", "1.0.0", &one);
    world.plugins.set_enabled(&id("plugin-a"), false).unwrap();
    assert!(update(&world, &["a"])[0].1.starts_with("Updated"));
    assert!(world.host.enabled().is_empty() && world.plugins.active().is_empty());
}

#[test]
fn an_update_tells_what_is_new_as_before_and_gone() {
    let world = World::new();
    let mut next = listed("a", &["1.1.0"]);
    next.releases[0].access = hosts(&["same.test", "new.test"]);
    let one = world.follow("one", vec![next]);
    world.have("a", "1.0.0", &one);
    world.host.installed.lock()[0].access = hosts(&["same.test", "old.test"]);
    world.row("a", |row| {
        let update = row.update.as_ref().unwrap();
        let access = &update.replaces.access;
        assert_eq!([&access.new, &access.same, &access.gone].map(Vec::len), [1, 1, 1]);
        assert!(!update.quiet());
    });
}

#[test]
fn an_update_from_a_plugins_own_address_takes_nothing_older_than_it_offers() {
    let world = World::new();
    world.alone("solo", "1.1.0", "1.1.0");
    let Look::Plugin { address, .. } = world.plugins.look("solo.test") else { panic!() };
    world.plugins.install_package(&world.bring(&address, "solo", None).unwrap()).unwrap();
    world.alone("solo", "1.2.0", "1.0.0");
    world.plugins.check();
    let told = update(&world, &["solo"]);
    assert!(told[0].1.starts_with("Failed(Differs"), "{told:?}");
    assert_eq!(world.versions(), [("plugin-solo".into(), "1.1.0".into())]);
}

#[test]
fn an_update_the_user_stops_while_its_package_is_read_is_not_installed() {
    let (world, one) = offered();
    world.have("a", "1.0.0", &one);
    world.overview();
    let steps = Arc::new(Mutex::new(None));
    let held = steps.clone();
    let (stopped, wait) = std::sync::mpsc::channel();
    *world.host.during_inspect.lock() = Some(Box::new(move || {
        while held.lock().take().is_none() {
            std::thread::yield_now();
        }
        stopped.send(()).unwrap();
    }));
    *steps.lock() = Some(world.plugins.update(vec![id("plugin-a")]));
    wait.recv_timeout(Duration::from_secs(10)).unwrap();
    while Arc::strong_count(&world.plugins) > 1 {
        std::thread::yield_now();
    }
    assert!(world.host.commits.lock().is_empty());
}
