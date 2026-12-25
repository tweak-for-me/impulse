use std::{fs, sync::Arc, time::Duration};

use futures::future::BoxFuture;
use model::{Args, Attach, Cheat, Failure, FailureKind, Kind, Launch, Pick, Plan, Ref, Runner, Shown, Target, Trainer};

use super::{PINNED, Sheet, Shelf, Span, Step, Values, round_to, settle, step};
use crate::{
    Load,
    library::{GameId, Stamp},
    profile::{Profiles, TrainerProfile},
    storage::Paths,
};

pub(crate) fn cheat(id: &str, kind: Kind, args: Args) -> Cheat {
    Cheat {
        id: id.into(),
        key: None,
        name: String::new(),
        category: String::new(),
        category_name: None,
        kind,
        args,
        hotkeys: Vec::new(),
        instructions: None,
        description: None,
        parent: None,
        shown: Shown::default(),
    }
}

#[test]
fn kept_values_change_only_what_they_can() {
    let cheats = [
        cheat("on", Kind::Toggle, Args::default()),
        cheat("same", Kind::Toggle, Args::default()),
        cheat("far", Kind::Slider, Args { min: Some(1.), max: Some(5.), ..Args::default() }),
        cheat("pick", Kind::Selection, Args { options: vec!["a".into(), "b".into()], ..Args::default() }),
        cheat("frac", Kind::Selection, Args { options: vec!["a".into(), "b".into()], ..Args::default() }),
        cheat("press", Kind::Button, Args::default()),
    ];
    let wanted: Values = [("on", 1.), ("same", 1.), ("far", 9.), ("pick", 2.), ("frac", 1.5), ("press", 1.), ("gone", 1.)]
        .map(|(id, value)| (id.to_owned(), value))
        .into();
    let mut sheet = sheet_with(cheats.into(), 1, &Default::default());
    sheet.set(1, 1.);
    assert_eq!(sheet.changes(&wanted), [(0, 1.), (2, 5.)]);
}

#[test]
fn a_pair_steps_by_its_step_and_stops_at_the_ends() {
    let speed = cheat("speed", Kind::Slider, Args { min: Some(0.5), max: Some(2.5), step: Some(1.), ..Args::default() });
    assert_eq!(step(&speed, 0.5, 1), Some(Step::Set(1.5)));
    assert_eq!(step(&speed, 1.5, 0), Some(Step::Set(0.5)));
    assert_eq!(step(&speed, 2.5, 1), Some(Step::Stay(2.5)));
    assert_eq!(step(&speed, 0.5, 0), Some(Step::Stay(0.5)));
    let unstepped = cheat("gold", Kind::Number, Args { step: Some(0.), ..Args::default() });
    assert_eq!(step(&unstepped, 3., 1), Some(Step::Set(4.)));
}

#[test]
fn a_selection_wraps_and_an_empty_one_does_nothing() {
    let pick = cheat("pick", Kind::Selection, Args { options: vec!["a".into(), "b".into(), "c".into()], ..Args::default() });
    assert_eq!(step(&pick, 2., 1), Some(Step::Set(0.)));
    assert_eq!(step(&pick, 0., 0), Some(Step::Set(2.)));
    assert_eq!(step(&cheat("none", Kind::Selection, Args::default()), 0., 1), None);
}

#[test]
fn a_toggle_flips_a_button_presses_and_an_unknown_does_nothing() {
    assert_eq!(step(&cheat("god", Kind::Toggle, Args::default()), 0., 0), Some(Step::Set(1.)));
    assert_eq!(step(&cheat("god", Kind::Toggle, Args::default()), 1., 0), Some(Step::Set(0.)));
    assert_eq!(step(&cheat("heal", Kind::Button, Args { pressed: 7., ..Args::default() }), 0., 0), Some(Step::Press));
    assert_eq!(step(&cheat("odd", Kind::Unknown, Args::default()), 0., 0), None);
}

#[test]
fn hotkey_steps_keep_the_origin_and_do_not_drift() {
    let half = Args { min: Some(0.5), ..Args::default() };
    assert_eq!(round_to(0.5 + 1., &half, 1.), 1.5);
    assert_eq!(round_to(0.2 + 0.1, &Args::default(), 0.1), 0.3);
}

