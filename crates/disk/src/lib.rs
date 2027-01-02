//! Files the app keeps between runs.

mod seal;
mod stored;

use std::{
    fs::{self, File, Metadata},
    io::{self, ErrorKind, Read, Seek, SeekFrom, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    process, ptr,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::Duration,
};

use anyhow::{Context, Result};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

pub use seal::{protect, read_sealed, unprotect, write_sealed};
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

/// `None` for a file or a folder that is not there.
pub fn found<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

/// All of `from`; past `most` bytes it is an error, `FileTooLarge`.
pub fn bounded(from: impl Read, most: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    // Judged by the bytes that came: the size a header or a listing tells may be wrong.
    from.take(most + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > most {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(bytes)
}

/// [`bounded`] of a file; one that is larger already is not read.
pub fn bounded_file(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    if file.metadata()?.len() > most {
        return Err(ErrorKind::FileTooLarge.into());
    }
    bounded(file, most)
}

/// Whether two paths name one folder: through links, else by their text in any case.
pub fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.as_os_str().eq_ignore_ascii_case(b.as_os_str()),
    }
}

/// Removes `dir` and everything in it, and the folder it leads to when it is a link itself. A link inside goes, not
/// what it leads to.
pub fn erase(dir: &Path) -> io::Result<()> {
    let Some(real) = found(fs::canonicalize(dir))? else { return Ok(()) };
    if real.parent().is_none() {
        return Err(ErrorKind::InvalidInput.into());
    }
    fs::remove_dir_all(&real)?;
    found(fs::remove_dir(dir)).map(|_| ())
}

/// Bytes under `path`, a file or a folder (blocking); what cannot be read counts as nothing.
pub fn size(path: &Path) -> u64 {
    fs::symlink_metadata(path).map_or(0, |meta| sized(path, &meta))
}

/// The bytes this user may still write on the drive of the folder `dir`; `None` when Windows does not tell.
pub fn free(dir: &Path) -> Option<u64> {
    let name: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the name is NUL-terminated and the one output is ours.
    let told = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut free, ptr::null_mut(), ptr::null_mut()) };
    (told != 0).then_some(free)
}

/// The files go by their folder's listing, which has the sizes: asking each by its path takes many times longer.
fn sized(path: &Path, meta: &Metadata) -> u64 {
    if !meta.is_dir() {
        return meta.len();
    }
    let entries = fs::read_dir(path).into_iter().flatten().flatten();
    entries.map(|entry| entry.metadata().map_or(0, |meta| sized(&entry.path(), &meta))).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(at: &Path, to: &Path) {
        let made = process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(at).arg(to).output().unwrap();
        assert!(made.status.success(), "mklink failed");
    }

    #[test]
    fn an_erased_folder_goes_whole_and_what_its_links_lead_to_stays() {
        let temp = tempfile::tempdir().unwrap();
        let (data, other) = (temp.path().join("Impulse"), temp.path().join("other"));
        fs::create_dir_all(data.join("a/b")).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(data.join("a/b/file"), "x").unwrap();
        fs::write(other.join("theirs"), "x").unwrap();
        link(&data.join("a").join("link"), &other);
        erase(&data).unwrap();
        assert!(!data.exists());
        assert!(other.join("theirs").exists());
        erase(&data).unwrap();
    }

    #[test]
    fn a_folder_moved_behind_a_link_goes_with_the_link() {
        let temp = tempfile::tempdir().unwrap();
        let (data, moved) = (temp.path().join("Impulse"), temp.path().join("moved"));
        fs::create_dir(&moved).unwrap();
        fs::write(moved.join("file"), "x").unwrap();
        link(&data, &moved);
        erase(&data).unwrap();
        assert!(!moved.exists());
        assert!(fs::symlink_metadata(&data).is_err());
    }

    #[test]
    fn a_folders_size_counts_what_lies_deeper_and_a_missing_one_is_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::write(dir.join("one"), [0; 5]).unwrap();
        fs::write(dir.join("a/b/two"), [0; 7]).unwrap();
        assert_eq!((size(dir), size(&dir.join("one")), size(&dir.join("none"))), (12, 5, 0));
        assert!(free(dir).is_some_and(|bytes| bytes > 0) && free(&dir.join("none")).is_none());
    }

    #[test]
    fn replace_takes_a_long_name_and_leaves_no_temporary_file_when_it_fails() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let long = dir.join(format!("{}.json", "a".repeat(250)));
        replace(&long, b"ok").unwrap();
        assert_eq!(fs::read(&long).unwrap(), b"ok");
        let blocked = dir.join("dir");
        fs::create_dir_all(&blocked).unwrap();
        assert!(replace(&blocked, b"data").is_err());
        assert!(fs::read_dir(dir).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(TEMP)));
    }

    #[test]
    fn a_staged_file_is_there_once_published_and_gone_when_dropped() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let mut kept = stage(dir).unwrap();
        kept.write_all(b"kept").unwrap();
        kept.publish(&dir.join("kept")).unwrap();
        stage(dir).unwrap().write_all(b"dropped").unwrap();
        let names: Vec<_> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!((names, fs::read(dir.join("kept")).unwrap()), (vec!["kept".into()], b"kept".to_vec()));
    }

    #[test]
    fn a_bounded_read_is_whole_or_an_error() {
        assert_eq!(bounded(&b"four"[..], 4).unwrap(), b"four");
        assert_eq!(bounded(&b"fives"[..], 4).unwrap_err().kind(), ErrorKind::FileTooLarge);
    }

    #[test]
    fn same_dir_treats_different_windows_casing_as_equal() {
        let temp = tempfile::tempdir().unwrap();
        let sub = temp.path().join("WandApp");
        fs::create_dir_all(&sub).unwrap();
        let upper = PathBuf::from(sub.to_string_lossy().to_uppercase());
        let lower = PathBuf::from(sub.to_string_lossy().to_lowercase());
        assert!(same_dir(&upper, &lower));
    }

    #[cfg(windows)]
    #[test]
    fn rename_retries_past_a_transient_sharing_lock() {
        use std::os::windows::fs::OpenOptionsExt;

        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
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
    }
}
