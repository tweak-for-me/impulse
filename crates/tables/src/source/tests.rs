use std::{env, fs, path::PathBuf, time::Duration};

use futures::StreamExt;
use model::{Failure, Folders, ImportStep, Imports, Locale, Ref, Setup, Snapshot, Text, Trainer, Trainers};

use super::*;
use crate::engine::tests::TABLE;

/// How an import ended, with the names of its stages.
async fn finish<T>(steps: impl futures::Stream<Item = ImportStep<T>>) -> (Vec<Text>, Result<T, Failure>) {
    futures::pin_mut!(steps);
    let mut stages = Vec::new();
    while let Some(step) = steps.next().await {
        match step {
            ImportStep::Stage(stage) => stages.push(stage.name),
            ImportStep::Done(done) => return (stages, done),
        }
    }
    panic!("a stream that ends without its Done");
}

/// Needs a CE install (7.7) in `IMPULSE_CE`: copied as the user's would be.
#[test]
#[ignore = "copies and starts Cheat Engine"]
fn a_table_imports_once_through_cheat_engine_and_its_sheet_is_kept() {
    let install = PathBuf::from(env::var("IMPULSE_CE").expect("IMPULSE_CE: a CE folder"));
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let tables = Tables::new(root);
    async_io::block_on(async {
        let folder = tables.set_folder(&Ref::new(&crate::source(), "cheat-engine"), install).await;
        assert!(folder.status.is_ok());
        let file = root.join("God mode.CT");
        fs::write(&file, TABLE).unwrap();
        let mut imported = tables.imported();
        assert!(imported.next().await.unwrap().is_empty());

        let table = finish(tables.import(file.clone())).await.1.ok().unwrap();
        assert_eq!((table.name.as_str(), table.offer.cheats), ("God mode", 4));
        assert_eq!((table.file.as_ref(), table.imported.is_some()), (Some(&file), true));
        assert_eq!(imported.next().await.unwrap().len(), 1);
        assert_eq!(finish(tables.import(file)).await.1.ok().unwrap().offer.id, table.offer.id, "the same file is one table");
        let copy = fs::read_dir(root.join("ce")).unwrap().next().unwrap().unwrap().path();
        assert_eq!(fs::read_dir(copy.join("autorun")).unwrap().count(), 1, "only our script");

        let locale = Locale::new("en");
        let sheet: Vec<Snapshot<Trainer>> = tables.trainer(&table.offer, None, &locale, None).collect().await;
        let [Snapshot::Cached(Some(trainer))] = &sheet[..] else { panic!("the kept records, nothing fresh") };
        assert_eq!(trainer.cheats.iter().filter(|cheat| cheat.key.is_some()).count(), 4);
        assert_eq!(tables.parts().await.len(), 1);

        let html = root.join("page.CT");
        fs::write(&html, "<html/>").unwrap();
        assert!(finish(tables.import(html)).await.1.is_err());
    });
    drop(tables);
}

