mod values;

use serde_json::{Value, json};

use super::{place::NOTES, *};
use crate::texts::UNGROUPED;

/// Records as `rpc.lua` reports them, the fields a test leaves out at CE's defaults; a script says `hook` itself.
fn records(list: Value) -> Records {
    let full = list.as_array().unwrap().iter().map(|record| {
        let mut full = json!({ "name": "", "kind": "vtByte", "group": false, "hook": false, "switches": false, "hides": false,
                               "lua": false, "hex": false, "signed": false });
        full.as_object_mut().unwrap().extend(record.as_object().unwrap().clone());
        full
    });
    Records { list: full.map(|record| serde_json::from_value(record).unwrap()).collect(), script: false }
}

fn mapped(list: Value) -> Mapped {
    map(&records(list), false)
}

fn cheat<'a>(mapped: &'a Mapped, id: &str) -> &'a Cheat {
    mapped.cheats.iter().find(|cheat| cheat.id == id).unwrap_or_else(|| panic!("no cheat {id}"))
}

fn shift(vk: u16) -> Option<Chord> {
    Chord::from_vks(&[16, vk])
}

#[test]
fn a_hook_is_a_toggle_in_its_groups_category() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Combat", "group": true },
        { "id": 2, "name": "God mode", "parent": 1, "kind": "vtAutoAssembler", "hook": true,
          "hotkeys": [{ "id": 0, "action": "mrhToggleActivation", "keys": [16, 49] }] },
    ]));
    assert_eq!(mapped.cheats.len(), 1, "a plain group is a category, not a row");
    let god = cheat(&mapped, "2");
    assert_eq!((god.kind, god.key.as_deref(), god.category.as_str()), (Kind::Toggle, Some("2"), "1"));
    assert_eq!(god.category_name, Some(Text::Plain("Combat".into())));
    assert_eq!((god.hotkeys.clone(), god.parent.clone()), (vec![shift(49)], None));
    assert_eq!(mapped.bindings["2"], Binding::Active(2));
}

#[test]
fn nested_groups_name_the_category_outer_first() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Classes", "group": true },
        { "id": 2, "name": "Scout", "parent": 1, "group": true },
        { "id": 3, "name": "Hook", "parent": 2, "kind": "vtAutoAssembler", "hook": true },
        { "id": 4, "name": "Loose", "kind": "vtAutoAssembler", "hook": true },
    ]));
    let hook = cheat(&mapped, "3");
    assert_eq!((hook.category.as_str(), hook.category_name.clone()), ("2", Some(Text::Plain("Classes / Scout".into()))));
    let loose = cheat(&mapped, "4");
    assert_eq!((loose.category.as_str(), loose.category_name.clone()), ("", Some(text(UNGROUPED))));
}

#[test]
fn a_group_that_switches_its_records_is_one_toggle() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Infinite shroud", "group": true,
          "hook": true, "switches": true, "hides": true },
        { "id": 2, "name": "Inside", "parent": 1, "kind": "vtAutoAssembler", "hook": true },
        { "id": 3, "name": "No recoil", "group": true, "hook": true, "switches": true },
        { "id": 4, "name": "Up and down", "parent": 3, "kind": "vtAutoAssembler", "hook": true },
        { "id": 5, "name": "Recoil", "parent": 4, "kind": "vtDword" },
        { "id": 6, "name": "Spread", "parent": 3, "kind": "vtDword" },
    ]));
    let ids: Vec<&str> = mapped.cheats.iter().map(|cheat| cheat.id.as_str()).collect();
    assert_eq!(ids, ["1", "3", "5", "5/freeze", "6"], "hidden children are not listed, switched ones have no toggle");
    assert_eq!((cheat(&mapped, "1").kind, &mapped.bindings["1"]), (Kind::Toggle, &Binding::Active(1)));
    assert_eq!([cheat(&mapped, "5").parent.as_deref(), cheat(&mapped, "6").parent.as_deref()], [Some("3"); 2]);
}

