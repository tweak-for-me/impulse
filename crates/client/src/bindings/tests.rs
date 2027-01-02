use model::{Args, Kind, Shown};

use super::*;
use crate::storage::temp_paths;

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

fn slot(trainer: &Ref, cheat: &str, slot: usize) -> Target {
    Target::Cheat { trainer: trainer.clone(), cheat: cheat.into(), slot }
}

#[test]
fn choices_lay_over_the_source_and_survive_a_reload() {
    let paths = temp_paths();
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
}

#[test]
fn a_hidden_press_is_kept_per_slot_until_a_reset() {
    let paths = temp_paths();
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
}

#[test]
fn a_reset_brings_the_defaults_back_and_an_unset_turns_them_off() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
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
}

#[test]
fn the_overlays_own_key_is_never_without_one() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
    let overlay = Target::Global(Global::Overlay);
    assert!(!store.choose(&overlay, Choice::Unbound));
    assert!(store.choose(&overlay, Choice::Bound(chord(&[112]))));
    assert!(store.choose(&overlay, Choice::Bound(chord(&[0xA2, 0x70]))));
    assert_eq!(store.global(Global::Overlay).map(Key::chord), Some(chord(&[0xA2, 0x70])));
    store.unset(&Scope::Global);
    assert_eq!(store.global(Global::Overlay), Global::Overlay.default_key());
    assert_eq!(store.global(Global::Minimap), None);
    assert!(store.chose(&Scope::Global));
    store.reset(&Scope::Global);
    assert_eq!(store.global(Global::Minimap), Global::Minimap.default_key());
    assert!(!store.chose(&Scope::Global));
}

#[test]
fn listing_plugin_shortcuts_keeps_native_bindings_in_their_original_format() {
    let paths = temp_paths();
    let global = serde_json::json!({"since":0,"slots":{"overlay":{"keys":{"bound":[17,88,5]},"at":1}}});
    let saved = serde_json::json!({"version":2,"enabled":true,"game_only":true,"global":global,"trainers":{},"trainers_since":0});
    std::fs::write(paths.bindings(), saved.to_string()).unwrap();
    let mut store = Store::load(&paths);
    assert_eq!(store.global(Global::Overlay).map(Key::chord), Some(chord(&[17, 88, 5])));
    store.set_extras(vec!["plugin-a/open".into()]);
    store.set_game_only(true);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&std::fs::read(paths.bindings()).unwrap()).unwrap(), saved);
}

#[test]
fn mixed_shortcuts_survive_reload_and_sync_across_app_actions() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
    let mixed = chord(&[0x11, 0x58, 5]);
    for global in Global::ALL {
        assert!(store.choose(&Target::Global(global), Choice::Bound(mixed)), "{global:?}");
    }
    let mut other = Store::load(&temp_paths());
    other.merge(&[Store::load(&paths).document()]).unwrap();
    for global in Global::ALL {
        assert_eq!(other.global(global).map(Key::chord), Some(mixed), "{global:?}");
    }
    let overlay = Target::Global(Global::Overlay);
    for keys in [&[0x10, 1][..], &[0x11, 2], &[6], &[0x11, 0x0A], &[0x58, 0x59]] {
        assert!(store.choose(&overlay, Choice::Bound(chord(keys))));
        assert_eq!(Store::load(&paths).global(Global::Overlay).map(Key::chord), Some(chord(keys)));
    }
    for click in [1, 2] {
        assert!(!store.choose(&overlay, Choice::Bound(chord(&[click]))));
    }
}

