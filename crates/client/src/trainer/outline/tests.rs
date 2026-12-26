use std::collections::BTreeSet;

use model::{Args, Cheat, Kind, Shown, Text};

use super::{Line, PanelLine};
use crate::{
    profile::{ModLayout, TrainerProfile},
    trainer::{
        NOTES, PINNED, Sheet,
        tests::{cheat, sheet_with},
    },
};

fn row(id: &str, groups: &[&str]) -> Cheat {
    let groups = groups.iter().map(|group| ((*group).to_owned(), group.to_uppercase())).collect();
    Cheat { name: id.into(), shown: Shown { groups, ..Shown::default() }, ..cheat(id, Kind::Toggle, Args::default()) }
}

fn under(parent: &str, cheat: Cheat) -> Cheat {
    Cheat { parent: Some(parent.into()), ..cheat }
}

fn unsupported(cheat: Cheat) -> Cheat {
    Cheat { kind: Kind::Unknown, shown: Shown { unsupported: Some(Text::Plain("text".into())), ..cheat.shown }, ..cheat }
}

fn action(of: &str, cheat: Cheat) -> Cheat {
    Cheat { shown: Shown { action: Some((of.into(), Text::Plain("Freeze".into()))), ..cheat.shown }, ..cheat }
}

fn sheet(cheats: Vec<Cheat>) -> Sheet {
    sheet_with(cheats, 1, &TrainerProfile::default())
}

fn drawn(sheet: &Sheet) -> Vec<String> {
    sheet.listing(None, &BTreeSet::new()).lines.into_iter().map(short).collect()
}

fn short(line: Line) -> String {
    match line {
        Line::Section { id, rows, folded, .. } => format!("s:{id} {rows}{}", if folded { " folded" } else { "" }),
        Line::Group { id, level, rows, folded, .. } => format!("g:{id} {level} {rows}{}", if folded { " folded" } else { "" }),
        Line::Row { index, level, depth, number } => format!("r:{index} {level} {depth} {number}"),
    }
}

