use model::{Apply, Args, Shown, Text};

use super::*;
use crate::trainer::{
    Step, settle_key,
    tests::{cheat, sheet_with},
};

fn sheet(cheats: Vec<Cheat>) -> Sheet {
    sheet_with(cheats, 1, &Default::default())
}

fn accept(sheet: &mut Sheet, at: usize, value: f64) {
    let write = sheet.set(at, value).unwrap();
    sheet.answered(at, write, value, true);
}

#[test]
fn presets_keep_order_precision_and_actual_values_across_every_input() {
    let args = Args {
        initial: Some(1.),
        options: ["1x", "0.75x", "0.1x"].map(String::from).into(),
        presets: vec![1., 0.75, 0.1],
        ..Args::default()
    };
    let mut sheet = sheet(vec![cheat("speed", Kind::Selection, args)]);
    let row = &sheet.cheats()[0];
    assert_eq!(row.args.option_index(0.1), Some(2));
    assert_eq!(row.args.option_value(2), Some(0.1));
    assert_eq!(settle_key(row, 0.1, Some(1.)), Some((0.1, Some(1.))));
    assert_eq!(settle(row, 2.), None);
    assert_eq!(sheet.values, [1.]);
    assert_eq!(sheet.step(0, 0, None), Some(Step::Stay(1.)));
    assert_eq!(sheet.step(0, 1, Some(0.75)), Some(Step::Set(0.1)));
    assert_eq!(sheet.step(0, 1, Some(0.1)), Some(Step::Stay(0.1)));
    assert_eq!(sheet.set(0, 0.2), None);
    accept(&mut sheet, 0, 0.1);
    assert_eq!(sheet.left(), Values::from([("speed".into(), 0.1)]));
    assert_eq!(sheet.changes(&sheet.rest(&sheet.live_values())), [(0, 1.)]);
    assert!(sheet.changes(&Values::from([("speed".into(), 2.)])).is_empty());
}

#[test]
fn a_kept_mod_comes_back_and_goes_with_what_waits_for_it() {
    let toggle = |id: &str, parent: Option<&str>| Cheat { parent: parent.map(str::to_owned), ..cheat(id, Kind::Toggle, Args::default()) };
    let mut freeze = toggle("freeze", None);
    freeze.shown.action = Some(("speed".into(), model::Text::Plain("Freeze".into())));
    let sheet = sheet(vec![
        toggle("god", None),
        toggle("armor", Some("god")),
        toggle("shield", Some("armor")),
        cheat("speed", Kind::Number, Args::default()),
        freeze,
    ]);
    let kept: Values = sheet.cheats().iter().map(|cheat| (cheat.id.clone(), 1.)).collect();
    let without = |index: usize| {
        let mut kept = kept.clone();
        sheet.unsave(&[index], &mut kept);
        kept.into_keys().collect::<Vec<_>>()
    };
    let back = |ids: &[&str]| {
        let kept = ids.iter().map(|&id| (id.to_owned(), 1.)).collect();
        sheet.restorable(&kept).into_iter().map(|(at, _)| at).collect::<Vec<_>>()
    };
    assert_eq!(back(&["god", "armor", "shield"]), [0, 1, 2]);
    assert_eq!(back(&["god", "shield"]), [0], "its parent stays off, so the run would refuse it");
    assert_eq!(without(0), ["freeze", "speed"]);
    assert_eq!(without(1), ["freeze", "god", "speed"]);
    assert_eq!(without(3), ["armor", "god", "shield"]);
}

