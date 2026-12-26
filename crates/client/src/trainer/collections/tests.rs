use model::Args;

use super::*;
use crate::{
    profile::TrainerProfile,
    trainer::tests::{cheat, sheet_with},
};

fn collection(id: u32, mods: &[(&str, f64)], bare: &[&str]) -> Collection {
    let mods = mods.iter().map(|&(id, value)| (id.to_owned(), value)).collect();
    Collection { id, mods, bare: bare.iter().map(|&id| id.to_owned()).collect(), ..Collection::default() }
}

/// a, b and c are switches, speed a number, dance an action; the freeze is speed's, and `child` needs a.
fn sheet() -> Sheet {
    let toggle = |id: &str| cheat(id, Kind::Toggle, Args::default());
    let mut freeze = toggle("freeze");
    freeze.shown.action = Some(("speed".into(), model::Text::Plain("Freeze".into())));
    let child = Cheat { parent: Some("a".into()), ..toggle("child") };
    let speed = cheat("speed", Kind::Number, Args { max: Some(9.), ..Args::default() });
    let cheats = vec![toggle("a"), toggle("b"), toggle("c"), speed, cheat("dance", Kind::Button, Args::default()), freeze, child];
    sheet_with(cheats, 1, &TrainerProfile::default())
}

fn write(sheet: &mut Sheet, writes: Vec<(usize, f64)>) {
    for (index, value) in writes {
        let write = sheet.set(index, value).unwrap();
        sheet.answered(index, write, value, true);
    }
}

fn on(sheet: &Sheet) -> Vec<(String, f64)> {
    sheet.live_values().into_iter().collect()
}

fn values(of: &[(&str, f64)]) -> Vec<(String, f64)> {
    of.iter().map(|&(id, value)| (id.to_owned(), value)).collect()
}

/// Turns `to` on, or the one that is on off: the writes.
fn switch(sheet: &mut Sheet, to: Option<&Collection>) -> Vec<(usize, f64)> {
    let (active, writes) = sheet.switched(to);
    write(sheet, writes.clone());
    sheet.own(active);
    writes
}

fn active(sheet: &Sheet) -> Option<u32> {
    sheet.activated().map(|active| active.collection)
}

#[test]
fn one_collection_is_on_at_a_time_and_what_is_on_by_hand_stays() {
    let mut sheet = sheet();
    write(&mut sheet, vec![(0, 1.)]);
    let boss = collection(1, &[("a", 1.), ("b", 1.), ("speed", 5.), ("gone", 1.)], &["dance"]);
    assert_eq!(switch(&mut sheet, Some(&boss)), [(1, 1.), (3, 5.)], "a is on already, and a member with no value is passed by");
    assert_eq!(active(&sheet), Some(1));
    assert!(sheet.applies(&boss));
    assert!(!sheet.applies(&collection(3, &[("gone", 1.)], &["dance"])), "nothing of it is in this release");
    let farm = collection(2, &[("b", 1.), ("c", 1.)], &[]);
    assert_eq!(switch(&mut sheet, Some(&farm)), [(3, 0.), (2, 1.)], "b is in both, so it is not turned off and on");
    switch(&mut sheet, None);
    assert_eq!((on(&sheet), active(&sheet)), (values(&[("a", 1.)]), None));
}

#[test]
fn a_mod_turned_off_and_on_by_hand_is_no_longer_the_collections() {
    let mut sheet = sheet();
    switch(&mut sheet, Some(&collection(1, &[("a", 1.), ("b", 1.), ("speed", 5.)], &[])));
    write(&mut sheet, vec![(0, 0.), (0, 1.), (3, 4.)]);
    assert_eq!(switch(&mut sheet, None), [(3, 0.), (1, 0.)], "another value is still the collection's");
    let (active, _) = sheet.switched(Some(&collection(1, &[("c", 1.)], &[])));
    let number = sheet.set(2, 1.).unwrap();
    sheet.own(active);
    sheet.answered(2, number, 1., false);
    write(&mut sheet, vec![(2, 1.)]);
    assert!(switch(&mut sheet, None).is_empty(), "the trainer refused it, so turning it on was the user's");
}