#[test]
fn unknown_globals_travel_but_only_installed_keys_clash() {
    let paths = temp_paths();
    let mut a = Store::load(&paths);
    let mut b = Store::load(&temp_paths());
    let id: Arc<str> = "plugin-a/open".into();
    let extra = Target::Extra(id.clone());
    let minimap = Target::Global(Global::Minimap);
    a.set_extras(vec![id.clone()]);
    assert_eq!(a.extra(&id), None);
    for invalid in [1, 2, 0xA1] {
        assert!(!a.choose(&extra, Choice::Bound(chord(&[invalid]))));
    }
    assert!(a.choose(&extra, Choice::Bound(chord(&[0xA3, 0xA1, 0x4D]))));
    assert!(a.chose(&Scope::Global));
    assert_eq!(a.clashes([])[&extra], std::slice::from_ref(&minimap));
    let saved = Store::load(&paths);
    assert!(!saved.clashes([]).contains_key(&minimap));
    let changed = b.merge_layers(&[saved.document()]).unwrap().unwrap();
    assert!(!changed.native && !changed.trainers && !changed.extras);
    assert_eq!(b.document(), a.document());
    assert!(!b.choose(&extra, Choice::Unbound));
    b.set_extras(vec![id.clone()]);
    assert_eq!(b.extra(&id), Global::Minimap.default_key());
    assert_eq!(b.clashes([])[&minimap], std::slice::from_ref(&extra));
    assert!(a.choose(&extra, Choice::Default));
    let changed = b.merge_layers(&[a.document()]).unwrap().unwrap();
    assert!(changed.extras && !changed.native && !changed.trainers);
    assert!(!b.chose(&Scope::Global));
    for unset in [false, true] {
        assert!(a.choose(&extra, Choice::Bound(chord(&[0x11, 0x0A]))));
        exchange(&mut a, &mut b);
        b.set_extras(vec![]);
        if unset {
            b.unset(&Scope::Global)
        } else {
            b.reset(&Scope::Global)
        }
        exchange(&mut a, &mut b);
        assert_eq!(a.extra(&id), None);
        assert_eq!(a.document(), b.document());
        assert_eq!(a.global(Global::Overlay), Global::Overlay.default_key());
    }
}

#[test]
fn mixed_extras_clash_both_ways_with_each_other_and_a_sheet() {
    let mut store = Store::load(&temp_paths());
    let ids: [Arc<str>; 2] = ["plugin-a/go".into(), "plugin-b/go".into()];
    store.set_extras(ids.to_vec());
    let [a, b] = ids.map(Target::Extra);
    for target in [&a, &b] {
        assert!(store.choose(target, Choice::Bound(chord(&[0x11, 0x58, 5]))));
    }
    let trainer = Ref::parse("s:t").unwrap();
    let cheats = [cheat("c", vec![Some(chord(&[0xA3, 5, 0x58]))])];
    let slots = [store.slots(&trainer, &cheats[0])];
    let held = Bound { trainer: &trainer, cheats: &cheats, slots: &slots, values: &[vec![]], collections: vec![], live: false };
    let clashes = store.clashes([held]);
    let c = slot(&trainer, "c", 0);
    assert_eq!(clashes[&a], [b.clone(), c.clone()]);
    assert_eq!(clashes[&b], [a.clone(), c.clone()]);
    assert_eq!(clashes[&c], [a, b]);
}

#[test]
fn invalid_saved_keys_do_not_turn_into_shorter_hotkeys() {
    let mut layer = Layer::default();
    let action = Global::Minimap;
    let record = Record { keys: Kept::Bound(vec![256, 0x11, 0x58]), at: 1 };
    layer.slots.insert(action.name().into(), record);
    assert_eq!(layer.key(action), None);
}