#[test]
fn a_value_ce_would_run_as_lua_is_never_sent() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Mode", "kind": "vtDword", "choices": [{ "value": "1", "name": "On" }, { "value": "[os.exit()]", "name": "Off" }] },
        { "id": 2, "name": "Gold", "kind": "vtDword", "hex": true, "hotkeys": [
            { "id": 0, "action": "mrhSetValue", "value": "1+os.exit()" },
            { "id": 1, "action": "mrhSetValue", "value": "-FF" },
        ] },
    ]));
    let ids: Vec<&str> = mapped.cheats.iter().map(|cheat| cheat.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "2/freeze", "2/hotkey/1"]);
    assert_eq!((cheat(&mapped, "1").kind, cheat(&mapped, "1").key.clone()), (Kind::Unknown, None));
}

#[test]
fn a_hooks_value_is_a_number_its_freeze_and_its_presets() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Dig size multiplier", "kind": "vtAutoAssembler", "hook": true },
        { "id": 2, "name": "Dig size", "parent": 1, "kind": "vtSingle", "hotkeys": [
            { "id": 0, "action": "mrhToggleActivation", "keys": [16, 54] },
            { "id": 1, "action": "mrhSetValue", "keys": [16, 54], "value": "300" },
        ] },
        { "id": 3, "name": "Extraction timer", "parent": 1, "kind": "vtSingle", "hotkeys": [
            { "id": 0, "action": "mrhToggleActivation", "keys": [16, 49], "name": "Freeze Timer" },
            { "id": 1, "action": "mrhSetValue", "keys": [16, 50], "value": "0", "name": "Set To 0" },
        ] },
    ]));
    let ids: Vec<&str> = mapped.cheats.iter().map(|cheat| cheat.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "2/freeze", "2/hotkey/1", "3", "3/freeze", "3/hotkey/1"]);
    let size = cheat(&mapped, "2");
    assert_eq!((size.kind, size.parent.as_deref(), size.args.min), (Kind::Number, Some("1"), None));
    assert!(size.args.once && size.args.button.is_some() && size.hotkeys.is_empty(), "typed, then written once");
    assert_eq!(mapped.bindings["2"], Binding::Value { record: 2, float: true, hex: false });
    let frozen = cheat(&mapped, "2/freeze");
    assert_eq!((frozen.kind, frozen.name.as_str(), frozen.parent.as_deref()), (Kind::Toggle, "Freeze Dig size", Some("1")));
    assert_eq!((frozen.hotkeys.clone(), &mapped.bindings["2/freeze"]), (vec![shift(54)], &Binding::Active(2)));
    let preset = cheat(&mapped, "2/hotkey/1");
    assert_eq!((preset.kind, preset.name.as_str(), preset.hotkeys.clone()), (Kind::Button, "Dig size = 300", vec![shift(54)]));
    assert_eq!(mapped.bindings["2/hotkey/1"], Binding::Hotkey { record: 2, hotkey: 1 });
    assert_eq!((cheat(&mapped, "3/freeze").name.as_str(), cheat(&mapped, "3/hotkey/1").name.as_str()), ("Freeze Timer", "Set To 0"));
}