#[test]
fn save_passes_over_a_row_until_told_again() {
    let on_ammo = Shown { action: Some(("ammo".into(), Text::Plain("Freeze".into()))), ..Shown::default() };
    let mut sheet = sheet(vec![
        cheat("god", Kind::Toggle, Args::default()),
        Cheat { parent: Some("god".into()), ..cheat("armor", Kind::Toggle, Args::default()) },
        cheat("ammo", Kind::Number, Args { once: true, ..Args::default() }),
        Cheat { shown: on_ammo, ..cheat("freeze", Kind::Toggle, Args::default()) },
        cheat("refill", Kind::Button, Args::default()),
    ]);
    let savable: Vec<_> = (0..sheet.cheats().len()).filter(|&row| sheet.savable(row)).collect();
    assert_eq!(savable, [0, 1, 2, 3], "a value written once by the freeze on it");
    for index in [0, 1, 3] {
        accept(&mut sheet, index, 1.);
    }
    let mut profile = TrainerProfile { save_mods: true, ..TrainerProfile::default() };
    let kept = |profile: &mut TrainerProfile| {
        profile.keep(|never| (sheet.kept(never), None));
        profile.values.keys().cloned().collect::<Vec<_>>()
    };
    assert_eq!(kept(&mut profile), ["armor", "freeze", "god"]);
    sheet.toggle_never_saved(&[0], &mut profile);
    assert_eq!(profile.values.keys().collect::<Vec<_>>(), ["freeze"], "what waits for it cannot come back either");
    sheet.toggle_never_saved(&[0, 2], &mut profile);
    assert!(sheet.never_saved(0, &profile) && sheet.never_saved(2, &profile) && !sheet.never_saved(1, &profile));
    assert_eq!(kept(&mut profile), ["armor"]);
    assert!(sheet.restorable(&profile.values).is_empty());
    sheet.toggle_never_saved(&[0, 2], &mut profile);
    assert!(profile.never_saved.is_empty());
    assert_eq!(kept(&mut profile), ["armor", "freeze", "god"]);
}

#[test]
fn a_list_starts_unselected_without_sending_the_sentinel_or_resetting_to_an_item() {
    let args = Args { initial: Some(-1.), options: vec!["A".into(), "B".into()], ..Default::default() };
    let mut sheet = sheet(vec![cheat("item", Kind::Selection, args)]);
    assert_eq!(sheet.step(0, 1, None), Some(Step::Set(0.)));
    assert_eq!(sheet.step(0, 0, None), Some(Step::Set(1.)));
    assert_eq!(sheet.set(0, -1.), None);
    accept(&mut sheet, 0, 0.);
    assert_eq!(sheet.step(0, 1, Some(-1.)), Some(Step::Set(0.)));
    let kept = Values::from([("item".to_owned(), 0.)]);
    assert_eq!(sheet.live_values(), kept);
    assert_eq!(sheet.left(), kept);
    assert!(!sheet.can_reset() && sheet.rest(&kept).is_empty());
    sheet.reset();
    assert_eq!(sheet.restorable(&kept), [(0, 0.)]);
    assert_eq!(sheet.changes(&kept), [(0, 0.)]);
}

#[test]
fn only_a_value_save_never_brings_back_is_unsaved() {
    let unkept = |button| Args { button, unkept: true, ..Default::default() };
    let sheet = sheet(vec![
        cheat("kept", Kind::Slider, Args::default()),
        cheat("range", Kind::Slider, unkept(None)),
        cheat("runes", Kind::Number, unkept(Some(Apply::Set))),
        cheat("add", Kind::Number, unkept(Some(Apply::Add))),
        cheat("item", Kind::Selection, Args { once: true, ..unkept(Some(Apply::Set)) }),
        cheat("refill", Kind::Button, unkept(None)),
    ]);
    let unsaved: Vec<_> = (0..sheet.cheats().len()).filter(|&i| sheet.unsaved(i)).collect();
    assert_eq!(unsaved, [1, 2]);
}

#[test]
fn an_unkept_list_without_a_default_stays_manual() {
    let args = Args { initial: Some(-1.), options: vec!["A".into()], unkept: true, ..Default::default() };
    let mut sheet = sheet(vec![cheat("item", Kind::Selection, args)]);
    let old = Values::from([("item".into(), 0.)]);
    assert!(sheet.changes(&old).is_empty());
    accept(&mut sheet, 0, 0.);
    assert!(!sheet.can_reset() && sheet.live_values().is_empty() && sheet.left().is_empty());
}

#[test]
fn a_readout_does_not_block_a_maintained_controls_variable() {
    let mut speed = cheat("speed", Kind::Slider, Args { initial: Some(1.), ..Default::default() });
    let mut info = cheat("info", Kind::Readout, Args::default());
    speed.key = Some("rate".into());
    info.key.clone_from(&speed.key);
    let mut sheet = sheet(vec![speed, info]);
    accept(&mut sheet, 0, 2.);
    assert!(sheet.can_reset());
    assert_eq!(sheet.left(), Values::from([("speed".into(), 2.)]));
    assert_eq!(sheet.changes(&sheet.rest(&sheet.live_values())), [(0, 1.)]);
}