#[test]
fn editing_keys_are_temporary_and_clash_on_rebind() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
    let focused = Global::FOCUS.map(|action| (action != Global::PinEdit).then_some(action));
    for global in Global::FOCUS {
        assert!(!global.active(Pinning::default()));
        assert_eq!(global.active(Pinning { focused, ..Pinning::default() }), global != Global::PinEdit);
    }
    for global in Global::EDIT {
        let now = Pinning { aiming: true, wheel: true, ..Pinning::default() };
        assert!(!global.active(now) && global.active(Pinning { editing: true, ..Pinning::default() }));
        assert_eq!(global.active(Pinning { editing: true, ..now }), global == Global::PinCancel);
    }
    assert!(!store.choose(&Target::Global(Global::PinCancel), Choice::Unbound));
    let left = Target::Global(Global::PinLeft);
    assert!(store.choose(&left, Choice::Bound(chord(&[4]))));
    for keys in [&[0x0A][..], &[0x11, 0x58, 0x0B]] {
        for hold in [Global::PinWheel, Global::PinFast] {
            assert!(!store.choose(&Target::Global(hold), Choice::Bound(chord(keys))), "a notch cannot be held");
        }
    }
    assert!(store.choose(&left, Choice::Bound(chord(&[0x27]))));
    let clashes = Store::load(&paths).clashes([]);
    assert_eq!(clashes[&left], [Target::Global(Global::PinRight)]);
}

#[test]
fn every_default_is_a_key_its_own_hotkey_takes() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
    for global in Global::ALL {
        let default = global.default_key();
        assert_eq!(store.global(global), default, "{global:?}");
        let Some(key) = default else { continue };
        assert!(store.choose(&Target::Global(global), Choice::Bound(key.chord())), "{global:?}");
        assert_eq!(Store::load(&paths).global(global), default, "{global:?}");
    }
    assert!(!store.choose(&Target::Global(Global::PinLeft), Choice::Bound(chord(&[0xA0]))), "a modifier is only Faster's");
}

#[test]
fn faster_clashes_on_either_shift_until_it_has_another_key() {
    let mut store = Store::load(&temp_paths());
    let trainer = Ref::parse("s:t").unwrap();
    let faster = Target::Global(Global::PinFast);
    let clashes = |store: &Store, vk: u16| {
        let (cheats, slots) = ([cheat("c", Vec::new())], [vec![Some(chord(&[vk]))]]);
        let bound = Bound { trainer: &trainer, cheats: &cheats, slots: &slots, values: &[Vec::new()], collections: Vec::new(), live: true };
        store.clashes([bound]).get(&faster).map_or(0, Vec::len)
    };
    assert_eq!([0xA0, 0xA1].map(|vk| clashes(&store, vk)), [1, 1]);
    assert!(store.choose(&faster, Choice::Bound(chord(&[b'Q'.into()]))));
    assert_eq!([0xA0, 0xA1].map(|vk| clashes(&store, vk)), [0, 0]);
    assert!(store.choose(&faster, Choice::Default));
    assert_eq!([0xA0, 0xA1].map(|vk| clashes(&store, vk)), [1, 1]);
}

#[test]
fn the_key_that_puts_a_pin_may_be_a_lone_one_and_fires_as_the_player_runs() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
    let put = Target::Global(Global::PinPut);
    let fires = |store: &Store| store.global(Global::PinPut).map(Trigger::of);
    assert_eq!(fires(&store), Some(Trigger::Chord(chord(&[2]))));
    for lone in [4, 70] {
        assert!(store.choose(&put, Choice::Bound(chord(&[lone]))));
        assert_eq!(fires(&Store::load(&paths)), Some(Trigger::Chord(chord(&[lone]))));
    }
    // With the right Ctrl: the left one fires it too.
    assert!(store.choose(&put, Choice::Bound(chord(&[0xA3, 2]))));
    for ctrl in [0xA2, 0xA3] {
        assert_eq!(fires(&store).unwrap().pressed(2, |vk| vk == ctrl || vk == 2), Some(2));
    }
    assert!(!store.choose(&put, Choice::Unbound));
    assert!(store.choose(&Target::Global(Global::PinThere), Choice::Bound(chord(&[4]))));
}