#[test]
fn steps_count_from_min_and_a_coarse_one_is_every_stop() {
    let span = Span { min: 3., max: 21., step: 2. };
    assert_eq!((span.snap(4.2), span.snap(30.), span.stops()), (5., 21., 10));
    assert_eq!(Span { min: 0., max: 10., step: 5. }.stops(), 3);
    assert_eq!(Span { min: 0., max: 100., step: 0.1 }.stops(), 10);
    let large = Span { min: 1e8, max: 1e8 + 4., step: 1. };
    assert_eq!((large.position(1e8 + 2.), large.value(4.), large.value(1.)), (2., 1e8 + 4., 1e8 + 1.));
    let odd = Span { min: 0., max: 10., step: 3. };
    assert_eq!((odd.stops(), odd.value(3.), odd.snap(10.)), (4, 10., 10.));
}

#[test]
fn a_typed_value_settles_as_its_control_sets_it() {
    let selection = cheat("c", Kind::Selection, Args { options: vec!["A".into(), "B".into()], ..Args::default() });
    assert_eq!([0.6, 2., -1.].map(|value| settle(&selection, value)), [Some(1.), None, None]);
    assert_eq!(settle(&cheat("d", Kind::Slider, Args::default()), 250.), Some(100.));
    let slider = cheat("s", Kind::Slider, Args { min: Some(1.), max: Some(5.), step: Some(0.5), ..Args::default() });
    assert_eq!([2.2, 2.34, 9., 0.].map(|value| settle(&slider, value)), [Some(2.2), Some(2.3), Some(5.), Some(1.)]);
    // Halves away from zero, as the phone panel's.
    let signed = cheat("h", Kind::Slider, Args { min: Some(-5.), max: Some(5.), step: Some(0.1), ..Args::default() });
    assert_eq!([1.15, -1.15].map(|value| settle(&signed, value)), [Some(1.2), Some(-1.2)]);
    let coarse = cheat("r", Kind::Slider, Args { min: Some(0.), max: Some(1000.), step: Some(20.), ..Args::default() });
    assert_eq!([150., 150.4, -5.].map(|value| settle(&coarse, value)), [Some(150.), Some(150.), Some(0.)]);
    let off_grid = cheat("g", Kind::Slider, Args { min: Some(0.), max: Some(2.34), step: Some(0.5), ..Args::default() });
    assert_eq!([2.34, 3., 2.33].map(|value| settle(&off_grid, value)), [Some(2.34), Some(2.34), Some(2.3)], "the max stays exact");
    assert_eq!(settle(&cheat("e", Kind::Toggle, Args::default()), f64::NAN), None);
}

struct Idle;

impl Runner for Idle {
    fn prepare(&self) -> BoxFuture<'_, Result<Box<dyn Attach>, Failure>> {
        Box::pin(async { Err(Failure::new(FailureKind::Internal)) })
    }
}

fn trainer() -> Ref {
    Ref::parse("s:t").unwrap()
}

fn stamp(build: u32) -> Stamp {
    Stamp { build: Some(build), ..Stamp::default() }
}

fn game(id: &str) -> GameId {
    GameId::record(&Ref::parse(&format!("s:{id}")).unwrap())
}

fn sheet_of(build: u32, profile: &TrainerProfile) -> Sheet {
    let cheats = vec![Cheat { category: "player".into(), ..cheat("god", Kind::Toggle, Args::default()) }];
    sheet_with(cheats, build, profile)
}

pub(crate) fn sheet_with(cheats: Vec<Cheat>, build: u32, profile: &TrainerProfile) -> Sheet {
    let target = Target { image: None, minimum_age: Duration::ZERO, pick: Pick::Biggest, arguments: None };
    let plan = Plan { target, launch: Launch::User, launch_arguments: None, launch_within: None, rival: None, runner: Arc::new(Idle) };
    let trainer = Trainer { cheats, pinned: Vec::new(), location: false, teleport: false, notes: None, version: None, plan };
    Sheet::new(trainer, self::trainer(), stamp(build), profile)
}