#[test]
fn a_number_holds_what_its_type_holds() {
    let mapped = mapped(json!([
        { "id": 1, "kind": "vtByte" },
        { "id": 2, "kind": "vtWord", "signed": true },
        { "id": 3, "kind": "vtDword", "hex": true },
        { "id": 4, "kind": "vtQword", "signed": true },
        { "id": 5, "kind": "vtDouble" },
        { "id": 6, "kind": "vtSingle", "hex": true },
    ]));
    let span = |id| (cheat(&mapped, id).args.min, cheat(&mapped, id).args.max, cheat(&mapped, id).args.step);
    assert_eq!(span("1"), (Some(0.), Some(255.), Some(1.)));
    assert_eq!(span("2"), (Some(-32768.), Some(32767.), Some(1.)));
    assert_eq!(span("3"), (Some(0.), Some(4_294_967_295.), Some(1.)));
    let exact = 2f64.powi(53);
    assert_eq!(span("4"), (Some(-exact), Some(exact), Some(1.)), "within what an f64 holds exactly");
    assert_eq!(span("5"), (None, None, None));
    assert_eq!(mapped.bindings["3"], Binding::Value { record: 3, float: false, hex: true });
    assert_eq!(cheat(&mapped, "6").kind, Kind::Unknown, "CE writes a float shown in hex as a double's bits");
}

#[test]
fn step_keys_are_buttons_ce_runs_on_the_games_value() {
    let mapped = mapped(json!([{ "id": 1, "name": "Credits", "kind": "vtDword", "hex": true, "hotkeys": [
        { "id": 0, "action": "mrhDecreaseValue", "keys": [37], "value": "10" },
        { "id": 1, "action": "mrhIncreaseValue", "keys": [39], "value": "10", "name": "More credits" },
    ] }]));
    let ids: Vec<&str> = mapped.cheats.iter().map(|cheat| cheat.id.as_str()).collect();
    assert_eq!(ids, ["1", "1/freeze", "1/hotkey/0", "1/hotkey/1"]);
    let names = [cheat(&mapped, "1/hotkey/0"), cheat(&mapped, "1/hotkey/1")].map(|button| (button.name.as_str(), button.hotkeys.clone()));
    assert_eq!(names, [("Credits - 10", vec![Chord::from_vks(&[37])]), ("More credits", vec![Chord::from_vks(&[39])])]);
    assert_eq!(mapped.bindings["1/hotkey/0"], Binding::Hotkey { record: 1, hotkey: 0 });
}

#[test]
fn a_list_is_a_selection_of_its_names() {
    let mapped = mapped(json!([{ "id": 1, "name": "Speed", "kind": "vtDword", "hotkeys": [
        { "id": 0, "action": "mrhIncreaseValue", "keys": [39], "value": "1" },
    ], "choices": [{ "value": "1", "name": "Normal" }, { "value": "2", "name": "Fast" }] }]));
    let speed = cheat(&mapped, "1");
    assert_eq!((speed.kind, speed.args.options.clone()), (Kind::Selection, vec!["Normal".to_owned(), "Fast".into()]));
    assert!(speed.args.once && speed.hotkeys.is_empty(), "CE's step keys add to the value, never move along the list");
    assert_eq!(mapped.bindings["1"], Binding::Choice { record: 1, values: vec!["1".into(), "2".into()] });
    assert_eq!(cheat(&mapped, "1/hotkey/0").name, "Speed + 1");
    assert!(mapped.bindings.contains_key("1/freeze"));
}

#[test]
fn what_needs_lua_or_holds_no_value_is_listed_and_never_set() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Compact view", "kind": "vtAutoAssembler", "hook": true, "lua": true },
        { "id": 2, "name": "Its value", "parent": 1, "kind": "vtDword" },
        { "id": 3, "name": "Player stats", "kind": "vtCustom" },
    ]));
    for id in ["1", "3"] {
        let unknown = cheat(&mapped, id);
        assert_eq!((unknown.kind, unknown.key.clone()), (Kind::Unknown, None));
        assert!(!mapped.bindings.contains_key(id));
    }
    assert_eq!(cheat(&mapped, "2").parent.as_deref(), Some("1"), "waits on a hook that never runs");
}