#[test]
fn clashes_name_both_holders_and_only_include_other_trainers_while_live_together() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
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
    assert_eq!(clashes[&collection], [slot(&g, "b", 1), Target::Global(Global::Minimap)], "a collection's key clashes too");
    let clashes = together(false);
    assert_eq!(clashes[&slot(&g, "a", 0)], [added.clone(), slot(&g, "b", 0)]);
    assert_eq!(clashes[&added], [slot(&g, "a", 0), slot(&g, "b", 0)], "a value key clashes as a slot does");
    assert_eq!(clashes[&slot(&g, "b", 1)], [Target::Global(Global::Minimap)], "Ctrl+Shift+M is the minimap's");
    assert_eq!(clashes[&Target::Global(Global::Minimap)], [slot(&g, "b", 1)]);
    let sibling = slot(&h, "c", 0);
    assert!(!clashes.contains_key(&sibling));
    let clashes = together(true);
    assert_eq!(clashes[&sibling], [slot(&g, "a", 0), added.clone(), slot(&g, "b", 0)]);
    assert!(clashes[&added].contains(&sibling));
    assert!(clashes[&slot(&g, "a", 0)].contains(&sibling));

    store.choose(&Target::Global(Global::ZoomIn), Choice::Bound(ctrl_shift_m));
    let clashes = store.clashes([]);
    assert_eq!(clashes[&Target::Global(Global::ZoomIn)], [Target::Global(Global::Minimap)]);
}

/// Each PC takes in the other's document, as a sync round does.
fn exchange(a: &mut Store, b: &mut Store) {
    let (from_a, from_b) = (a.document(), b.document());
    a.merge(&[from_b]).unwrap();
    b.merge(&[from_a]).unwrap();
}

#[test]
fn two_pcs_end_with_the_same_keys_the_later_choice_winning() {
    let (paths_a, paths_b) = (temp_paths(), temp_paths());
    let (mut a, mut b) = (Store::load(&paths_a), Store::load(&paths_b));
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
}

#[test]
fn an_unset_on_one_pc_drops_what_the_other_chose_before_it_only() {
    let (paths_a, paths_b) = (temp_paths(), temp_paths());
    let (mut a, mut b) = (Store::load(&paths_a), Store::load(&paths_b));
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
}

#[test]
fn a_reset_of_every_trainer_drops_what_it_covers_from_both_pcs() {
    let (paths_a, paths_b) = (temp_paths(), temp_paths());
    let (mut a, mut b) = (Store::load(&paths_a), Store::load(&paths_b));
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
}

#[test]
fn a_value_key_is_kept_bound_and_removed_as_one() {
    let paths = temp_paths();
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
}

#[test]
fn a_value_key_travels_whole_and_so_does_its_removal() {
    let (paths_a, paths_b) = (temp_paths(), temp_paths());
    let (mut a, mut b) = (Store::load(&paths_a), Store::load(&paths_b));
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
}

fn value_document(v: u32, key: serde_json::Value) -> Vec<u8> {
    serde_json::json!({"v":v,"global":{},"trainers":{"s:g":{"values":{"x":{"1":key}}}},"trainers_since":0}).to_string().into_bytes()
}

#[test]
fn a_value_key_of_an_older_document_reads_as_a_single_set() {
    let paths = temp_paths();
    let mut store = Store::load(&paths);
    let g = Ref::parse("s:g").unwrap();
    let old = value_document(2, serde_json::json!({"value":3,"keys":[116],"block":true,"at":5}));
    assert!(store.merge(&[old]).unwrap());
    let key = ValueKey { id: 1, value: 3., alternate: None, chord: Some(chord(&[116])), block: true };
    assert_eq!(store.value_keys(&g, "x"), [key]);
    assert!(!String::from_utf8(store.document()).unwrap().contains("alternate"), "none is not written");
}

#[test]
fn a_value_keys_pair_wins_a_tie_and_a_removal_wins_over_it() {
    let (paths_a, paths_b) = (temp_paths(), temp_paths());
    let (mut a, mut b) = (Store::load(&paths_a), Store::load(&paths_b));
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
}

#[test]
fn documents_taken_in_any_order_or_again_give_the_same_bytes() {
    let folders = [(); 5].map(|()| temp_paths());
    let mut pcs: Vec<Store> = folders.iter().map(|paths| Store::load(paths)).collect();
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
}