#[test]
fn actions_and_shared_targets_are_manual_even_in_old_profiles() {
    let mut add = cheat("add", Kind::Number, Args { button: Some(Apply::Add), min: Some(1.), ..Default::default() });
    add.key = Some("gold".into());
    let mut alias = cheat("same", Kind::Slider, Args::default());
    alias.key.clone_from(&add.key);
    let mut sheet = sheet(vec![
        add,
        alias,
        cheat("set", Kind::Number, Args { button: Some(Apply::Set), unkept: true, ..Default::default() }),
        cheat("info", Kind::Readout, Args::default()),
        cheat("broken", Kind::Unknown, Args::default()),
    ]);
    for i in 0..3 {
        accept(&mut sheet, i, 5.);
    }
    for i in 3..5 {
        assert_eq!(sheet.set(i, 3.), None);
        assert_eq!(sheet.step(i, 0, None), None);
        assert!(!sheet.sendable(i, 0.));
    }
    let saved = sheet.cheats().iter().map(|c| (c.id.clone(), 2.)).collect();
    assert!(!sheet.can_save() && sheet.left().is_empty());
    assert!(sheet.live_values().is_empty() && sheet.rest(&saved).is_empty());
    assert!(sheet.changes(&saved).is_empty());
    assert!(sheet.restorable(&saved).is_empty());
}

#[test]
fn a_set_value_the_source_keeps_comes_back_even_at_its_minimum_but_is_never_reset() {
    let set = |id| cheat(id, Kind::Number, Args { button: Some(Apply::Set), min: Some(0.1), ..Default::default() });
    let mut sheet = sheet(vec![set("damage"), set("xp"), set("untouched")]);
    accept(&mut sheet, 0, 0.1);
    accept(&mut sheet, 1, 5.);
    let kept = Values::from([("damage".to_owned(), 0.1), ("xp".to_owned(), 5.)]);
    assert!(sheet.can_save());
    assert_eq!(sheet.left(), kept);
    assert!(!sheet.can_reset() && sheet.live_values().is_empty() && sheet.changes(&kept).is_empty());
    sheet.reset();
    assert!(sheet.left().is_empty());
    assert_eq!(sheet.restorable(&kept), [(0, 0.1), (1, 5.)]);
}

#[test]
fn reset_preserves_a_default_more_precise_than_the_step() {
    let args = Args { initial: Some(0.75), step: Some(1.), max: Some(3.), ..Default::default() };
    let mut sheet = sheet(vec![cheat("rate", Kind::Slider, args)]);
    assert_eq!(sheet.step(0, 1, None), Some(Step::Set(1.75)));
    accept(&mut sheet, 0, 1.75);
    assert_eq!(sheet.changes(&sheet.rest(&sheet.live_values())), [(0, 0.75)]);
}

#[test]
fn reports_are_relative_bases_not_requests_and_linked_controls_do_not_wait() {
    let mut speed =
        cheat("rate", Kind::Slider, Args { min: Some(0.1), max: Some(5.), step: Some(0.1), initial: Some(1.), ..Default::default() });
    speed.shown.related = Some("enable".into());
    let mut sheet = sheet(vec![cheat("enable", Kind::Toggle, Args::default()), speed]);
    assert_eq!(sheet.depth(1), 1);
    assert!(!sheet.waits(1));
    assert_eq!(sheet.step(0, 0, Some(1.)), Some(Step::Set(0.)));
    assert_eq!(sheet.step(1, 1, Some(0.2)), Some(Step::Set(0.3)));
    assert_eq!(sheet.current(1, Some(f64::NAN)), 1.);
    assert!(sheet.live_values().is_empty() && sheet.left().is_empty());
    let write = sheet.set(1, 0.3).unwrap();
    assert_eq!(sheet.step(1, 1, Some(0.2)), Some(Step::Set(0.4)));
    sheet.answered(1, write, 0.3, false);
    assert_eq!(sheet.current(1, Some(0.2)), 0.2);
    assert_eq!(sheet.values[1], 1.);
    accept(&mut sheet, 1, 0.1);
    assert_eq!(sheet.changes(&sheet.rest(&sheet.live_values())), [(1, 1.)]);
}