#[test]
fn a_group_that_would_switch_a_lua_script_on_is_never_set() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Shroud", "group": true, "hook": true, "switches": true },
        { "id": 2, "name": "Inner", "parent": 1, "group": true, "hook": true, "switches": true },
        { "id": 3, "name": "Script", "parent": 2, "kind": "vtAutoAssembler", "hook": true, "lua": true },
        { "id": 4, "name": "Plain", "group": true },
        { "id": 5, "name": "Other", "parent": 4, "kind": "vtAutoAssembler", "hook": true, "lua": true },
    ]));
    let ids: Vec<&str> = mapped.cheats.iter().map(|cheat| cheat.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "3", "5"], "a group that switches nothing stays a category");
    assert!(mapped.cheats.iter().all(|cheat| cheat.kind == Kind::Unknown && cheat.key.is_none()));
    assert!(mapped.bindings.is_empty());
    assert_eq!((cheat(&mapped, "3").parent.as_deref(), cheat(&mapped, "5").category.as_str()), (Some("1"), "4"));
}

#[test]
fn a_freeze_that_lets_the_value_move_is_left_unbound() {
    let mapped = mapped(json!([{ "id": 1, "kind": "vtDword", "hotkeys": [
        { "id": 0, "action": "mrhToggleActivationAllowIncrease", "keys": [49] },
    ] }]));
    assert_eq!(cheat(&mapped, "1/freeze").hotkeys, [None]);
}

#[test]
fn a_repeated_id_is_its_first_record() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Category", "group": true },
        { "id": 2, "name": "Value", "parent": 1, "kind": "vtDword", "hotkeys": [
            { "id": 1, "action": "mrhSetValue", "value": "10" },
            { "id": 1, "action": "mrhSetValue", "value": "20" },
            { "id": 3, "action": "mrhSetValue", "value": "[os.exit()]" },
            { "id": 3, "action": "mrhSetValue", "value": "30" },
        ] },
        { "id": 1, "name": "Hook", "kind": "vtAutoAssembler", "hook": true },
    ]));
    let value = cheat(&mapped, "2");
    assert_eq!((value.parent.clone(), value.category.as_str()), (None, "1"));
    let presets: Vec<&Cheat> = mapped.cheats.iter().filter(|cheat| cheat.kind == Kind::Button).collect();
    assert_eq!((presets.len(), &mapped.bindings["2/hotkey/1"]), (1, &Binding::Hotkey { record: 2, hotkey: 1 }));
    assert!(!mapped.bindings.contains_key("2/hotkey/3"), "CE runs the first of an id, not a plain number here");
}

#[test]
fn names_read_in_our_fonts() {
    let mapped = mapped(json!([
        { "id": 1, "name": "𝘾𝙊𝙈𝙋𝘼𝘾𝙏 𝙈𝙊𝘿𝙀", "kind": "vtAutoAssembler", "hook": true },
        { "id": 2, "name": "  ", "kind": "vtAutoAssembler", "hook": true },
        { "id": 2, "name": "again", "kind": "vtAutoAssembler", "hook": true },
    ]));
    let names: Vec<&str> = mapped.cheats.iter().map(|cheat| cheat.name.as_str()).collect();
    assert_eq!(names, ["COMPACT MODE", "#2"], "a repeated id is listed once");
}

#[test]
fn record_and_group_titles_drop_only_decorative_edges() {
    let mapped = mapped(json!([
        { "id": 1, "name": "  ＝＝＝ Scripts Table ==== ", "group": true },
        { "id": 2, "name": "----[DEV] World", "group": true, "parent": 1 },
        { "id": 3, "name": "<<<< Time === Speed >>>>", "hook": true, "parent": 2 },
        { "id": 4, "name": "-10% / #2 ---", "hook": true },
        { "id": 5, "name": "#2 <Test>", "hook": true },
        { "id": 6, "name": "====", "hook": true },
        { "id": 7, "name": "*** Script ***", "hook": true, "lua": true },
    ]));
    let row = cheat(&mapped, "3");
    assert_eq!(row.name, "Time === Speed");
    assert_eq!(row.category_name, Some(Text::Plain("Scripts Table / [DEV] World".into())));
    assert_eq!(row.shown.groups, [("1".into(), "Scripts Table".into()), ("2".into(), "[DEV] World".into())]);
    assert_eq!(cheat(&mapped, "4").name, "-10% / #2");
    assert_eq!(cheat(&mapped, "5").name, "#2 <Test>");
    assert_eq!(cheat(&mapped, "6").name, "====");
    assert_eq!(cheat(&mapped, "7").name, "Script");
    assert_eq!(mapped.lua, ["*** Script ***"]);
}