#[test]
fn auto_counts_primary_rows_and_old_profiles_default_to_auto() {
    let old: TrainerProfile = serde_json::from_str(r#"{"save_mods":true}"#).unwrap();
    assert_eq!(old.layout, ModLayout::Auto);
    for (count, layout) in [(79, ModLayout::List), (80, ModLayout::Table), (2000, ModLayout::Table)] {
        assert_eq!(old.layout.resolve(count), layout);
        assert_eq!(ModLayout::List.resolve(count), ModLayout::List);
        assert_eq!(ModLayout::Table.resolve(count), ModLayout::Table);
    }
    let dense: TrainerProfile = serde_json::from_str(r#"{"layout":"dense","save_mods":true}"#).unwrap();
    let read = serde_json::to_value(&dense).unwrap();
    assert_eq!(read["layout"], "table");
    assert_eq!((dense.layout, dense.save_mods), (ModLayout::Table, true));
}

#[test]
fn a_linked_panel_family_stays_together_without_requiring_activation() {
    let mut child = row("c", &["g"]);
    child.shown.related = Some("a".into());
    let sheet = sheet(vec![row("a", &["g"]), row("b", &["g"]), child]);
    let rows: Vec<_> = sheet
        .whole()
        .into_iter()
        .filter_map(|line| match line {
            PanelLine::Row { index, .. } => Some((index, sheet.depth(index))),
            _ => None,
        })
        .collect();
    assert_eq!(rows, [(0, 0), (2, 1), (1, 0)]);
    assert!(sheet.ready(2));
}

#[test]
fn the_panel_ignores_folds_and_keeps_unsupported_rows_in_their_line() {
    let mut sheet = sheet(vec![row("a", &["inv", "items"]), unsupported(row("b", &["inv"])), row("c", &["world"])]);
    sheet.folded = ["inv".to_owned(), "items".to_owned()].into();
    assert_eq!(
        sheet.whole(),
        [
            PanelLine::Section { id: "inv".into(), first: 0 },
            PanelLine::Group { id: "items".into(), name: "ITEMS".into(), level: 1 },
            PanelLine::Row { index: 0, level: 1 },
            PanelLine::Unsupported { id: "inv/unsupported".into(), level: 0, rows: vec![1] },
            PanelLine::Section { id: "world".into(), first: 2 },
            PanelLine::Row { index: 2, level: 0 },
        ]
    );
}

#[test]
fn neither_pins_nor_hidden_sections_move_or_renumber_rows() {
    let mut sheet = sheet(vec![row("a", &["inv"]), row("b", &["world"]), row("c", &["inv"]), row("d", &["skills"])]);
    let before = drawn(&sheet);
    sheet.pinned = [2].into();
    assert_eq!(drawn(&sheet), before);
    assert_eq!(sheet.sections().collect::<Vec<_>>(), [("inv", 0, 2), ("world", 1, 1), ("skills", 3, 1)]);
    let hidden = ["world".to_owned(), "gone".to_owned()].into();
    let listing = sheet.listing(None, &hidden);
    assert_eq!((listing.total, listing.shown, listing.hidden, listing.pinned), (4, 3, 1, 1));
    assert_eq!(listing.lines.into_iter().map(short).collect::<Vec<_>>(), ["s:inv 2", "r:0 0 0 1", "r:2 0 0 2", "s:skills 1", "r:3 0 0 4"]);
    assert!(listing.hidden_match);
    let empty = sheet.listing(Some(&|_| false), &hidden);
    assert_eq!(empty.hidden, 1);
    assert!(!empty.hidden_match);
    assert!(!sheet.listing(Some(&|i| sheet.pinned.contains(&i)), &hidden).hidden_match);
    assert!(sheet.listing(Some(&|i| i == 1), &hidden).hidden_match);
    sheet.pinned = [0, 1, 2, 3].into();
    assert_eq!(sheet.sections().count(), 3);
    assert_eq!(drawn(&sheet), before);
}

#[test]
fn thousands_of_interleaved_sections_keep_their_first_seen_order() {
    let cheats = (0..4000).map(|i| row(&i.to_string(), &[&format!("s{}", i % 2000)])).collect();
    let mut sheet = sheet(cheats);
    sheet.folded.clear();
    let listing = sheet.listing(None, &BTreeSet::new());
    assert_eq!(listing.lines.len(), 6000);
    for (i, section) in listing.lines.as_chunks::<3>().0.iter().enumerate() {
        assert!(matches!(&section[0], Line::Section { first, rows: 2, .. } if *first == i));
        assert!(matches!(section[2], Line::Row { index, number, .. } if index == 2000 + i && number == 2 * i + 2));
    }
}

#[test]
fn a_large_folded_sheet_keeps_its_totals_and_filtering_reveals_the_last_live_row() {
    let cheats = (0..2000)
        .map(|i| {
            let kind = if i % 2 == 0 { Kind::Slider } else { Kind::Number };
            Cheat { category: "values".into(), ..cheat(&i.to_string(), kind, Args::default()) }
        })
        .collect();
    let mut sheet = sheet(cheats);
    let hidden = BTreeSet::new();
    let expanded = sheet.listing(None, &hidden);
    assert_eq!(expanded.lines.len(), 2001);
    sheet.folded.insert("values".into());
    sheet.values[1999] = 7.;
    let folded = sheet.listing(None, &hidden);
    assert!(matches!(folded.lines.as_slice(), [Line::Section { rows: 2000, live: 1, folded: true, .. }]));
    let found = sheet.listing(Some(&|i| sheet.lit(i)), &hidden);
    assert_eq!((found.total, found.active, found.shown), (2000, 1, 1));
    assert!(matches!(found.lines.as_slice(), [Line::Row { index: 1999, number: 2000, .. }]));
    assert!(matches!(expanded.lines[0], Line::Section { live: 0, .. }));
}

#[test]
fn a_deep_pin_persists_without_moving_its_family_and_freeze_counts_once() {
    let mut sheet = sheet(vec![
        row("hook", &["inv"]),
        under("hook", row("gold", &["inv"])),
        action("gold", under("hook", row("gold/freeze", &["inv"]))),
        row("wood", &["inv"]),
    ]);
    let mut profile = TrainerProfile::default();
    sheet.toggle_pins(&[1], &mut profile);
    sheet.toggle_pins(&[2], &mut profile);
    sheet.restore(&profile);
    assert_eq!(sheet.pinned, [1].into());
    sheet.values[2] = 1.;
    let visible = sheet.listing(Some(&|i| sheet.pinned.contains(&i) && sheet.lit(i)), &BTreeSet::new());
    assert_eq!((visible.total, visible.pinned, visible.active), (3, 1, 1));
    assert!(matches!(visible.lines.as_slice(), [Line::Row { index: 1, number: 2, .. }]));
    sheet.values[1] = 1.;
    assert_eq!(sheet.listing(None, &BTreeSet::new()).active, 1);
    assert_eq!(drawn(&sheet), ["s:inv 3", "r:0 0 0 1", "r:1 0 1 2", "r:3 0 0 3"]);
    sheet.toggle_pins(&[0], &mut profile);
    sheet.restore(&profile);
    assert!(sheet.panel_pinnable(0));
    assert!(!sheet.panel_pinnable(1));
    assert_eq!(
        sheet.whole(),
        [
            PanelLine::Section { id: PINNED.into(), first: 0 },
            PanelLine::Row { index: 0, level: 0 },
            PanelLine::Row { index: 1, level: 0 },
            PanelLine::Section { id: "inv".into(), first: 3 },
            PanelLine::Row { index: 3, level: 0 },
        ]
    );
    assert_eq!(sheet.actions(1).collect::<Vec<_>>(), [2]);
}

#[test]
fn groups_under_a_parent_and_unavailable_rows_keep_their_authored_place() {
    let mut sheet = sheet(vec![
        row("hook", &["inv"]),
        under("hook", row("value", &["inv", "b"])),
        under("value", row("deeper", &["other"])),
        unsupported(row("name", &["inv"])),
        row("gold", &["inv"]),
    ]);
    assert_eq!(drawn(&sheet), ["s:inv 5", "r:0 0 0 1", "g:b 2 2", "r:1 1 1 2", "r:2 1 2 3", "r:3 0 0 4", "r:4 0 0 5"]);
    assert_eq!(sheet.trail(1, |_| "INV"), "INV / hook / B");
    let mut profile = TrainerProfile::default();
    sheet.toggle_fold(sheet.branch(0).unwrap(), &mut profile);
    sheet.restore(&profile);
    assert_eq!(drawn(&sheet), ["s:inv 5", "r:0 0 0 1", "r:3 0 0 4", "r:4 0 0 5"]);
    sheet.fold_all(true, &mut profile);
    sheet.restore(&profile);
    assert_eq!(drawn(&sheet), ["s:inv 5 folded"]);
    sheet.reveal(1, &mut profile);
    sheet.restore(&profile);
    assert!(sheet.waits(1) && sheet.folded.contains(sheet.branch(1).unwrap()));
    assert!(drawn(&sheet).contains(&"r:1 1 1 2".into()));
    sheet.fold_all(false, &mut profile);
    sheet.restore(&profile);
    assert!(sheet.folded.is_empty());
}

#[test]
fn a_folded_group_keeps_its_count_and_filtering_leaves_folds_untouched() {
    let mut sheet = sheet(vec![row("a", &["inv", "items"]), row("b", &["inv", "items"]), row("c", &["inv"]), row("d", &["world"])]);
    sheet.folded = ["items".to_owned(), "world".to_owned()].into();
    assert_eq!(drawn(&sheet), ["s:inv 3", "g:items 1 2 folded", "r:2 0 0 3", "s:world 1 folded"]);
    let matches = sheet.listing(Some(&|i| i == 1 || i == 3), &BTreeSet::new());
    assert_eq!(matches.lines.into_iter().map(short).collect::<Vec<_>>(), ["r:1 1 0 2", "r:3 0 0 4"]);
    assert_eq!(sheet.folded.len(), 2);
}

#[test]
fn a_big_trainer_opens_with_its_first_section_until_the_user_folds_one() {
    let cheats = |count: usize| (0..count).map(|at| row(&at.to_string(), &[["a", "b", "c"][at % 3]])).collect::<Vec<_>>();
    assert!(sheet(cheats(50)).folded.is_empty());
    let mut profile = TrainerProfile::default();
    let mut sheet = sheet_with(cheats(51), 1, &profile);
    assert_eq!(sheet.folded, ["b".to_owned(), "c".to_owned()].into());
    sheet.toggle_fold(NOTES, &mut profile);
    sheet.restore(&profile);
    assert!(!profile.folds_chosen);
    assert_eq!(sheet.folded, ["b", "c", NOTES].map(str::to_owned).into());
    sheet.toggle_fold("b", &mut profile);
    sheet.restore(&profile);
    assert!(profile.folds_chosen);
    assert_eq!(sheet.folded, ["c", NOTES].map(str::to_owned).into());
    sheet.fold_all(false, &mut profile);
    sheet.restore(&profile);
    assert_eq!(sheet.folded, [NOTES.to_owned()].into());
}

#[test]
fn blocks_are_not_sections_and_do_not_change_panel_groups() {
    let slots = ["01", "02"].map(|number| {
        let mut slot = row(number, &[]);
        slot.category = "general".into();
        slot.shown.block = Some((format!("group{number}"), number.into()));
        slot
    });
    let sheet = sheet(slots.into());
    assert_eq!(drawn(&sheet), ["s:general 2", "g:group01 1 1", "r:0 1 0 1", "g:group02 1 1", "r:1 1 0 2"]);
    assert_eq!(sheet.listing(None, &["general".into()].into()).shown, 0);
    assert_eq!(
        sheet.whole(),
        [
            PanelLine::Section { id: "general".into(), first: 0 },
            PanelLine::Row { index: 0, level: 0 },
            PanelLine::Row { index: 1, level: 0 },
        ]
    );
}

#[test]
fn search_follows_displayed_ancestors_but_not_their_hotkeys_or_siblings() {
    let sheet = sheet(vec![
        row("Hook", &[]),
        under("Hook", row("Gold", &["inventory"])),
        under("Hook", row("Gold2", &["storage"])),
        action("missing", row("Gold3", &[])),
    ]);
    let section = |_| "General";
    let search = |words: &[&str]| sheet.search(words, section, |i| ["hook f2", "gold", "gold2", "gold3"][i]);
    assert_eq!(sheet.trail(1, section), "General / Hook / INVENTORY");
    assert_eq!(search(&["general", "hook", "inventory", "gold"]), [false, true, false, false]);
    assert_eq!(search(&["f2"]), [true, false, false, false]);
    assert_eq!(search(&["hook"]), [true, true, true, false]);
    assert!(sheet.primary(3));
    assert_eq!(search(&["gold3"]), [false, false, false, true]);
}

#[test]
fn path_search_visits_each_row_once_even_in_a_deep_chain() {
    let mut rows = vec![row("root", &[])];
    for i in 1..4000 {
        rows.push(under(&rows[i - 1].id, row(&i.to_string(), &[])));
    }
    let sheet = sheet(rows);
    let visits = std::cell::Cell::new(0);
    let matches = sheet.search(
        &["root", "value"],
        |_| "General",
        |i| {
            visits.set(visits.get() + 1);
            if i == 3999 { "value" } else { "" }
        },
    );
    assert_eq!(visits.get(), 4000);
    assert!(matches[3999] && sheet.behind_fold(3999));
}

#[test]
fn counts_fold_a_row_under_an_unsupported_one_into_unsupported() {
    let sheet = sheet(vec![row("a", &["s"]), unsupported(row("b", &["s"])), under("b", row("c", &["s"])), under("a", row("d", &["s"]))]);
    let counts = sheet.counts();
    assert_eq!((counts.work, counts.wait, counts.unsupported), (1, 1, 2));
    assert!(sheet.unsupported(2) && !sheet.pinnable(2));
    assert!(!sheet.unsupported(3) && sheet.pinnable(3));
}