/// Live, on a game the user runs (ask them first): `IMPULSE_TABLE` imported and its sheet printed; with `IMPULSE_PID`,
/// the run attaches, sets `IMPULSE_SET` (`key=value;...`) in turn, `IMPULSE_HOLD` seconds apart, then stops.
#[test]
#[ignore = "needs a game the user runs"]
fn a_table_runs_on_a_running_game() {
    let var = |name| env::var(name).unwrap_or_default();
    let tables = Tables::new(&env::temp_dir().join("impulse-tables-live"));
    async_io::block_on(async {
        let folder = tables.set_folder(&Ref::new(&crate::source(), "cheat-engine"), var("IMPULSE_CE").into()).await;
        assert!(folder.status.is_ok());
        let table = finish(tables.import(var("IMPULSE_TABLE").into())).await.1.unwrap_or_else(|e| panic!("{e}"));
        let mut sheets = tables.trainer(&table.offer, None, &Locale::new("en"), None);
        let trainer = loop {
            match sheets.next().await.expect("a sheet") {
                Snapshot::Cached(Some(trainer)) | Snapshot::Fresh(Ok(trainer)) => break trainer,
                Snapshot::Fresh(Err(e)) => panic!("{e}"),
                Snapshot::Cached(None) => {}
            }
        };
        for cheat in &trainer.cheats {
            println!("{:?} {:?} {:?} parent {:?} once {}", cheat.key, cheat.kind, cheat.name, cheat.parent, cheat.args.once);
        }
        let Ok(pid) = var("IMPULSE_PID").parse() else { return };
        let attach = trainer.plan.runner.prepare().await.unwrap_or_else(|e| panic!("{e}"));
        let live = attach.attach(agent::of(pid).expect("the game"), None).await.unwrap_or_else(|e| panic!("{e}"));
        let hold = Duration::from_secs(var("IMPULSE_HOLD").parse().unwrap_or(30));
        for (key, value) in var("IMPULSE_SET").split(';').filter_map(|step| step.split_once('=')) {
            println!("{key} = {value}: {:?}", live.session.set(key, value.parse().expect("a number")).await);
            async_io::Timer::after(hold).await;
        }
        println!("stop: {:?}", live.session.stop().await);
    });
}

/// The stages say a checked file, then the read, and a draft changes nothing until it is replaced. Needs a CE install
/// (7.7) in `IMPULSE_CE`.
#[test]
#[ignore = "copies and starts Cheat Engine"]
fn a_checked_file_replaces_a_table_only_when_committed_and_a_deleted_one_goes() {
    let install = PathBuf::from(env::var("IMPULSE_CE").expect("IMPULSE_CE: a CE folder"));
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let tables = Tables::new(root);
    async_io::block_on(async {
        tables.set_folder(&Ref::new(&crate::source(), "cheat-engine"), install).await;
        let (old, new) = (root.join("one.CT"), root.join("two.CT"));
        fs::write(&old, TABLE).unwrap();
        fs::write(&new, TABLE.replacen("<CheatTable", "<!-- changed --><CheatTable", 1)).unwrap();
        let (stages, done) = finish(tables.import(old.clone())).await;
        let table = done.ok().unwrap();
        assert!(stages.len() >= 2, "checked, then read");

        let same = finish(Imports::check(&tables, &table.offer.id, old)).await.1.ok().unwrap();
        assert_eq!(same.before, same.after, "the same file: nothing differs");
        let draft = finish(Imports::check(&tables, &table.offer.id, new)).await.1.ok().unwrap();
        assert_eq!(tables.index.get(table.offer.id.id()).unwrap().revision, table.offer.revision.clone().unwrap());
        let replaced = tables.replace(draft).await.ok().unwrap();
        assert_eq!(replaced.offer.id, table.offer.id);
        assert_ne!(replaced.offer.revision, table.offer.revision);
        assert!(tables.delete(&table.offer).await.is_err());
        tables.delete(&replaced.offer).await.ok().unwrap();
        assert!(tables.index.get(table.offer.id.id()).is_none());
    });
    drop(tables);
}

#[test]
fn a_start_script_alone_is_offered_for_trust() {
    let entry = Entry {
        id: "a".into(),
        name: "Table".into(),
        revision: "r1".into(),
        cheats: 1,
        lua: Vec::new(),
        script: true,
        trusted: None,
        file: None,
        filename: String::new(),
        asset: None,
        imported: None,
    };
    let code = super::imported(&entry).code.expect("its start script runs Lua");
    assert_eq!((code.cheats.len(), code.trust), (0, model::Trust::Unasked));
    assert_eq!(code.about, text(crate::texts::LUA_ABOUT_START).arg("count", 0.).arg("name", "Table".to_owned()));
    assert!(super::imported(&Entry { script: false, ..entry }).code.is_none());
}