#[test]
fn the_groups_shown_are_every_plain_group_above_outer_first() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Classes", "group": true },
        { "id": 2, "name": "Scout", "parent": 1, "group": true },
        { "id": 3, "name": "Hook", "parent": 2, "kind": "vtAutoAssembler", "hook": true },
        { "id": 4, "name": "Inner", "parent": 3, "group": true },
        { "id": 5, "name": "Value", "parent": 4, "kind": "vtDword" },
    ]));
    let groups = |id| cheat(&mapped, id).shown.groups.clone();
    let above = vec![("1".to_owned(), "Classes".to_owned()), ("2".to_owned(), "Scout".to_owned())];
    assert_eq!(groups("3"), above);
    let full = [above.clone(), vec![("4".to_owned(), "Inner".to_owned())]].concat();
    assert_eq!((cheat(&mapped, "5").parent.as_deref(), groups("5")), (Some("3"), full));
}

#[test]
fn a_record_with_no_hook_shows_all_its_groups() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Classes", "group": true },
        { "id": 2, "name": "Scout", "parent": 1, "group": true },
        { "id": 3, "name": "Value", "parent": 2, "kind": "vtDword" },
        { "id": 4, "name": "Loose", "kind": "vtDword" },
    ]));
    let names: Vec<&str> = cheat(&mapped, "3").shown.groups.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!((names, cheat(&mapped, "3").category.as_str()), (["Classes", "Scout"].to_vec(), "2"));
    assert!(cheat(&mapped, "4").shown.groups.is_empty());
}

#[test]
fn actions_name_their_value_with_the_tables_label_or_a_default() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Dig size", "kind": "vtSingle", "hotkeys": [
            { "id": 0, "action": "mrhToggleActivation" },
            { "id": 1, "action": "mrhSetValue", "value": "300" },
            { "id": 2, "action": "mrhIncreaseValue", "value": "10" },
        ] },
        { "id": 2, "name": "Timer", "kind": "vtSingle", "hotkeys": [
            { "id": 0, "action": "mrhToggleActivation", "name": "Freeze Timer" },
            { "id": 1, "action": "mrhSetValue", "value": "0", "name": "Set To 0" },
        ] },
    ]));
    let action = |id: &str| cheat(&mapped, id).shown.action.clone();
    let on = |value: &str, label: Text| Some((value.to_owned(), label));
    assert_eq!(action("1/freeze"), on("1", text(FREEZE)));
    assert_eq!(action("1/hotkey/1"), on("1", Text::Plain("= 300".into())));
    assert_eq!(action("1/hotkey/2"), on("1", Text::Plain("+ 10".into())));
    assert_eq!(action("2/freeze"), on("2", Text::Plain("Freeze Timer".into())));
    assert_eq!(action("2/hotkey/1"), on("2", Text::Plain("Set To 0".into())));
    assert_eq!(action("1"), None);
}

#[test]
fn an_unsupported_cheat_says_what_it_is() {
    let mapped = mapped(json!([
        { "id": 1, "kind": "vtAutoAssembler", "hook": true, "lua": true },
        { "id": 5, "kind": "vtSingle", "hex": true },
        { "id": 6, "kind": "vtDword", "choices": [{ "value": "[1]", "name": "One" }] },
        { "id": 8, "kind": "vtCustom" },
        { "id": 7, "kind": "vtByte" },
    ]));
    let word = |id| cheat(&mapped, id).shown.unsupported.clone();
    assert_eq!([word("1"), word("6")], [Some(text(UNSUPPORTED_LUA)), Some(text(UNSUPPORTED_LUA))], "a value CE would run as Lua too");
    assert_eq!([word("5"), word("8")], [Some(text(UNSUPPORTED_OTHER)), Some(text(UNSUPPORTED_OTHER))]);
    assert_eq!(word("7"), None, "a number is set");
}

