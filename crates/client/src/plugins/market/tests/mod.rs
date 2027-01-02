mod browse;
mod packages;
mod reads;
mod texts;
mod world;

use model::{
    PluginHost, PluginOrigin,
    market::{Index, Kind, Withdrawn},
};

use self::world::{Answer, World, at, listed, version};
use super::*;
use crate::plugins::tests::host::id;

fn repository<R>(world: &World, address: &Address, read: impl FnOnce(&Repository) -> R) -> R {
    read(world.overview().repositories.iter().find(|one| one.address == *address).unwrap())
}

#[test]
fn a_silent_repository_keeps_its_copy_its_age_and_since_when() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.0.0"])]);
    let read = repository(&world, &one, |one| one.contact.read).unwrap();
    for answer in [Answer::Silent, Answer::Status(503), Answer::Body("no index".into())] {
        world.answer(one.url(), answer);
        world.plugins.check_one(&one);
    }
    let world = world.again();
    let (contact, plugins) = repository(&world, &one, |one| (one.contact.clone(), one.plugins));
    assert_eq!((contact.read, plugins), (Some(read), 1));
    let silent = contact.silent.unwrap();
    assert!(silent >= read);
    world.answer(one.url(), Answer::Silent);
    world.plugins.check_one(&one);
    let contact = repository(&world, &one, |one| one.contact.clone());
    assert_eq!(contact.silent, Some(silent), "since the first time");
    assert!(matches!(contact.problem, Some(Problem::Offline { .. })));
    world.answer(one.url(), Answer::Body("one".into()));
    world.plugins.check_one(&one);
    let contact = repository(&world, &one, |one| one.contact.clone());
    assert!(contact.silent.is_none() && contact.problem.is_none() && contact.read >= Some(silent));
}

#[test]
fn one_silent_repository_holds_nothing_back_of_the_others() {
    let world = World::new();
    let (one, two) = (world.follow("one", vec![listed("a", &["1.0.0"])]), world.follow("two", vec![listed("b", &["1.0.0"])]));
    world.answer(one.url(), Answer::Silent);
    world.offer("two", "two again", vec![listed("b", &["1.0.0"]), listed("c", &["1.0.0"])]);
    world.plugins.check();
    assert_eq!(repository(&world, &two, |two| two.plugins), 2);
    assert!(repository(&world, &one, |one| one.contact.silent.is_some() && one.plugins == 1));
    assert!(world.overview().checked.is_some());
}

#[test]
fn what_did_not_change_is_not_sent_again_and_is_fresh_again() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.0.0"])]);
    world.asked();
    world.plugins.check_one(&one);
    assert_eq!(world.asked(), [format!("={}", one.url())]);
    assert_eq!(repository(&world, &one, |one| one.plugins), 1);
    std::fs::remove_file(world.plugins.market.file(&one)).unwrap();
    world.plugins.market.copies.lock().clear();
    world.plugins.check_one(&one);
    assert_eq!(world.asked(), [one.url()], "a copy that is gone is read whole");
}

#[test]
fn a_repository_that_is_off_is_not_read_and_offers_nothing() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["2.0.0"])]);
    world.have("a", "1.0.0", &one);
    assert!(world.row("a", |row| row.update.is_some()));
    world.plugins.turn_repository(&one, false);
    world.asked();
    world.plugins.check();
    assert!(world.asked().is_empty());
    assert!(world.plugins.catalog().entries().is_empty());
    assert!(world.row("a", |row| row.update.is_none() && !row.from.as_ref().unwrap().followed));
    world.plugins.turn_repository(&one, true);
    assert!(world.row("a", |row| row.update.is_some()));
}

#[test]
fn a_removed_repository_leaves_its_plugins_and_no_file_of_its_own() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["2.0.0"])]);
    world.have("a", "1.0.0", &one);
    let overview = world.overview();
    let names: Vec<_> = overview.installed_from(&one).iter().map(|&i| overview.plugins[i].plugin.name.as_str()).collect();
    assert_eq!(names, ["plugin-a"]);
    world.plugins.remove_repository(&one);
    assert!(!world.plugins.market.file(&one).exists());
    assert!(world.row("a", |row| row.update.is_none()));
    assert_eq!(world.versions().len(), 1);
}

#[test]
fn the_daily_check_asks_only_for_what_is_due() {
    let world = World::new();
    let one = world.follow("one", Vec::new());
    world.asked();
    world.plugins.check_due();
    assert!(world.asked().is_empty());
    world.plugins.market.edit(|book| book.reads.get_mut(&one).unwrap().at -= 25 * 60 * 60 * 1000);
    world.plugins.check_due();
    assert_eq!(world.asked().len(), 1);
}

#[test]
fn a_moved_repository_says_where_to_and_is_followed_only_by_the_user() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.0.0"])]);
    world.have("a", "1.0.0", &one);
    world.publish(
        &one,
        "moved",
        Index { name: "one".into(), moved: Some(at("two").url().into()), plugins: Vec::new(), ..Index::default() },
    );
    world.plugins.check_one(&one);
    assert_eq!(repository(&world, &one, |one| one.contact.moved.clone()), Some(at("two")));
    assert!(world.plugins.follow_move(&one).is_err(), "nobody is there yet");
    assert_eq!(repository(&world, &one, |one| one.contact.moved.clone()), Some(at("two")), "nothing changed");
    world.offer("two", "two", vec![listed("a", &["1.1.0"])]);
    world.plugins.follow_move(&one).unwrap();
    let overview = world.overview();
    assert!(overview.repositories.iter().any(|one| one.address == at("two")) && overview.repositories.len() == 2);
    assert!(world.row("a", |row| row.update.is_some()), "what came from the old address is updated from the new one");
}