#[test]
fn a_collection_none_of_whose_mods_is_on_is_off() {
    let mut sheet = sheet();
    let one = collection(1, &[("a", 1.)], &[]);
    switch(&mut sheet, Some(&one));
    write(&mut sheet, vec![(0, 0.)]);
    assert_eq!(active(&sheet), None, "its last mod went off by hand");
    let (to, _) = sheet.switched(Some(&one));
    let number = sheet.set(0, 1.).unwrap();
    sheet.own(to);
    sheet.answered(0, number, 1., false);
    assert_eq!(active(&sheet), None, "its only write was refused");
    write(&mut sheet, vec![(0, 1.)]);
    switch(&mut sheet, Some(&one));
    assert_eq!(active(&sheet), Some(1), "all of it was on by hand");
}

#[test]
fn a_switch_sets_a_variable_both_collections_write_to_the_second_ones_value() {
    let of = |id: &str| Cheat { key: Some("speed".into()), ..cheat(id, Kind::Number, Args { max: Some(9.), ..Args::default() }) };
    let mut sheet = sheet_with(vec![of("walk"), of("run")], 1, &TrainerProfile::default());
    switch(&mut sheet, Some(&collection(1, &[("walk", 5.)], &[])));
    assert_eq!(switch(&mut sheet, Some(&collection(2, &[("run", 7.)], &[]))), [(1, 7.)]);
}

#[test]
fn a_mod_that_waited_for_its_parent_is_not_the_collections() {
    let mut sheet = sheet();
    let (active, _) = sheet.switched(Some(&collection(1, &[("child", 1.)], &[])));
    assert_eq!(sheet.set(6, 1.), None);
    sheet.own(active);
    write(&mut sheet, vec![(0, 1.), (6, 1.)]);
    assert!(switch(&mut sheet, None).is_empty());
}

#[test]
fn a_run_goes_on_with_the_collection_and_the_mods_that_came_back() {
    let mut sheet = sheet();
    write(&mut sheet, vec![(1, 1.)]);
    sheet.own(Some(Active { collection: 7, mods: ["a", "b"].map(str::to_owned).into() }));
    write(&mut sheet, vec![(0, 1.)]);
    assert_eq!(active(&sheet), Some(7));
    assert_eq!(switch(&mut sheet, None), [(1, 0.)]);
    let kept = collection(1, &[("b", 1.)], &[]);
    switch(&mut sheet, Some(&kept));
    sheet.restore(&TrainerProfile { collections: vec![kept], ..TrainerProfile::default() });
    assert_eq!(active(&sheet), Some(1));
    sheet.restore(&TrainerProfile::default());
    assert_eq!(active(&sheet), None, "a deleted one is not on, and its mods stay");
    assert!(sheet.is_live(1));
}

#[test]
fn several_rows_join_until_all_are_in_and_then_leave() {
    let mut sheet = sheet();
    write(&mut sheet, vec![(3, 4.), (5, 1.)]);
    let mut kept = collection(1, &[("b", 1.)], &[]);
    sheet.toggle_members(&[1, 2, 3, 4], &mut kept);
    assert_eq!(kept, collection(1, &[("b", 1.), ("c", 1.), ("speed", 4.), ("freeze", 1.)], &["dance"]));
    sheet.toggle_members(&[1, 2, 3], &mut kept);
    assert_eq!(kept, collection(1, &[], &["dance"]), "a value's freeze goes with it");
    sheet.toggle_members(&[6], &mut kept);
    assert_eq!(kept.mods.into_keys().collect::<Vec<_>>(), ["a", "child"], "nothing turns it on without what it needs");
}

#[test]
fn a_members_value_at_rest_is_none() {
    let sheet = sheet();
    let mut kept = collection(1, &[], &["speed"]);
    sheet.keep_member(3, 2., &mut kept);
    assert_eq!((sheet.member_value(3, &kept), kept.bare.is_empty()), (2., true));
    sheet.keep_member(3, 0., &mut kept);
    assert_eq!(kept, collection(1, &[], &["speed"]));
    assert_eq!(sheet.member_value(3, &kept), 0.);
    sheet.keep_member(5, 1., &mut kept);
    assert!(sheet.has_row(3, &collection(1, &[("freeze", 1.)], &[])) && kept.has("freeze"));
    sheet.keep_member(5, 0., &mut kept);
    assert!(!kept.has("freeze"), "a switch at rest is no member");
}

#[test]
fn a_row_is_in_a_collection_by_its_action_too() {
    let sheet = sheet();
    let all = [collection(4, &[("a", 1.), ("freeze", 1.)], &[]), collection(9, &[("speed", 2.), ("freeze", 1.)], &["a", "gone"])];
    let rows = sheet.memberships(&all);
    assert_eq!((rows.len(), &rows[&0], &rows[&3]), (2, &vec![4, 9], &vec![4, 9]));
}