#[test]
fn a_trusted_tables_lua_records_map_as_the_rest_and_are_named_either_way() {
    let list = json!([
        { "id": 1, "name": "Compact view", "kind": "vtAutoAssembler", "hook": true, "lua": true,
          "hotkeys": [{ "id": 0, "action": "mrhToggleActivation", "keys": [16, 49] }] },
        { "id": 2, "name": "Its value", "parent": 1, "kind": "vtDword" },
        { "id": 3, "name": "Player stats", "kind": "vtCustom" },
    ]);
    let kept = mapped(list.clone());
    assert_eq!((cheat(&kept, "1").kind, kept.lua.clone()), (Kind::Unknown, vec!["Compact view".to_owned()]));
    let trusted = map(&records(list), true);
    let hook = cheat(&trusted, "1");
    assert_eq!((hook.kind, hook.key.as_deref(), hook.hotkeys.clone()), (Kind::Toggle, Some("1"), vec![shift(49)]));
    assert_eq!(trusted.bindings["1"], Binding::Active(1));
    assert_eq!(cheat(&trusted, "2").kind, Kind::Number);
    assert_eq!(cheat(&trusted, "3").kind, Kind::Unknown, "what no trust maps stays listed");
    assert_eq!(trusted.lua, kept.lua);
}

fn group_ids(mapped: &Mapped, id: &str) -> Vec<(String, String)> {
    cheat(mapped, id).shown.groups.clone()
}

#[test]
fn leaf_group_notes_are_the_instructions_of_their_cheat() {
    let mapped = mapped(json!([
        { "id": 1, "name": "God mode", "kind": "vtAutoAssembler", "hook": true },
        { "id": 2, "name": "Use in a match only", "parent": 1, "group": true },
        { "id": 3, "name": "-----", "parent": 1, "group": true },
        { "id": 4, "name": "  ", "parent": 1, "group": true },
        { "id": 5, "name": "WARNING: may crash", "parent": 1, "group": true },
        { "id": 6, "name": "Gold", "parent": 1, "kind": "vtDword" },
        { "id": 7, "name": "Other", "kind": "vtAutoAssembler", "hook": true },
    ]));
    assert_eq!(cheat(&mapped, "1").instructions.as_deref(), Some("Use in a match only | WARNING: may crash"));
    assert_eq!((cheat(&mapped, "6").instructions.clone(), cheat(&mapped, "7").instructions.clone()), (None, None));
    assert_eq!(mapped.cheats.len(), 4, "a note is no cheat");
}

#[test]
fn notes_under_hidden_children_and_long_notes_are_cut() {
    let long = "x".repeat(2 * NOTES);
    let mapped = mapped(json!([
        { "id": 1, "name": "Hook", "kind": "vtAutoAssembler", "hook": true, "hides": true },
        { "id": 2, "name": "Hidden note", "parent": 1, "group": true },
        { "id": 3, "name": "Loud", "kind": "vtAutoAssembler", "hook": true },
        { "id": 4, "name": long, "parent": 3, "group": true },
    ]));
    assert_eq!(cheat(&mapped, "1").instructions, None);
    assert_eq!(cheat(&mapped, "3").instructions.as_ref().map(String::len), Some(NOTES));
}

