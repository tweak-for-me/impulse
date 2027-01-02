use std::sync::{Arc, Barrier};

use model::PluginHost;

use super::*;

#[test]
fn a_repository_whose_index_is_gone_does_not_become_the_plugin_beside_it() {
    let world = World::new();
    let solo = world.follow("solo", vec![listed("solo", &["1.0.0"])]);
    world.have("solo", "1.0.0", &solo);
    world.net.answers.lock().remove(solo.url());
    world.alone("solo", "1.1.0", "1.1.0");
    world.plugins.check();
    assert!(repository(&world, &solo, |solo| matches!(solo.contact.problem, Some(Problem::Missing { .. })) && solo.plugins == 1));
    assert!(world.row("solo", |row| row.update.is_none()), "no digest would check it");
}

#[test]
fn a_repository_the_user_left_for_its_new_address_and_adds_again_is_itself_again() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.0.0"])]);
    world.publish(&one, "moved", Index { name: "one".into(), moved: Some(at("two").url().into()), ..Index::default() });
    world.plugins.check_one(&one);
    world.offer("two", "two", vec![listed("a", &["9.0.0"])]);
    world.plugins.follow_move(&one).unwrap();
    world.follow("one", vec![listed("a", &["1.0.0"])]);
    world.have("a", "1.0.0", &one);
    assert!(world.row("a", |row| row.from.as_ref().unwrap().address == one && row.update.is_none()));
}

#[test]
fn a_server_that_asks_to_wait_is_left_alone_until_then() {
    let world = World::new();
    let one = world.follow("one", vec![]);
    world.answer(one.url(), Answer::Status(429));
    world.plugins.check();
    world.asked();
    world.plugins.check_due();
    world.again().plugins.check();
    assert!(world.asked().is_empty(), "nor after a restart");
    world.plugins.market.edit(|book| book.reads.get_mut(&one).unwrap().again = 1);
    world.plugins.check_due();
    assert_eq!(world.asked().len(), 1);
}

#[test]
fn a_tag_of_another_address_does_not_pass_an_old_copy_for_a_new_one() {
    let world = World::new();
    world.publish(&at("one"), "old", Index { name: "old".into(), ..Index::default() });
    world.publish(&at("one"), "new", Index { name: "new".into(), ..Index::default() });
    world.answer(at("one").url(), Answer::Tagged("https://a.test/index.json", "old".into()));
    world.plugins.add_repository(&at("one")).unwrap();
    world.answer(at("one").url(), Answer::Tagged("https://b.test/index.json", "new".into()));
    world.plugins.check();
    assert_eq!(repository(&world, &at("one"), |one| one.name.clone()).as_deref(), Some("new"));
}

#[test]
fn a_version_installed_while_its_old_one_is_found_withdrawn_stays_on() {
    let world = World::new();
    let one = world.follow("one", vec![listed("a", &["1.0.0"])]);
    world.have("a", "1.0.0", &one);
    let mut bad = listed("a", &["1.0.0"]);
    bad.releases[0].withdrawn = Some(Withdrawn { reason: "It broke saves".into(), date: None });
    world.offer("one", "withdrawn", vec![bad]);
    let barrier = Arc::new(Barrier::new(2));
    *world.net.pause.lock() = Some(barrier.clone());
    std::thread::scope(|scope| {
        scope.spawn(|| world.plugins.check());
        barrier.wait();
        world.host.installed.lock()[0].version = "1.1.0".into();
        barrier.wait();
    });
    assert_eq!(world.host.enabled().len(), 1);
}
