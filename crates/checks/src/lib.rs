//! The workspace's rules that a test can hold: the crate graph, where GPUI may go, file sizes, the agent rules, the texts, the release notes, the icon files.
#![cfg(test)]

mod captions;
mod graph;
mod icon;
mod release;
mod rules;
mod size;
mod texts;

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Not ours: history, builds and the panel's and the Android app's tools.
const SKIPPED: [&str; 9] = [
    ".git",
    "target",
    "web/map/target",
    "web/panel/node_modules",
    "web/panel/dist",
    "android/.gradle",
    "android/.kotlin",
    "android/build",
    "android/app/build",
];

/// Every file of ours, relative to the root with `/`.
fn files() -> Vec<String> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{prefix}{name}");
            match entry.file_type().unwrap().is_dir() {
                true if SKIPPED.contains(&path.as_str()) => {}
                true => walk(&entry.path(), &format!("{path}/"), out),
                false => out.push(path),
            }
        }
    }
    let mut out = Vec::new();
    walk(&root(), "", &mut out);
    out
}

/// Fails with every complaint at once.
fn verdict(complaints: Vec<String>) {
    assert!(complaints.is_empty(), "\n{}\n", complaints.join("\n"));
}

/// Files made from `source` (`None`: the file goes): `IMPULSE_BLESS=1` writes the stale ones in order, `scripts\check.ps1`
/// first; otherwise the test fails naming them.
fn made_from(source: &str, test: &str, made: impl IntoIterator<Item = (String, Option<Vec<u8>>)>) {
    let stale: Vec<_> = made.into_iter().filter(|(path, bytes)| fs::read(root().join(path)).ok() != *bytes).collect();
    if env::var("IMPULSE_BLESS").is_ok_and(|bless| bless == "1") {
        for (path, bytes) in stale {
            let path = root().join(path);
            match bytes {
                Some(bytes) => fs::create_dir_all(path.parent().unwrap()).and_then(|()| fs::write(&path, bytes)).unwrap(),
                None => fs::remove_file(&path).unwrap(),
            }
        }
        return;
    }
    let paths: Vec<_> = stale.iter().map(|(path, _)| path.as_str()).collect();
    assert!(paths.is_empty(), "{paths:?} do not follow {source}: IMPULSE_BLESS=1 cargo test -p checks {test}");
}
