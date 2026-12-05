use std::{env, process};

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
        assert_eq!((table.name.as_str(), table.offer.cheats), ("God mode", 5));
        assert_eq!(imported.next().await.unwrap().len(), 1);
        assert_eq!(tables.import(file).await.ok().unwrap().offer.id, table.offer.id, "the same file is one table");
        let copy = fs::read_dir(root.join("ce")).unwrap().next().unwrap().unwrap().path();
        assert_eq!(fs::read_dir(copy.join("autorun")).unwrap().count(), 1, "only our script");

        let locale = Locale::new("en");
        let sheet: Vec<Snapshot<Trainer>> = tables.trainer(&table.offer, None, &locale, None).collect().await;
        let [Snapshot::Cached(Some(trainer))] = &sheet[..] else { panic!("the kept records, nothing fresh") };
        assert_eq!(trainer.cheats.iter().filter(|cheat| cheat.key.is_some()).count(), 5);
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