fn sheet(build: u32) -> Sheet {
    sheet_of(build, &TrainerProfile::default())
}

/// Profiles in a fresh folder, the trainer's pins set when `pinned`.
fn profiles(name: &str, pinned: bool) -> Profiles {
    let dir = std::env::temp_dir().join(format!("impulse-shelf-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut profiles = Profiles::load(&Paths::new(dir));
    if pinned {
        profiles.edit_trainer(&trainer(), |profile| profile.pinned = Some(["god".to_owned()].into()));
    }
    profiles
}

#[test]
fn hidden_writes_and_refreshes_belong_to_the_held_copy() {
    let mut shelf = Shelf::default();
    let g = game("g");
    let (a, b) = (model::EngineId::new("one").unwrap(), model::EngineId::new("two").unwrap());
    let pinned = profiles("held", true);
    shelf.select(&g, Some(a.clone()));
    assert!(shelf.put(&g, &a, sheet(1)));
    let first = shelf.sheet(&g).unwrap().id;
    shelf.hold(first);
    shelf.hold(first);
    let write = shelf.exact_mut(first).unwrap().set(0, 1.).unwrap();
    shelf.select(&g, Some(b.clone()));
    assert!(shelf.put(&g, &b, sheet(1)));
    let second = shelf.sheet(&g).unwrap().id;
    shelf.hold(second);
    assert!(!shelf.put(&g, &a, sheet(2)));
    assert!(!shelf.put(&g, &b, sheet(3)));
    shelf.exact_mut(first).unwrap().answered(0, write, 1., true);
    assert_eq!(shelf.exact(first).unwrap().values[0], 1.);
    assert_eq!(shelf.sheet(&g).unwrap().values[0], 0.);
    assert!(shelf.release(first, &pinned).is_none());
    assert!(shelf.release(second, &pinned).is_some());
    assert_eq!(shelf.sheet(&g).unwrap().stamp, stamp(3));
    assert_eq!(shelf.exact(first).unwrap().stamp, stamp(1));
    assert!(shelf.release(first, &pinned).is_some());
    assert!(shelf.exact(first).is_none() && shelf.exact(second).is_none());
    shelf.select(&g, Some(a));
    let shown = shelf.sheet(&g).unwrap();
    assert!(shown.stamp == stamp(2) && shown.pinned.contains(&0));
    assert!(shelf.release(first, &pinned).is_none());
}

#[test]
fn a_hidden_sheet_is_in_play_only_while_held_and_takes_new_keys_either_way() {
    let mut shelf = Shelf::default();
    let g = game("g");
    let (a, b) = (model::EngineId::new("one").unwrap(), model::EngineId::new("two").unwrap());
    let table = Ref::parse("table:1").unwrap();
    shelf.select(&g, Some(a.clone()));
    shelf.put(&g, &a, sheet(1));
    shelf.put(&g, &b, Sheet { trainer: table.clone(), ..sheet(1) });
    let in_play = |shelf: &Shelf| shelf.sheets().map(|sheet| sheet.trainer.clone()).collect::<std::collections::HashSet<_>>();
    assert_eq!(in_play(&shelf), [trainer()].into());
    shelf.select(&g, Some(b.clone()));
    let hidden = shelf.sheet(&g).unwrap().id;
    shelf.select(&g, Some(a));
    shelf.hold(hidden);
    assert_eq!(in_play(&shelf), [trainer(), table.clone()].into());
    let key = model::Chord::from_vks(&[0x70]).unwrap();
    assert!(shelf.rebind(&table, |_| (vec![vec![Some(key)]], vec![vec![]])).is_empty(), "no shown sheet changed");
    assert_eq!(shelf.exact(hidden).unwrap().hotkeys, [[Some(key)]]);
    shelf.release(hidden, &profiles("in-play", false));
    assert_eq!(in_play(&shelf), [trainer()].into());
    shelf.select(&g, Some(b));
    assert_eq!(shelf.rebind(&table, |_| (vec![vec![]], vec![vec![]])), [g]);
}

#[test]
fn a_failed_refresh_keeps_a_copy_stale_and_fails_without_one() {
    let mut shelf = Shelf::default();
    let (g, h, s) = (game("g"), game("h"), game("s"));
    let engine = model::EngineId::new("one").unwrap();
    for id in [&s, &g, &h] {
        shelf.select(id, Some(engine.clone()));
    }
    shelf.put(&s, &engine, sheet(1));
    assert!(shelf.is_current(&s, &engine, &stamp(1)));
    shelf.failed(&s, &engine, Failure::new(FailureKind::Offline));
    assert!(!shelf.is_current(&s, &engine, &stamp(1)));
    assert!(shelf.sheet(&s).is_some_and(|sheet| sheet.stale));
    shelf.put(&g, &engine, sheet(1));
    let held = shelf.sheet(&g).unwrap().id;
    shelf.hold(held);
    shelf.put(&g, &engine, sheet(2));
    assert!(shelf.is_current(&g, &engine, &stamp(2)));
    shelf.failed(&g, &engine, Failure::new(FailureKind::Offline));
    assert!(!shelf.is_current(&g, &engine, &stamp(2)));
    assert!(shelf.sheet(&g).is_some_and(|sheet| sheet.stale));
    shelf.release(held, &profiles("stale", false));
    assert!(shelf.sheet(&g).is_some_and(|sheet| sheet.stale));
    shelf.pending(&h, &engine);
    shelf.failed(&h, &engine, Failure::new(FailureKind::Offline));
    assert!(matches!(shelf.get(&h), Some(Load::Failed(_))));
}

#[test]
fn another_language_outdates_every_copy_shown_or_waiting() {
    let mut shelf = Shelf::default();
    let (g, h) = (game("g"), game("h"));
    let engine = model::EngineId::new("one").unwrap();
    for id in [&g, &h] {
        shelf.select(id, Some(engine.clone()));
        shelf.put(id, &engine, sheet(1));
    }
    let held = shelf.sheet(&h).unwrap().id;
    shelf.hold(held);
    shelf.put(&h, &engine, sheet(2));
    shelf.outdate(Some((&g, &engine)));
    assert!(!shelf.is_current(&g, &engine, &stamp(1)) && shelf.is_current(&h, &engine, &stamp(2)));
    shelf.outdate(None);
    assert!(!shelf.is_current(&h, &engine, &stamp(2)));
    shelf.release(held, &profiles("outdated", false));
    assert!(shelf.sheet(&h).is_some_and(|sheet| sheet.stale && sheet.stamp == stamp(2)));
}

#[test]
fn another_trainer_drops_the_copies_but_a_held_one() {
    let mut shelf = Shelf::default();
    let (g, h) = (game("g"), game("h"));
    let engine = model::EngineId::new("one").unwrap();
    for id in [&g, &h] {
        shelf.select(id, Some(engine.clone()));
        shelf.put(id, &engine, sheet(1));
    }
    let held = shelf.sheet(&h).unwrap().id;
    shelf.hold(held);
    shelf.put(&h, &engine, sheet(2));
    assert!(shelf.forget(&g, &engine) && !shelf.forget(&h, &engine));
    assert!(shelf.get(&g).is_none());
    shelf.drop_unheld();
    assert!(shelf.is_current(&h, &engine, &stamp(1)) && shelf.release(held, &profiles("forgotten", false)).is_none());
}

#[test]
fn a_v1_fold_label_becomes_an_id_and_an_unknown_one_stays() {
    let mut profile = TrainerProfile { folded_labels: ["PLAYER", "PINNED", "GONE"].map(str::to_owned).into(), ..TrainerProfile::default() };
    let mut sheet = sheet_of(1, &profile);
    assert_eq!(sheet.folded, ["player", PINNED].map(str::to_owned).into());
    sheet.toggle_fold("player", &mut profile);
    sheet.restore(&profile);
    assert_eq!((&sheet.folded, &profile.folded), (&[PINNED.to_owned()].into(), &[PINNED.to_owned()].into()));
    assert_eq!(profile.folded_labels, ["GONE".to_owned()].into());
}

#[test]
fn a_child_waits_for_its_parent_and_goes_to_rest_before_it() {
    let child = |id, kind, parent: &str| Cheat { parent: Some(parent.into()), ..cheat(id, kind, Args::default()) };
    let cheats =
        vec![cheat("hook", Kind::Toggle, Args::default()), child("gold", Kind::Number, "hook"), child("orphan", Kind::Toggle, "gone")];
    let mut sheet = sheet_with(cheats, 1, &TrainerProfile::default());
    assert!(sheet.set(1, 5.).is_none() && sheet.values[1] == 0. && sheet.waits(1) && !sheet.waits(0));
    assert_eq!((sheet.parent(1), sheet.parent(2)), (Some(0), None));
    let on: Values = [("hook", 1.), ("gold", 5.), ("orphan", 1.)].map(|(id, value)| (id.to_owned(), value)).into();
    assert_eq!(sheet.changes(&on), [(0, 1.), (1, 5.), (2, 1.)], "parents first");
    let hook = sheet.set(0, 1.).unwrap();
    assert!(sheet.set(1, 5.).is_some() && !sheet.sendable(1, 5.), "its parent's activation not taken yet");
    sheet.answered(0, hook, 1., true);
    assert!(sheet.sendable(1, 5.) && sheet.sendable(2, 0.));
    assert!(sheet.set(2, 1.).is_none(), "a parent not listed never comes");
    assert_eq!(sheet.changes(&sheet.rest(&sheet.live_values())), [(1, 0.), (0, 0.)], "children first");
    sheet.set(0, 0.);
    assert!(!sheet.waits(1), "on, it can still go to rest");
    assert!(sheet.set(1, 0.).is_some(), "to rest without its parent");
    assert!(sheet.waits(1));
}

#[test]
fn a_write_has_no_rest_is_never_kept_and_always_waits_for_its_parent() {
    let once = Args { min: Some(-10.), max: Some(10.), once: true, ..Args::default() };
    let cheats =
        vec![cheat("hook", Kind::Toggle, Args::default()), Cheat { parent: Some("hook".into()), ..cheat("gold", Kind::Number, once) }];
    let mut sheet = sheet_with(cheats, 1, &TrainerProfile::default());
    assert_eq!(sheet.values[1], 0., "starts at zero, not its minimum");
    assert!(sheet.set(1, 0.).is_none(), "even zero waits for the hook");
    let hook = sheet.set(0, 1.).unwrap();
    sheet.answered(0, hook, 1., true);
    let gold = sheet.set(1, 5.).unwrap();
    assert!(sheet.answered(1, gold, 5., true), "a one-time write taken");
    assert!(!sheet.is_live(1) && sheet.active() == 1);
    assert_eq!(sheet.left(), Values::from([("hook".to_owned(), 1.)]), "the write is the game's now");
    assert_eq!(sheet.changes(&sheet.rest(&Values::from([("hook".to_owned(), 1.), ("gold".to_owned(), 5.)]))), [(0, 0.)]);
    assert_eq!((sheet.sent(0), sheet.sent(1)), (None, Some(5.)), "a taken write is sent; a toggle is no write");
    let refused = sheet.set(1, 7.).unwrap();
    assert!(!sheet.answered(1, refused, 7., false));
    assert_eq!(sheet.sent(1), Some(5.), "a refused one leaves the last taken");
    sheet.reset();
    assert_eq!(sheet.sent(1), None, "a new run has sent nothing");
}

#[test]
fn a_refused_value_goes_back_to_the_last_taken_unless_written_since() {
    let mut sheet = sheet(1);
    let on = sheet.set(0, 1.).unwrap();
    sheet.answered(0, on, 1., true);
    let off = sheet.set(0, 0.).unwrap();
    sheet.answered(0, off, 0., false);
    assert_eq!(sheet.values[0], 1., "back to the last taken");
    let (off, on) = (sheet.set(0, 0.).unwrap(), sheet.set(0, 1.).unwrap());
    sheet.answered(0, off, 0., false);
    assert_eq!(sheet.values[0], 1., "written since: kept");
    assert!(sheet.answering(0), "and the newer one still waits");
    sheet.answered(0, on, 1., true);
    assert!(!sheet.answering(0));
    assert_eq!(sheet.left(), Values::from([("god".to_owned(), 1.)]), "a run leaves what was taken");
}

#[test]
fn only_a_cheat_the_source_lets_come_back_is_left_or_restored() {
    let (unkept, once) = (Args { unkept: true, ..Args::default() }, Args { once: true, ..Args::default() });
    let cheats = vec![cheat("god", Kind::Toggle, Args::default()), cheat("speed", Kind::Slider, unkept), cheat("gold", Kind::Number, once)];
    let mut sheet = sheet_with(cheats, 1, &TrainerProfile::default());
    for (index, value) in [(0, 1.), (1, 5.)] {
        let write = sheet.set(index, value).unwrap();
        sheet.answered(index, write, value, true);
    }
    assert_eq!(sheet.live_values().len(), 2, "both are on");
    assert_eq!(sheet.left(), Values::from([("god".to_owned(), 1.)]));
    let kept = Values::from([("god".to_owned(), 1.), ("speed".to_owned(), 5.), ("gold".to_owned(), 1.), ("gone".to_owned(), 1.)]);
    assert_eq!(sheet.restorable(&kept), [(0, 1.)]);
    assert!(sheet.restores(0) && !sheet.restores(1) && !sheet.restores(2));
}

#[test]
fn legacy_collections_do_not_trigger_actions_but_explicit_presses_repeat() {
    let args = Args { once: true, button: Some(model::Apply::Add), options: vec!["A".into(), "B".into()], ..Args::default() };
    let mut sheet = sheet_with(vec![cheat("item", Kind::Selection, args)], 1, &TrainerProfile::default());
    let saved = Values::from([("item".to_owned(), 1.)]);
    assert!(sheet.changes(&saved).is_empty());
    for _ in 0..2 {
        let write = sheet.set(0, 1.).unwrap();
        assert!(sheet.answered(0, write, 1., true));
    }
    assert!(sheet.live_values().is_empty() && sheet.rest(&saved).is_empty());
}

#[test]
fn pin_and_fold_edits_sync_shared_trainer_sheets_without_erasing_other_pins() {
    let two_cheat_sheet = |build| {
        let target = Target { image: None, minimum_age: Duration::ZERO, pick: Pick::Biggest, arguments: None };
        let plan = Plan { target, launch: Launch::User, launch_arguments: None, launch_within: None, rival: None, runner: Arc::new(Idle) };
        let cheats = vec![
            Cheat { category: "player".into(), ..cheat("a", Kind::Toggle, Args::default()) },
            Cheat { category: "world".into(), ..cheat("b", Kind::Toggle, Args::default()) },
        ];
        let trainer = Trainer { cheats, pinned: Vec::new(), location: false, teleport: false, notes: None, version: None, plan };
        Sheet::new(trainer, self::trainer(), stamp(build), &TrainerProfile::default())
    };
    let mut shelf = Shelf::default();
    let (g1, g2) = (game("g1"), game("g2"));
    let engine = model::EngineId::new("one").unwrap();
    for (id, build) in [(&g1, 1), (&g2, 2)] {
        shelf.select(id, Some(engine.clone()));
        shelf.put(id, &engine, two_cheat_sheet(build));
    }
    let mut profile = TrainerProfile::default();
    shelf.sheet(&g1).unwrap().toggle_pins(&[0], &mut profile);
    shelf.sheet(&g2).unwrap().toggle_pins(&[1], &mut profile);
    shelf.restore(&self::trainer(), &profile);
    assert_eq!(profile.pinned.as_ref().unwrap(), &["a".to_owned(), "b".to_owned()].into());
    assert!(shelf.sheet(&g1).unwrap().pinned.contains(&0) && shelf.sheet(&g1).unwrap().pinned.contains(&1));
    assert!(shelf.sheet(&g2).unwrap().pinned.contains(&0) && shelf.sheet(&g2).unwrap().pinned.contains(&1));
}
