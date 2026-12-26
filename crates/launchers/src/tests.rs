//! What the modules' tests share.

use std::path::Path;

use model::{Game, Ref, SourceId, StoreId};

/// A catalog game of source `t`.
pub(crate) fn game(id: &str, exe: Option<&str>, store_ids: &[&str]) -> Game {
    Game {
        id: Ref::new(&SourceId::new("t").unwrap(), id),
        title_id: String::new(),
        name: String::new(),
        edition: None,
        terms: Vec::new(),
        store_ids: store_ids.iter().filter_map(|id| StoreId::parse(id)).collect(),
        exe: exe.map(str::to_owned),
        purchase: Vec::new(),
        standalone: Vec::new(),
        package_apps: Vec::new(),
        cover: None,
        thumbnail: None,
        maps: Vec::new(),
        trainer: None,
    }
}

pub(crate) fn junction(link: &Path, folder: &Path) {
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(folder).output().unwrap();
    assert!(made.status.success(), "{made:?}");
}
