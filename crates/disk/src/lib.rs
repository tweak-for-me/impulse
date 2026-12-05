//! Files the app keeps between runs.

mod seal;
mod stored;

use std::{
    fs::{self, File},
    io::{self, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::Duration,
};

use anyhow::{Context, Result};

pub use seal::{read_sealed, write_sealed};
pub use stored::{Stored, VERSION, read, write_json, write_versioned};

/// How `replace`'s temporary files start: a folder sweep leaves them alone.
pub const TEMP: &str = ".t-";

/// Backoff for a rename past a transient lock (antivirus, indexer).
const RETRY_MS: [u64; 5] = [25, 50, 100, 200, 400];

/// Retries briefly past a transient sharing or access lock.
pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    let mut delays = RETRY_MS.into_iter();
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(error) if transient(&error, to) => match delays.next() {
                Some(ms) => thread::sleep(Duration::from_millis(ms)),
                None => return Err(error),
            },
            Err(error) => return Err(error),
        }
    }
}

/// Whether `error` may clear once another reader (such as Windows Defender) releases its handle.
fn transient(error: &io::Error, target: &Path) -> bool {
    if target.is_dir() {
        return false;
    }
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

/// Writes through a temporary file, so a crash never leaves a half-written one.
pub fn replace(path: &Path, data: &[u8]) -> Result<()> {
    let mut staged = stage(path.parent().unwrap_or(Path::new("")))?;
    staged.write_all(data).with_context(|| format!("write {}", staged.path.display()))?;
    staged.publish(path)
}

/// A file written in `dir` under a name no other writer takes, for one whose name is known only once written; it is
/// removed unless published.
pub fn stage(dir: &Path) -> Result<Staged> {
    // Two writers, in this process or another instance, must not share the temporary file.
    static NEXT: AtomicU32 = AtomicU32::new(0);
    fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    // A short name of its own: a 255-character target still fits beside it.
    let path = dir.join(format!("{TEMP}{}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let file = File::create(&path).with_context(|| format!("create {}", path.display()))?;
    Ok(Staged { file: Some(file), path })
}

pub struct Staged {
    file: Option<File>,
    path: PathBuf,
}

impl Staged {
    /// Puts it at `path`, over a file there; on a failure it is removed.
    pub fn publish(mut self, path: &Path) -> Result<()> {
        drop(self.file.take());
        // No retry: the UI's stores are saved on its thread.
        let moved = fs::rename(&self.path, path);
        if moved.is_err() {
            let _ = fs::remove_file(&self.path);
        }
        moved.with_context(|| format!("replace {}", path.display()))
    }
}

impl Write for Staged {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.file.as_mut().map_or(Ok(0), |file| file.write(bytes))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), File::flush)
    }
}

// A zip writes its directory last and goes back to its entries' heads.
impl Seek for Staged {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.as_mut().map_or(Ok(0), |file| file.seek(to))
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if self.file.take().is_some() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Whether two paths name one folder: through links, else by their text in any case.
pub fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.as_os_str().eq_ignore_ascii_case(b.as_os_str()),
    }
}

/// Bytes under `path`, a file or a folder (blocking); what cannot be read counts as nothing.
pub fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if !meta.is_dir() {
        return meta.len();
    }
    fs::read_dir(path).into_iter().flatten().flatten().map(|entry| size(&entry.path())).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_takes_a_long_name_and_leaves_no_temporary_file_when_it_fails() {
        let dir = std::env::temp_dir().join(format!("impulse-disk-replace-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let long = dir.join(format!("{}.json", "a".repeat(250)));
        replace(&long, b"ok").unwrap();
        assert_eq!(fs::read(&long).unwrap(), b"ok");
        let blocked = dir.join("dir");
        fs::create_dir_all(&blocked).unwrap();
        assert!(replace(&blocked, b"data").is_err());
        assert!(fs::read_dir(&dir).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(TEMP)));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_staged_file_is_there_once_published_and_gone_when_dropped() {
        let dir = std::env::temp_dir().join(format!("impulse-disk-stage-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut kept = stage(&dir).unwrap();
        kept.write_all(b"kept").unwrap();
        kept.publish(&dir.join("kept")).unwrap();
        stage(&dir).unwrap().write_all(b"dropped").unwrap();
        let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!((names, fs::read(dir.join("kept")).unwrap()), (vec!["kept".into()], b"kept".to_vec()));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn same_dir_treats_different_windows_casing_as_equal() {
        let dir = std::env::temp_dir().join(format!("impulse-disk-case-{}", process::id()));
        let sub = dir.join("WandApp");
        fs::create_dir_all(&sub).unwrap();
        let upper = PathBuf::from(sub.to_string_lossy().to_uppercase());
        let lower = PathBuf::from(sub.to_string_lossy().to_lowercase());
        assert!(same_dir(&upper, &lower));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn rename_retries_past_a_transient_sharing_lock() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = std::env::temp_dir().join(format!("impulse-disk-retry-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (from, to) = (dir.join("from"), dir.join("to"));
        fs::write(&from, b"new").unwrap();
        fs::write(&to, b"old").unwrap();

        let lock = fs::OpenOptions::new().read(true).share_mode(0).open(&from).unwrap();
        let holder = thread::spawn(move || {
            thread::sleep(Duration::from_millis(45));
            drop(lock);
        });
        rename(&from, &to).unwrap();
        holder.join().unwrap();
        assert_eq!(fs::read(&to).unwrap(), b"new");
        fs::remove_dir_all(dir).unwrap();
    }
}
