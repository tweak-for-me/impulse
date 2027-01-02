use std::collections::BTreeSet;

use futures::{StreamExt, executor::block_on_stream};
use tempfile::TempDir;

use super::*;

#[test]
fn the_index_commits_tables_tells_its_watchers_and_sweeps_what_none_names_at_load() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let index = Index::load(root);
    let ids = |tables: Vec<Entry>| tables.into_iter().map(|entry| entry.id).collect::<Vec<_>>();
    let mut told = block_on_stream(index.watch().map(ids));
    let entry = plain;
    index.add(entry("a", "r1"), b"one", Records::default()).unwrap();
    index.add(entry("b", "r2"), b"two", Records::default()).unwrap();
    assert_eq!(index.add(entry("c", "r2"), b"two", Records::default()).unwrap().id, "b", "one revision is one table");
    let lists: Vec<Vec<String>> = told.by_ref().take(3).collect();
    assert_eq!(lists, [vec![], vec!["a".to_owned()], vec!["a".into(), "b".into()]]);

    fs::write(index.file("r9"), b"").unwrap();
    keep(&index.records_file("r9"), Records::default()).unwrap();
    fs::write(root.join(FILES).join(format!("{}x", disk::TEMP)), b"").unwrap();
    let again = Index::load(root);
    let left = |dir: &str| -> BTreeSet<String> {
        fs::read_dir(root.join(dir)).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap()).collect()
    };
    let named = |names: [&str; 2]| names.map(String::from).into();
    assert_eq!((left(FILES), left(RECORDS)), (named(["r1.CT", "r2.CT"]), named(["r1.json", "r2.json"])));
    assert_eq!(
        (again.text("r2").unwrap().as_str(), ids(block_on_stream(again.watch()).next().unwrap())),
        ("two", vec!["a".to_owned(), "b".into()])
    );

    disk::write_json(&index.records_file("r2"), &Kept { answers: ANSWERS + 1, records: Records::default() }).unwrap();
    assert!(index.records("r2").is_none(), "read again under another rpc.lua");

    fs::write(root.join(FILE), r#"{"version":999}"#).unwrap();
    drop(Index::load(root));
    assert!(root.join(FILES).join("r2.CT").is_file(), "an index this build cannot read names nothing gone");
}

#[test]
fn the_tables_of_a_lost_or_damaged_index_are_kept() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    Index::load(root).add(plain("a", "r1"), b"one", Records::default()).unwrap();
    let kept = || root.join(FILES).join("r1.CT").is_file();
    let index = fs::read(root.join(FILE)).unwrap();
    fs::remove_file(root.join(FILE)).unwrap();
    drop(Index::load(root));
    assert!(kept());
    fs::write(root.join(FILE), &index[..index.len() / 2]).unwrap();
    Index::load(root).add(plain("b", "r2"), b"two", Records::default()).unwrap();
    drop(Index::load(root));
    assert!(kept(), "also once new tables came");
}

fn plain(id: &str, revision: &str) -> Entry {
    Entry {
        id: id.into(),
        name: format!("table {id}"),
        revision: revision.into(),
        cheats: 1,
        lua: Vec::new(),
        script: false,
        trusted: None,
        file: None,
        filename: String::new(),
        asset: None,
        imported: None,
    }
}

/// A index of tables `a` (revision r1) and `b` (r2), with a draft `r3` staged.
fn staged() -> (Index, TempDir) {
    let temp = tempfile::tempdir().unwrap();
    let index = Index::load(temp.path());
    index.add(plain("a", "r1"), b"one", Records::default()).unwrap();
    index.add(plain("b", "r2"), b"two", Records::default()).unwrap();
    index.stage("r3", b"three", Records::default()).unwrap();
    (index, temp)
}

fn refused(result: Result<Entry>) -> FailureKind {
    Failure::from(result.err().expect("refused")).kind
}

#[test]
fn a_commit_is_refused_when_the_entry_changed_since_the_check() {
    let (index, _temp) = staged();
    assert!(matches!(refused(index.commit("a", "r0", "r3", Some("three.CT".into()))), FailureKind::Refused));
    assert_eq!(index.get("a").unwrap().revision, "r1");
    assert!(index.text("r3").is_err(), "the draft stays out of the live files");
    assert!(matches!(refused(index.commit("zz", "r1", "r3", Some("three.CT".into()))), FailureKind::NotFound));
}

