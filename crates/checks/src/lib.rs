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
    fs,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Not ours: history, builds and the panel's and the Android app's tools.
const SKIPPED: [&str; 8] = [
    ".git",
    "target",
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
