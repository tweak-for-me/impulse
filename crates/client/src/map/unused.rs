//! The user's pictures and clips no pin, icon or pack points at: CLEAN UP's. A deleted record's names do not count.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use rustc_hash::FxHashSet as HashSet;
use serde_json::Value;

use super::media::canonical;
use crate::storage::Paths;

/// The kept files no state file names, with their sizes. A name counts wherever a file of the map state holds it,
/// so a shape of an older build still keeps its files; a file that does not read refuses the whole scan. Blocking.
pub fn unused(paths: &Paths) -> Result<Vec<(PathBuf, u64)>> {
    let mut named = HashSet::default();
    for dir in [paths.map_data(), paths.map_state()] {
        names(&dir, &mut named)?;
    }
    let files = fs::read_dir(paths.map_media()).into_iter().flatten().flatten();
    Ok(files
        .filter(|entry| {
            entry.file_name().to_str().is_some_and(|name| (canonical(name, false) || canonical(name, true)) && !named.contains(name))
        })
        .filter_map(|entry| Some((entry.path(), entry.metadata().ok()?.len())))
        .collect())
}

/// The unused files removed again, as they stand now; the bytes freed. Blocking.
pub fn clean_up(paths: &Paths) -> Result<u64> {
    let mut freed = 0;
    for (file, bytes) in unused(paths)? {
        match fs::remove_file(&file) {
            Ok(()) => freed += bytes,
            Err(e) => log::warn!("{} not removed: {e}", file.display()),
        }
    }
    Ok(freed)
}

fn names(dir: &Path, out: &mut HashSet<String>) -> Result<()> {
    let Some(entries) = disk::found(fs::read_dir(dir)).with_context(|| format!("list {}", dir.display()))? else { return Ok(()) };
    for entry in entries {
        let path = entry.with_context(|| format!("list {}", dir.display()))?.path();
        if path.is_dir() {
            names(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "json") {
            let bytes = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
            strings(&serde_json::from_slice(&bytes).with_context(|| format!("parse {}", path.display()))?, out);
        }
    }
    Ok(())
}

fn strings(value: &Value, out: &mut HashSet<String>) {
    match value {
        Value::String(text) if canonical(text, false) || canonical(text, true) => {
            out.insert(text.clone());
        }
        Value::Array(items) => items.iter().for_each(|item| strings(item, out)),
        Value::Object(fields) if fields.get("deleted") == Some(&Value::Bool(true)) => {}
        Value::Object(fields) => fields.values().for_each(|item| strings(item, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::media::{keep, keep_icon},
        storage::temp_paths,
    };

    #[test]
    fn a_file_no_state_file_names_is_unused_and_a_state_that_does_not_read_keeps_them_all() {
        let paths = temp_paths();
        let media = paths.map_media();
        let (pin, packed, icon, loose, dropped) = (
            keep(&media, b"\xFF\xD8\xFF pin").unwrap(),
            keep(&media, b"\xFF\xD8\xFF packed").unwrap(),
            keep_icon(&media, b"\x89PNG icon").unwrap(),
            keep(&media, b"\xFF\xD8\xFF loose").unwrap(),
            keep(&media, b"\xFF\xD8\xFF dropped").unwrap(),
        );
        let write = |file: PathBuf, text: String| {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        };
        write(
            paths.map_data().join("s").join("m").join("presets").join("mine.json"),
            format!(r#"{{"pins":[{{"media":["{pin}"]}},{{"media":["{dropped}"],"deleted":true}}],"icons":[{{"media":"{icon}"}}]}}"#),
        );
        write(paths.map_data().join("s").join("m").join("packs").join("p.json"), format!(r#"{{"pins":[{{"media":["{packed}"]}}]}}"#));
        fs::write(media.join("staged.tmp"), "x").unwrap();

        let found: Vec<_> =
            unused(&paths).unwrap().into_iter().map(|(file, _)| file.file_name().unwrap().to_str().unwrap().to_owned()).collect();
        assert_eq!(found.len(), 2, "a deleted pin's file is unused too");
        assert!(found.contains(&loose) && found.contains(&dropped));
        write(paths.map_data().join("s").join("bad").join("progress.json"), "{ not json".to_owned());
        assert!(unused(&paths).is_err() && clean_up(&paths).is_err());
        assert!(media.join(&loose).exists());

        fs::remove_file(paths.map_data().join("s").join("bad").join("progress.json")).unwrap();
        assert!(clean_up(&paths).unwrap() > 0);
        assert!(!media.join(&loose).exists() && media.join(&pin).exists() && media.join(&packed).exists() && media.join(&icon).exists());
        assert!(media.join("staged.tmp").exists(), "a file not named by its content is not ours to remove");
    }
}
