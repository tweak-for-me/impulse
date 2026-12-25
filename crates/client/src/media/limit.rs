//! The media limit: kept in `resources.json`, held by dropping the least recently used files.

use std::{fs, path::PathBuf, time::SystemTime};

use serde::{Deserialize, Serialize};

use super::Media;
use crate::storage::Paths;

/// Largest finite cache choice, also the ceiling for a single pin download batch.
pub const MAX_BYTES: u64 = 10 << 30;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// Bytes; `None`: no limit.
    pub limit: Option<u64>,
}

impl Default for Kept {
    fn default() -> Self {
        Self { limit: Some(MAX_BYTES) }
    }
}

fn entries(paths: &Paths) -> impl Iterator<Item = (SystemTime, u64, PathBuf)> {
    let files = Media::ALL.into_iter().flat_map(|kind| fs::read_dir(kind.dir(paths)).into_iter().flatten().flatten());
    files.filter_map(|entry| {
        // A write under way and an empty file (an absent one's mark) stay.
        if entry.file_name().to_str().is_some_and(|name| name.starts_with(disk::TEMP)) {
            return None;
        }
        let meta = entry.metadata().ok().filter(|meta| meta.is_file() && meta.len() > 0)?;
        Some((meta.modified().ok()?, meta.len(), entry.path()))
    })
}

/// Bytes the media hold (blocking), as the limit counts them.
pub(super) fn used(paths: &Paths) -> u64 {
    entries(paths).map(|(_, len, _)| len).sum()
}

/// Deletes the least recently used files until the media hold at most `limit` bytes (blocking); whether any went.
/// A file in use cannot be deleted on Windows and stays.
pub fn sweep(paths: &Paths, limit: u64) -> bool {
    let mut files: Vec<_> = entries(paths).collect();
    let before: u64 = files.iter().map(|(_, len, _)| len).sum();
    if before <= limit {
        return false;
    }
    files.sort();
    let mut total = before;
    for (_, len, path) in files {
        if total <= limit {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
    log::info!("media limit: {} MB freed", (before - total) >> 20);
    total != before
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::storage::{Stored, temp_paths};

    #[test]
    fn the_oldest_files_go_first_and_the_limit_survives_a_restart() {
        let paths = temp_paths();
        let (pictures, videos) = (paths.pictures(), paths.videos());
        let start = SystemTime::now() - Duration::from_secs(1000);
        for (index, (folder, name)) in [(&videos, "old"), (&pictures, "mid"), (&videos, "new")].into_iter().enumerate() {
            fs::create_dir_all(folder).unwrap();
            fs::write(folder.join(name), [0; 100]).unwrap();
            let file = fs::File::options().write(true).open(folder.join(name)).unwrap();
            file.set_modified(start + Duration::from_secs(index as u64 * 100)).unwrap();
        }
        // Old 0-byte absence sentinels and `.t-*` temp files must stay untouched when sweeping.
        for (name, bytes) in [("absent", &[][..]), (".t-1-0", &[1; 100][..])] {
            let path = pictures.join(name);
            fs::write(&path, bytes).unwrap();
            fs::File::options().write(true).open(&path).unwrap().set_modified(start).unwrap();
        }
        assert!(sweep(&paths, 150) && !sweep(&paths, 150));
        assert!(!videos.join("old").exists() && !pictures.join("mid").exists() && videos.join("new").exists());
        assert!(pictures.join("absent").exists() && pictures.join(".t-1-0").exists());

        assert_eq!(Stored::<Kept>::load(paths.resources()).limit, Some(10 << 30));
        Stored::<Kept>::load(paths.resources()).edit(|kept| kept.limit = Some(2 << 30));
        assert_eq!(Stored::<Kept>::load(paths.resources()).limit, Some(2 << 30));
        Stored::<Kept>::load(paths.resources()).edit(|kept| kept.limit = None);
        assert_eq!(Stored::<Kept>::load(paths.resources()).limit, None);
    }
}
