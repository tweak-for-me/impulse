use std::{fs, path::PathBuf};

use model::{Args, Kind, Shown};

use super::*;

fn cheat(id: &str, hotkeys: Vec<Option<Chord>>) -> Cheat {
    Cheat {
        id: id.into(),
        key: None,
        name: String::new(),
        category: String::new(),
        category_name: None,
        kind: Kind::Number,
        args: Args::default(),
        hotkeys,
        instructions: None,
        description: None,
        parent: None,
        shown: Shown::default(),
    }
}

fn chord(vks: &[u16]) -> Chord {
    Chord::from_vks(vks).unwrap()
}

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("impulse-bindings-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn slot(trainer: &Ref, cheat: &str, slot: usize) -> Target {
    Target::Cheat { trainer: trainer.clone(), cheat: cheat.into(), slot }
}

#[test]
fn choices_lay_over_the_source_and_survive_a_reload() {
    let dir = dir("reload");
    let paths = Paths::new(dir.clone());
    let mut store = Store::load(&paths);
    let (g, f1) = (Ref::parse("s:g").unwrap(), chord(&[112]));
    let a = cheat("a/b", vec![Some(f1)]);
    assert!(store.enabled());
    assert_eq!(store.slots(&g, &a), [Some(f1), None]);
    store.choose(&slot(&g, "a/b", 0), Choice::Unbound);
    store.choose(&slot(&g, "a/b", 1), Choice::Bound(chord(&[17, 113])));
    store.set_game_only(true);
    store.set_enabled(false);
    let reloaded = Store::load(&paths);
    assert_eq!(reloaded.slots(&g, &a), [None, Some(chord(&[17, 113]))], "a cheat id with a slash reads back");
    assert!(reloaded.game_only() && !reloaded.enabled() && reloaded.chose(&Scope::Trainer(g.clone())));
    store.choose(&slot(&g, "a/b", 0), Choice::Default);
    store.choose(&slot(&g, "a/b", 1), Choice::Default);
    assert!(!Store::load(&paths).chose(&Scope::Trainer(g.clone())), "back to the source's keys is no choice");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_hidden_press_is_kept_per_slot_until_a_reset() {
    let dir = dir("blocks");
    let paths = Paths::new(dir.clone());
    let mut store = Store::load(&paths);
    let g = Ref::parse("s:g").unwrap();
    store.set_blocks(&slot(&g, "a", 1), true);
    store.set_holds(&g, "a", 1, true);
    store.set_holds(&g, "a", 1, false);
    let reloaded = Store::load(&paths);
    assert!(reloaded.flags(&g, "a", 1).block && !reloaded.flags(&g, "a", 0).block);
    assert!(!reloaded.flags(&g, "a", 1).hold, "one flag set leaves the other as it was");
    assert!(reloaded.chose(&Scope::Trainer(g.clone())), "a reset is offered for it");
    store.reset(&Scope::Trainer(g.clone()));
    assert!(!store.flags(&g, "a", 1).any());
    store.set_blocks(&slot(&g, "a", 1), true);
    store.reset_trainers();
    assert!(!store.flags(&g, "a", 1).any());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_reset_brings_the_defaults_back_and_an_unset_turns_them_off() {
    let dir = dir("reset");
    let mut store = Store::load(&Paths::new(dir.clone()));
    let (g, f1, f2) = (Ref::parse("s:g").unwrap(), chord(&[112]), chord(&[113]));
    let a = cheat("a", vec![Some(f1), None]);
    let trainer = Scope::Trainer(g.clone());
    store.choose(&slot(&g, "a", 1), Choice::Bound(f2));
    store.unset(&trainer);
    assert_eq!(store.slots(&g, &a), [None, None], "nothing bound, a newer cheat's default neither");
    assert_eq!(store.slots(&g, &cheat("new", vec![Some(f2)])), [None, None]);
    store.choose(&slot(&g, "a", 0), Choice::Bound(f2));
    assert_eq!(store.slots(&g, &a), [Some(f2), None], "a choice after it binds");
    store.choose(&slot(&g, "a", 0), Choice::Default);
    assert_eq!(store.slots(&g, &a), [Some(f1), None], "the default asked for comes back alone");
    store.reset(&trainer);
    assert_eq!(store.slots(&g, &a), [Some(f1), None]);
    assert!(!store.chose(&trainer));

    store.choose(&slot(&g, "a", 1), Choice::Bound(f2));
    store.reset_trainers();
    assert_eq!(store.slots(&g, &a), [Some(f1), None]);
    assert!(!store.customized());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_overlays_own_key_is_never_without_one() {
    let dir = dir("global");
    let mut store = Store::load(&Paths::new(dir.clone()));
    let overlay = Target::Global(Global::Overlay);
    assert!(!store.choose(&overlay, Choice::Unbound));
    assert!(!store.choose(&overlay, Choice::Bound(chord(&[112]))), "an app's key takes a modifier");
    assert!(store.choose(&overlay, Choice::Bound(chord(&[0xA2, 0x70]))));
    assert_eq!(store.global(Global::Overlay), Key::from_vks([0xA2, 0x70]));
    store.unset(&Scope::Global);
    assert_eq!(store.global(Global::Overlay), Some(Global::Overlay.default_key()));
    assert_eq!(store.global(Global::Minimap), None);
    assert!(store.chose(&Scope::Global));
    store.reset(&Scope::Global);
    assert_eq!(store.global(Global::Minimap), Some(Global::Minimap.default_key()));
    assert!(!store.chose(&Scope::Global));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn clashes_name_both_holders_and_only_include_other_trainers_while_live_together() {
    let dir = dir("clashes");
    let mut store = Store::load(&Paths::new(dir.clone()));
    let (g, h) = (Ref::parse("s:g").unwrap(), Ref::parse("s:h").unwrap());
    let (f1, ctrl_shift_m) = (chord(&[112]), chord(&[0xA2, 0xA0, 0x4D]));
    let cheats = [cheat("a", vec![Some(f1)]), cheat("b", vec![Some(f1), Some(ctrl_shift_m)])];
    let slots: Vec<_> = cheats.iter().map(|cheat| store.slots(&g, cheat)).collect();
    let other = [cheat("c", vec![Some(f1)])];
    let other_slots = [store.slots(&h, &other[0])];
    let added = store.add_value(&g, "a", 3., None);
    store.choose(&added, Choice::Bound(f1));
    let values: Vec<_> = cheats.iter().map(|cheat| store.value_keys(&g, &cheat.id)).collect();
    let mine = |collections| Bound { trainer: &g, cheats: &cheats, slots: &slots, values: &values, collections, live: true };
    let together = |live| {
        let theirs = Bound { trainer: &h, cheats: &other, slots: &other_slots, values: &[Vec::new()], collections: Vec::new(), live };
        store.clashes([mine(Vec::new()), theirs])
    };
    let collection = Target::Collection { trainer: g.clone(), id: 1 };
    let clashes = store.clashes([mine(vec![(1, ctrl_shift_m), (2, chord(&[113]))])]);
    assert_eq!(clashes.of(&collection), [slot(&g, "b", 1), Target::Global(Global::Minimap)], "a collection's key clashes too");
    let clashes = together(false);
    assert_eq!(clashes.of(&slot(&g, "a", 0)), [added.clone(), slot(&g, "b", 0)]);
    assert_eq!(clashes.of(&added), [slot(&g, "a", 0), slot(&g, "b", 0)], "a value key clashes as a slot does");
    assert_eq!(clashes.of(&slot(&g, "b", 1)), [Target::Global(Global::Minimap)], "Ctrl+Shift+M is the minimap's");
    assert_eq!(clashes.of(&Target::Global(Global::Minimap)), [slot(&g, "b", 1)]);
    let sibling = slot(&h, "c", 0);
    assert!(clashes.of(&sibling).is_empty());
    let clashes = together(true);
    assert_eq!(clashes.of(&sibling), [slot(&g, "a", 0), added.clone(), slot(&g, "b", 0)]);
    assert!(clashes.of(&added).contains(&sibling));
    assert!(clashes.of(&slot(&g, "a", 0)).contains(&sibling));

    store.choose(&Target::Global(Global::ZoomIn), Choice::Bound(ctrl_shift_m));
    let clashes = store.clashes([]);
    assert_eq!(clashes.of(&Target::Global(Global::ZoomIn)), [Target::Global(Global::Minimap)]);
    fs::remove_dir_all(&dir).unwrap();
}

/// Each PC takes in the other's document, as a sync round does.
fn exchange(a: &mut Store, b: &mut Store) {
    let (from_a, from_b) = (a.document(), b.document());
    a.merge(&[from_b]).unwrap();
    b.merge(&[from_a]).unwrap();
}

#[test]
fn two_pcs_end_with_the_same_keys_the_later_choice_winning() {
    let (da, db) = (dir("wire-a"), dir("wire-b"));
    let (mut a, mut b) = (Store::load(&Paths::new(da.clone())), Store::load(&Paths::new(db.clone())));
    let g = Ref::parse("s:g").unwrap();
    let x = cheat("x", vec![Some(chord(&[112])), Some(chord(&[113]))]);
    a.choose(&slot(&g, "x", 0), Choice::Bound(chord(&[114])));
    a.choose(&Target::Global(Global::Minimap), Choice::Unbound);
    exchange(&mut a, &mut b);
    assert_eq!(b.slots(&g, &x), [Some(chord(&[114])), Some(chord(&[113]))]);
    assert_eq!(b.global(Global::Minimap), None);
    assert!(!b.merge(&[a.document()]).unwrap(), "what it holds changes nothing");
    assert_eq!(a.document(), b.document(), "the same keys are the same bytes");

    b.choose(&slot(&g, "x", 0), Choice::Default);
    b.set_blocks(&slot(&g, "x", 1), true);
    exchange(&mut a, &mut b);
    assert_eq!(a.slots(&g, &x), [Some(chord(&[112])), Some(chord(&[113]))], "the later choice wins, back to the default too");
    assert!(a.flags(&g, "x", 1).block);
    fs::remove_dir_all(&da).unwrap();
    fs::remove_dir_all(&db).unwrap();
}

#[test]
fn an_unset_on_one_pc_drops_what_the_other_chose_before_it_only() {
    let (da, db) = (dir("unset-a"), dir("unset-b"));
    let (mut a, mut b) = (Store::load(&Paths::new(da.clone())), Store::load(&Paths::new(db.clone())));
    let g = Ref::parse("s:g").unwrap();
    let x = cheat("x", vec![Some(chord(&[112])), Some(chord(&[113]))]);
    b.choose(&slot(&g, "x", 0), Choice::Bound(chord(&[114])));
    exchange(&mut a, &mut b);
    a.unset(&Scope::Trainer(g.clone()));
    a.choose(&slot(&g, "x", 1), Choice::Bound(chord(&[115])));
    exchange(&mut a, &mut b);
    assert_eq!(b.slots(&g, &x), [None, Some(chord(&[115]))]);
    assert_eq!(b.document(), a.document());

    a.reset_trainers();
    exchange(&mut a, &mut b);
    assert_eq!(b.slots(&g, &x), [Some(chord(&[112])), Some(chord(&[113]))], "a reset of every trainer travels too");
    assert!(!b.customized());
    fs::remove_dir_all(&da).unwrap();
    fs::remove_dir_all(&db).unwrap();
}

#[test]
fn a_reset_of_every_trainer_drops_what_it_covers_from_both_pcs() {
    let (da, db) = (dir("floor-a"), dir("floor-b"));
    let (mut a, mut b) = (Store::load(&Paths::new(da.clone())), Store::load(&Paths::new(db.clone())));
    let g = Ref::parse("s:g").unwrap();
    a.choose(&slot(&g, "x", 0), Choice::Bound(chord(&[114])));
    a.unset(&Scope::Trainer(g.clone()));
    exchange(&mut a, &mut b);
    b.reset_trainers();
    b.choose(&slot(&g, "y", 0), Choice::Bound(chord(&[115])));
    exchange(&mut a, &mut b);
    assert_eq!(a.document(), b.document(), "no masked choice is left behind on either");
    assert!(!a.merge(&[a.document(), b.document()]).unwrap(), "taken again, nothing changes");
    assert!(readable(&a.document()).is_ok() && readable(br#"{"v":1}"#).is_err());
    fs::remove_dir_all(&da).unwrap();
    fs::remove_dir_all(&db).unwrap();
}

#[test]
fn a_value_key_is_kept_bound_and_removed_as_one() {
    let dir = dir("values");
    let paths = Paths::new(dir.clone());
    let mut store = Store::load(&paths);
    let (g, f5) = (Ref::parse("s:g").unwrap(), chord(&[116]));
    let trainer = Scope::Trainer(g.clone());
    let added = store.add_value(&g, "a/b", 3., Some(1.));
    assert!(store.chose(&trainer), "an unbound one is a choice a reset clears");
    store.choose(&added, Choice::Bound(f5));
    store.set_blocks(&added, true);
    let Target::Value { id, .. } = added else { unreachable!() };
    let kept = ValueKey { id, value: 3., alternate: Some(1.), chord: Some(f5), block: true };
    assert_eq!(Store::load(&paths).value_keys(&g, "a/b"), [kept]);
    assert!(store.value_keys(&g, "a").is_empty(), "a cheat id's prefix is another cheat");
    store.choose(&added, Choice::Default);
    assert_eq!(store.value_keys(&g, "a/b")[0].chord, None, "it has no default");
    store.remove_value(&added);
    assert!(store.value_keys(&g, "a/b").is_empty() && !store.chose(&trainer));
    assert!(!store.choose(&added, Choice::Bound(f5)), "a removed one takes no keys");
    store.add_value(&g, "a/b", 1., None);
    store.reset(&trainer);
    assert!(store.value_keys(&g, "a/b").is_empty());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_value_key_travels_whole_and_so_does_its_removal() {
    let (da, db) = (dir("values-a"), dir("values-b"));
    let (mut a, mut b) = (Store::load(&Paths::new(da.clone())), Store::load(&Paths::new(db.clone())));
    let (g, f5, f6) = (Ref::parse("s:g").unwrap(), chord(&[116]), chord(&[117]));
    let added = a.add_value(&g, "x", 3., Some(2.));
    a.choose(&added, Choice::Bound(f5));
    exchange(&mut a, &mut b);
    assert_eq!(b.value_keys(&g, "x"), a.value_keys(&g, "x"), "a layer of value keys only travels");
    assert_eq!(b.value_keys(&g, "x")[0].alternate, Some(2.), "the pair travels with it");
    b.set_blocks(&added, true);
    a.choose(&added, Choice::Bound(f6));
    exchange(&mut a, &mut b);
    let key = a.value_keys(&g, "x")[0];
    assert!([(true, Some(f5)), (false, Some(f6))].contains(&(key.block, key.chord)), "one PC's block never meets the other's keys");
    assert_eq!(a.document(), b.document());
    b.remove_value(&added);
    exchange(&mut a, &mut b);
    assert!(a.value_keys(&g, "x").is_empty());
    assert_eq!(a.document(), b.document());
    fs::remove_dir_all(&da).unwrap();
    fs::remove_dir_all(&db).unwrap();
}

fn value_document(v: u32, key: serde_json::Value) -> Vec<u8> {
    serde_json::json!({"v":v,"global":{},"trainers":{"s:g":{"values":{"x":{"1":key}}}},"trainers_since":0}).to_string().into_bytes()
}

#[test]
fn a_value_key_of_an_older_document_reads_as_a_single_set() {
    let dir = dir("values-old");
    let mut store = Store::load(&Paths::new(dir.clone()));
    let g = Ref::parse("s:g").unwrap();
    let old = value_document(2, serde_json::json!({"value":3,"keys":[116],"block":true,"at":5}));
    assert!(store.merge(&[old]).unwrap());
    let key = ValueKey { id: 1, value: 3., alternate: None, chord: Some(chord(&[116])), block: true };
    assert_eq!(store.value_keys(&g, "x"), [key]);
    assert!(!String::from_utf8(store.document()).unwrap().contains("alternate"), "none is not written");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_value_keys_pair_wins_a_tie_and_a_removal_wins_over_it() {
    let (da, db) = (dir("values-tie-a"), dir("values-tie-b"));
    let (mut a, mut b) = (Store::load(&Paths::new(da.clone())), Store::load(&Paths::new(db.clone())));
    let g = Ref::parse("s:g").unwrap();
    let single = value_document(3, serde_json::json!({"value":3,"at":5}));
    let paired = value_document(3, serde_json::json!({"value":3,"alternate":1,"at":5}));
    let removed = value_document(3, serde_json::json!({"value":null,"at":5}));
    a.merge(&[single.clone(), paired.clone()]).unwrap();
    b.merge(&[paired.clone(), single]).unwrap();
    assert_eq!(a.value_keys(&g, "x")[0].alternate, Some(1.), "the same stamp, the pair over the single");
    assert_eq!(a.document(), b.document());
    assert!(a.merge(std::slice::from_ref(&removed)).unwrap());
    b.merge(&[removed, paired]).unwrap();
    assert!(a.value_keys(&g, "x").is_empty());
    assert_eq!(a.document(), b.document());
    fs::remove_dir_all(&da).unwrap();
    fs::remove_dir_all(&db).unwrap();
}

#[test]
fn documents_taken_in_any_order_or_again_give_the_same_bytes() {
    let dirs = [dir("order-1"), dir("order-2"), dir("order-3"), dir("order-4"), dir("order-5")];
    let mut pcs: Vec<Store> = dirs.iter().map(|dir| Store::load(&Paths::new(dir.clone()))).collect();
    let g = Ref::parse("s:g").unwrap();
    pcs[0].unset(&Scope::Trainer(g.clone()));
    let unset = pcs[0].document();
    pcs[1].merge(std::slice::from_ref(&unset)).unwrap();
    pcs[1].reset_trainers();
    let reset = pcs[1].document();
    pcs[2].merge(std::slice::from_ref(&reset)).unwrap();
    pcs[2].choose(&slot(&g, "y", 0), Choice::Bound(chord(&[115])));
    let bound = pcs[2].document();
    pcs[3].merge(&[unset.clone(), reset.clone(), bound.clone()]).unwrap();
    assert!(!pcs[3].merge(&[unset.clone(), reset.clone(), bound.clone()]).unwrap(), "taken again, nothing changes");
    pcs[4].merge(&[unset, bound, reset]).unwrap();
    assert_eq!(pcs[3].document(), pcs[4].document());
    dirs.iter().for_each(|dir| fs::remove_dir_all(dir).unwrap());
}