#[test]
fn a_commit_of_the_same_revision_does_nothing() {
    let (index, _temp) = staged();
    let mut told = block_on_stream(index.watch());
    told.next().unwrap();
    let entry = index.commit("a", "r1", "r1", Some("three.CT".into())).unwrap();
    assert_eq!((entry.revision.as_str(), entry.imported), ("r1", None));
    index.set_mapped("a", "r1", false, 5, &[], false);
    assert_eq!(told.next().unwrap()[0].cheats, 5, "no list came for the commit");
}

#[test]
fn a_revision_another_table_has_is_refused_with_its_name() {
    let (index, _temp) = staged();
    let error = index.commit("a", "r1", "r2", Some("three.CT".into())).err().unwrap();
    let failure = Failure::from(error);
    let message = failure.message.expect("a message in words");
    assert_eq!(message, app_text(TAKEN).arg("name", "table b"));
    assert_eq!(index.get("a").unwrap().revision, "r1");
}

#[test]
fn a_commit_moves_the_draft_in_tells_watchers_and_frees_the_old_files() {
    let (index, temp) = staged();
    let mut told = block_on_stream(index.watch());
    told.next().unwrap();
    let entry = index.commit("a", "r1", "r3", Some("three.CT".into())).unwrap();
    assert_eq!((entry.revision.as_str(), entry.file.as_deref(), entry.imported.is_some()), ("r3", Some(Path::new("three.CT")), true));
    let list = told.next().unwrap();
    assert_eq!(list.iter().map(|entry| entry.revision.as_str()).collect::<Vec<_>>(), ["r3", "r2"]);
    assert_eq!(index.text("r3").unwrap(), "three");
    assert!(index.records("r3").is_some());
    assert!(!temp.path().join(DRAFTS).join("r3.CT").exists());
    assert!(index.text("r1").is_err() && index.records("r1").is_none(), "no table has r1 now");
    assert_eq!(index.text("r2").unwrap(), "two");
}

#[test]
fn deletion_confirms_the_file_not_its_trust_setting() {
    let (index, _temp) = staged();
    let before = index.get("a").unwrap().offered();
    index.commit("a", "r1", "r3", None).unwrap();
    for revision in [Some(before.as_str()), None] {
        let failure = Failure::from(index.remove("a", revision).unwrap_err());
        assert_eq!(failure.message, Some(app_text(TRUST_CHANGED)));
        assert_eq!(index.text("r3").unwrap(), "three");
    }
    let trusted = index.trust("a", "r3", true).unwrap();
    assert_ne!(trusted.offered(), "r3");
    index.remove("a", Some("r3")).unwrap();
    assert!(index.get("a").is_none());
}

#[test]
fn a_bulk_delete_reports_a_replacement_and_publishes_only_the_final_list() {
    let (index, temp) = staged();
    index.add(plain("c", "r4"), b"four", Records::default()).unwrap();
    let mut told = block_on_stream(index.watch());
    assert_eq!(told.next().unwrap().len(), 3);
    let results = index.remove_many([("a", Some("r1")), ("b", Some("old")), ("c", Some("r4+lua"))]);
    assert!(matches!(&results[..], [Ok(()), Err(f), Ok(())] if f.kind == FailureKind::Refused));
    let list = told.next().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "b");
    let reopened = Index::load(temp.path());
    assert!(reopened.get("b").is_some() && reopened.has("r2"));
    assert!(!reopened.has("r1") && !reopened.has("r4"));
}

#[test]
fn removing_a_table_drops_its_files_only_when_no_other_has_the_revision() {
    let temp = tempfile::tempdir().unwrap();
    let index = Index::load(temp.path());
    index.add(plain("a", "r1"), b"one", Records::default()).unwrap();
    // The same revision under two entries: possible in an index written before a revision was one table.
    index.state.lock().saved.get_mut().tables.push(plain("c", "r1"));
    let mut told = block_on_stream(index.watch());
    told.next().unwrap();
    index.remove("a", Some("r1+lua")).unwrap();
    assert_eq!(told.next().unwrap().len(), 1);
    assert_eq!(index.text("r1").unwrap(), "one", "c still has it");
    index.remove("c", Some("r1")).unwrap();
    assert!(index.text("r1").is_err() && index.records("r1").is_none());
    index.remove("c", Some("r1")).unwrap();
}

