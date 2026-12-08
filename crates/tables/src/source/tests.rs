use std::{env, process, time::Duration};

use futures::StreamExt;
use model::{Folders, Imports, Setup, Trainers};

use super::*;
use crate::engine::tests::TABLE;

/// Needs a CE install (7.7) in `IMPULSE_CE`: copied as the user's would be.
#[test]
#[ignore = "copies and starts Cheat Engine"]
fn a_table_imports_once_through_cheat_engine_and_its_sheet_is_kept() {
    let install = PathBuf::from(env::var("IMPULSE_CE").expect("IMPULSE_CE: a CE folder"));
    let root = env::temp_dir().join(format!("impulse-tables-source-{}", process::id()));
    let _ = fs::remove_dir_all(&root);
    let tables = Tables::new(&root);
    async_io::block_on(async {
        let folder = tables.set_folder(&Ref::new(&crate::source(), "cheat-engine"), install).await;
        assert!(folder.status.is_ok());
        let file = root.join("God mode.CT");
        fs::write(&file, TABLE).unwrap();
        let mut imported = tables.imported();
        assert!(imported.next().await.unwrap().is_empty());

        let table = tables.import(file.clone()).await.ok().unwrap();
        assert_eq!((table.name.as_str(), table.offer.cheats), ("God mode", 4));
        assert_eq!(imported.next().await.unwrap().len(), 1);
        assert_eq!(tables.import(file).await.ok().unwrap().offer.id, table.offer.id, "the same file is one table");
        let copy = fs::read_dir(root.join("ce")).unwrap().next().unwrap().unwrap().path();
        assert_eq!(fs::read_dir(copy.join("autorun")).unwrap().count(), 1, "only our script");

        let locale = Locale::new("en");
        let sheet: Vec<Snapshot<Trainer>> = tables.trainer(&table.offer, None, &locale, None).collect().await;
        let [Snapshot::Cached(Some(trainer))] = &sheet[..] else { panic!("the kept records, nothing fresh") };
        assert_eq!(trainer.cheats.iter().filter(|cheat| cheat.key.is_some()).count(), 4);
        assert_eq!(tables.parts().await.len(), 1);

        let html = root.join("page.CT");
        fs::write(&html, "<html/>").unwrap();
        assert!(tables.import(html).await.is_err());
        tables.remove(&table.offer.id).await.ok().unwrap();
        assert!(imported.next().await.unwrap().is_empty());
    });
    drop(tables);
    let _ = fs::remove_dir_all(root);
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
        let table = tables.import(var("IMPULSE_TABLE").into()).await.unwrap_or_else(|e| panic!("{e}"));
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