#[test]
fn blocks_between_divider_lines_are_numbered_subgroups() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Items", "group": true },
        { "id": 2, "name": "-----", "parent": 1, "group": true },
        { "id": 3, "name": "Amount", "parent": 1, "kind": "vtDword" },
        { "id": 4, "name": "Durability", "parent": 1, "kind": "vtDword" },
        { "id": 5, "name": "-----", "parent": 1, "group": true },
        { "id": 6, "name": "-----", "parent": 1, "group": true },
        { "id": 7, "name": "Amount", "parent": 1, "kind": "vtDword" },
        { "id": 8, "name": "Durability", "parent": 1, "kind": "vtDword" },
        { "id": 9, "name": "-----", "parent": 1, "group": true },
    ]));
    for (ids, divider, label) in [(["3", "4"], "2", "01"), (["7", "8"], "6", "02")] {
        for id in ids {
            let shown = &cheat(&mapped, id).shown;
            assert_eq!(shown.groups, [("1".into(), "Items".into())]);
            assert_eq!(shown.block, Some((format!("{divider}/block"), label.into())));
        }
    }
    assert_eq!(mapped.cheats.len(), 8, "dividers and blocks are no cheats");
    assert!(cheat(&mapped, "3").category == "1" && mapped.bindings.len() == 8);
    assert_eq!(mapped.bindings["3"], Binding::Value { record: 3, float: false, hex: false });
}

#[test]
fn one_block_or_none_is_no_subgroup_and_a_note_is_no_divider() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Items", "group": true },
        { "id": 2, "name": "-----", "parent": 1, "group": true },
        { "id": 3, "name": "Amount", "parent": 1, "kind": "vtDword" },
        { "id": 4, "name": "-----", "parent": 1, "group": true },
        { "id": 5, "name": "Note", "parent": 1, "group": true },
        { "id": 6, "name": "Other", "group": true },
        { "id": 7, "name": "Value", "parent": 6, "kind": "vtDword" },
    ]));
    for id in ["3", "7"] {
        assert_eq!(group_ids(&mapped, id).len(), 1);
        assert!(cheat(&mapped, id).shown.block.is_none());
    }
}

#[test]
fn top_level_blocks_leave_the_ungrouped_category_intact() {
    let mapped = mapped(json!([
        { "id": 1, "name": "-----", "group": true },
        { "id": 2, "name": "First", "kind": "vtDword" },
        { "id": 3, "name": "-----", "group": true },
        { "id": 4, "name": "Second", "kind": "vtDword" },
    ]));
    for id in ["2", "4"] {
        let value = cheat(&mapped, id);
        assert_eq!(value.category_name, Some(text(UNGROUPED)));
        assert!(value.shown.groups.is_empty() && value.shown.block.is_some());
    }
}

#[test]
fn blocks_under_a_hook_nest_in_the_full_path_and_leave_activation_alone() {
    let mapped = mapped(json!([
        { "id": 1, "name": "Slots", "group": true },
        { "id": 2, "name": "Hook", "parent": 1, "kind": "vtAutoAssembler", "hook": true },
        { "id": 3, "name": "", "parent": 2, "group": true },
        { "id": 4, "name": "Amount", "parent": 2, "kind": "vtDword" },
        { "id": 5, "name": "=====", "parent": 2, "group": true },
        { "id": 6, "name": "Amount", "parent": 2, "kind": "vtDword" },
    ]));
    assert_eq!(group_ids(&mapped, "4"), [("1".into(), "Slots".into())]);
    assert_eq!(cheat(&mapped, "4").shown.block, Some(("3/block".into(), "01".into())));
    assert_eq!(cheat(&mapped, "6").shown.block, Some(("5/block".into(), "02".into())));
    let value = cheat(&mapped, "4");
    assert_eq!((value.parent.as_deref(), value.category.as_str(), value.key.as_deref()), (Some("2"), "1", Some("4")));
    assert_eq!(mapped.bindings["2"], Binding::Active(2));
    let unique: HashSet<&str> = mapped.cheats.iter().map(|cheat| cheat.id.as_str()).collect();
    assert_eq!(unique.len(), mapped.cheats.len());
}