#[test]
fn a_draft_never_touches_live_files_and_a_restart_clears_it() {
    let (index, temp) = staged();
    // The same revision as a live one: the draft still lands apart.
    index.stage("r1", b"other", Records::default()).unwrap();
    assert_eq!(index.text("r1").unwrap(), "one");
    assert!(index.records("r1").is_some());
    let drafts = temp.path().join(DRAFTS);
    assert!(drafts.join("r3.CT").is_file());
    drop(Index::load(temp.path()));
    assert!(!drafts.exists());
    assert_eq!(index.text("r2").unwrap(), "two");
}

#[test]
fn an_index_written_before_the_file_time_and_lua_were_kept_still_loads() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join(FILE), r#"{"version":2,"tables":[{"id":"a","name":"A","revision":"r1","cheats":3}]}"#).unwrap();
    let index = Index::load(root);
    let entry = index.get("a").unwrap();
    assert_eq!((entry.cheats, entry.file.clone(), entry.imported), (3, None, None));
    assert_eq!((entry.lua.len(), entry.trusted, entry.offered()), (0, None, "r1".to_owned()));
    index.set_mapped("a", "r1", false, 4, &[], false);
    let saved = fs::read_to_string(root.join(FILE)).unwrap();
    for absent in ["file", "imported", "lua", "trusted"] {
        assert!(!saved.contains(&format!(r#""{absent}""#)), "{saved}");
    }
}

#[test]
fn a_count_is_set_only_while_the_entry_has_the_revision_read() {
    let (index, _temp) = staged();
    index.set_mapped("a", "r0", false, 9, &[], false);
    assert_eq!(index.get("a").unwrap().cheats, 1);
}

#[test]
fn an_answer_is_taken_only_for_the_revision_offered_and_ends_the_offer_in_lua() {
    let (index, _temp) = staged();
    assert!(matches!(refused(index.trust("a", "r0", true)), FailureKind::Refused));
    assert!(matches!(refused(index.trust("zz", "r1", true)), FailureKind::NotFound));
    assert_eq!(index.get("a").unwrap().trusted, None);
    let entry = index.trust("a", "r1", true).unwrap();
    assert_eq!((entry.trusted, entry.offered()), (Some(true), "r1+lua".to_owned()));
    assert_eq!(offered_parts("r1+lua"), ("r1", true));
    assert_eq!(offered_parts("r1"), ("r1", false));
    assert!(matches!(refused(index.trust("a", "r1", false)), FailureKind::Refused), "the offer changed with the answer");
    assert_eq!(index.trust("a", "r1+lua", false).unwrap().offered(), "r1");
    assert_eq!(index.get("a").unwrap().trusted, Some(false));
}

#[test]
fn a_commit_of_another_revision_asks_again() {
    let (index, _temp) = staged();
    index.trust("a", "r1", true).unwrap();
    let entry = index.commit("a", "r1", "r3", None).unwrap();
    assert_eq!((entry.trusted, index.get("a").unwrap().trusted), (None, None));
}

#[test]
fn a_mapping_under_a_trust_the_entry_no_longer_has_changes_nothing() {
    let (index, _temp) = staged();
    assert_eq!(index.trust("a", "r1", true).unwrap().cheats, 0, "the count follows its records mapped anew");
    index.set_mapped("a", "r1", false, 9, &["Script".into()], false);
    let entry = index.get("a").unwrap();
    assert_eq!((entry.cheats, entry.lua), (0, Vec::<String>::new()));
    index.set_mapped("a", "r1", true, 9, &["Script".into()], false);
    let entry = index.get("a").unwrap();
    assert_eq!((entry.cheats, entry.lua), (9, vec!["Script".to_owned()]));
}

#[test]
fn a_name_survives_replacement_without_changing_trust_or_the_file() {
    let (index, temp) = staged();
    index.trust("a", "r1", true).unwrap();
    assert!(index.rename("a", "  ").is_err());
    index.rename("a", " My table ").unwrap();
    assert!(index.get("a").unwrap().allows_lua());
    index.commit("a", "r1", "r3", Some("new.ct".into())).unwrap();
    let entry = Index::load(temp.path()).get("a").unwrap();
    assert_eq!(entry.name, "My table");
    assert_eq!(entry.filename, "new.ct");
    assert_eq!(entry.trusted, None);
}

#[test]
fn a_legacy_download_keeps_its_filename_on_first_rename() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join(FILE), r#"{"version":2,"tables":[{"id":"a","name":"First","revision":"r1","cheats":3}]}"#).unwrap();
    Index::load(temp.path()).rename("a", "Second").unwrap();
    assert_eq!(Index::load(temp.path()).get("a").unwrap().filename, "First.CT");
}