#[test]
fn a_renamed_github_repository_is_told_by_its_pages() {
    let world = World::new();
    let old = Address::parse("maria/old").unwrap();
    world.publish(&old, "index", Index { name: "Maria".into(), ..Index::default() });
    world.answer(
        "https://github.com/maria/old/raw/HEAD/index.json",
        Answer::From("https://raw.githubusercontent.com/Maria/New/HEAD/index.json", "index".into()),
    );
    let Look::Repository(seen) = world.plugins.look("maria/old") else { panic!() };
    assert_eq!(seen.moved, Address::parse("maria/new"));
}

#[test]
fn a_look_tells_what_is_there() {
    let world = World::new();
    let look = |typed: &str| world.plugins.look(typed);
    assert!(matches!(look("what is this"), Look::NotAnAddress));
    assert!(matches!(look("tweak-for-me/impulse-plugins"), Look::Known(_)));
    assert!(matches!(look("empty.test"), Look::Nothing(_)));
    world.answer("https://down.test/index.json", Answer::Status(500));
    assert!(matches!(look("down.test"), Look::Failed(_, Problem::Server { status: 500, .. })));
    world.answer("https://odd.test/index.json", Answer::Body("<html>".into()));
    assert!(matches!(look("odd.test"), Look::Failed(_, Problem::Other(_))), "an answer that is no index says so");
    world.offer("one", "one", vec![listed("a", &["1.0.0"]), listed("b", &["1.0.0"])]);
    let Look::Repository(seen) = look("https://one.test/") else { panic!() };
    assert_eq!((seen.name.as_str(), seen.plugins, seen.sample.len()), ("one", 2, 2));
    assert_eq!(seen.kinds[Kind::ALL.iter().position(|kind| *kind == Kind::Maps).unwrap()], 2);
    assert!(world.overview().repositories.len() == 1, "nothing is followed by a look");
}

#[test]
fn an_older_read_finishing_last_cannot_replace_the_preview_in_add() {
    let world = World::new();
    world.offer("one", "one", vec![listed("a", &["1.0.0"])]);
    world.offer("two", "two", vec![listed("b", &["1.0.0"])]);
    let barrier = Arc::new(std::sync::Barrier::new(2));
    *world.net.pause.lock() = Some(barrier.clone());
    let plugins = world.plugins.clone();
    let first = std::thread::spawn(move || plugins.look("one.test"));
    barrier.wait();
    let latest = world.plugins.look("two.test");
    barrier.wait();
    first.join().unwrap();
    let Look::Repository(seen) = latest else { panic!() };
    assert_eq!(world.plugins.catalog_at(&seen.address).entries()[0].listed().id, "b");
}

#[test]
fn adding_what_was_just_looked_at_asks_nothing_again() {
    let world = World::new();
    world.offer("one", "one", vec![listed("a", &["1.0.0"])]);
    let Look::Repository(seen) = world.plugins.look("one.test") else { panic!() };
    world.asked();
    world.plugins.add_repository(&seen.address).unwrap();
    assert!(world.asked().is_empty());
    assert_eq!(world.again().plugins.catalog().entries().len(), 1, "it is kept");
}

#[test]
fn a_plugin_that_is_its_own_address_is_installed_and_updated_from_there() {
    let world = World::new();
    world.alone("solo", "1.0.0", "1.0.0");
    let Look::Plugin { address, listed, moved: None } = world.plugins.look("solo.test") else { panic!() };
    assert_eq!(listed.id, "solo");
    world.asked();
    let preview = world.plugins.catalog_at(&address);
    assert_eq!(preview.entries()[0].listed(), listed.as_ref());
    assert!(world.plugins.catalog().entries().is_empty());
    assert!(world.asked().is_empty());
    let package = world.bring(&address, "solo", None).unwrap();
    world.plugins.install_package(&package).unwrap();
    assert_eq!(world.host.installed.lock()[0].origin, PluginOrigin::Direct { address: address.url().into() });
    assert!(world.plugins.market.file(&address).exists(), "its last answer is kept as a repository's is");
    world.alone("solo", "1.1.0", "1.1.0");
    world.plugins.check();
    assert!(world.row("solo", |row| row.from.as_ref().unwrap().own && row.update.as_ref().unwrap().release.version == version("1.1.0")));
    assert_eq!(world.overview().repositories.len(), 1, "it is no repository");
}

#[test]
fn a_withdrawn_version_is_turned_off_once_and_the_user_has_the_last_word() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.0.0"])]);
    world.have("a", "1.0.0", &one);
    let mut bad = listed("a", &["1.0.0"]);
    bad.releases[0].withdrawn = Some(Withdrawn { reason: "It broke saves".into(), date: None });
    world.offer("one", "withdrawn", vec![bad]);
    world.plugins.check();
    assert!(world.host.enabled().is_empty());
    assert!(world.row("a", |row| row.withdrawn.is_some() && row.turned_off.is_some()));
    world.plugins.set_enabled(&id("plugin-a"), true).unwrap();
    world.plugins.check();
    assert_eq!(world.host.enabled().len(), 1);
    assert!(world.row("a", |row| row.withdrawn.is_some() && row.turned_off.is_none()));
}
