//! Getting the new executable in place of the running one: download beside it, swap by renames, start it.

use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{self, Cursor},
    mem,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{self, Command},
};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use windows_sys::{
    Win32::{
        Foundation::ERROR_CANCELLED,
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::w,
};
use zip::ZipArchive;

use crate::feed::{File, Release, secure};

/// The flag a restarted Impulse starts with, followed by the pid of the one it replaces.
const RESTARTED: &str = "--restarted";
/// The one entry of a release's zip.
const ENTRY: &str = "Impulse.exe";
/// The most a download, and the executable in it, may weigh: our own cap, not `fetch::MAX_BODY`, which an installed
/// build cannot raise for the release that would.
const MAX_SIZE: u64 = 256 << 20;

/// `exe`'s sibling named like it plus `suffix`.
fn beside(exe: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = exe.file_name().unwrap_or_default().to_owned();
    name.push(suffix);
    exe.with_file_name(name)
}

impl File {
    /// Its contents, `most` bytes at most: an error unless they are the digest's.
    pub fn get(&self, most: u64) -> Result<Vec<u8>> {
        get(&self.url, &self.sha256, most)
    }
}

fn get(url: &str, sha256: &str, most: u64) -> Result<Vec<u8>> {
    ensure!(secure(url), "the download is not https");
    let stream = fetch::open(url)?;
    ensure!(stream.status == 200, "the download answered {}", stream.status);
    let body = disk::bounded(stream.body, most).context("read the download")?;
    verify(&body, sha256)?;
    Ok(body)
}

/// Downloads the release to `<exe>.new`, unzipped when the release is a zip. A body that is not the digest's is never
/// written, nor opened as a zip.
pub fn download(release: &Release, exe: &Path) -> Result<()> {
    let body = get(&release.url, &release.sha256, MAX_SIZE)?;
    let bytes = if release.zip { unzip(&body)? } else { body };
    disk::replace(&beside(exe, ".new"), &bytes)
}

/// The bytes of the archive's `Impulse.exe`, and nothing else of it.
fn unzip(archive: &[u8]) -> Result<Vec<u8>> {
    let mut zip = ZipArchive::new(Cursor::new(archive)).context("the download is not a zip")?;
    // A header may lie about the size: the read is bounded.
    let entry = zip.by_name(ENTRY).context("the zip has no Impulse.exe")?;
    disk::bounded(entry, MAX_SIZE).context("read Impulse.exe in the zip")
}

fn verify(body: &[u8], sha256: &str) -> Result<()> {
    ensure!(format!("{:x}", Sha256::digest(body)) == sha256, "the download does not match its digest");
    Ok(())
}

/// Puts what `download` fetched where the running `exe` is. Windows renames a running executable but never
/// overwrites it, so it goes to `<exe>.old` first; if the second step fails it comes back, or Impulse would not start.
pub fn swap(exe: &Path) -> Result<()> {
    let (old, new) = (beside(exe, ".old"), beside(exe, ".new"));
    ensure!(new.is_file(), "the downloaded executable is missing");
    fs::remove_file(&old).ok();
    disk::rename(exe, &old).context("move the running executable aside")?;
    if let Err(e) = disk::rename(&new, exe) {
        if let Err(back) = disk::rename(&old, exe) {
            log::error!("the executable is not back in place: {back}");
        }
        return Err(e).context("put the new executable in place");
    }
    Ok(())
}

/// Removes what a swap left: `<exe>.old` once its process is gone, and a download nothing swapped in.
pub fn cleanup(exe: &Path) {
    for suffix in [".old", ".new"] {
        let leftover = beside(exe, suffix);
        if leftover.exists()
            && let Err(e) = fs::remove_file(&leftover)
        {
            log::warn!("{} not removed: {e}", leftover.display());
        }
    }
}

/// Starts `exe`, which waits for this process to end before it claims the one instance.
pub fn restart(exe: &Path) -> Result<()> {
    let child = Command::new(exe).arg(RESTARTED).arg(process::id().to_string()).spawn().context("start the new executable")?;
    // Not waited for: it outlives this process.
    drop(child);
    Ok(())
}

/// Starts `exe` with `args` as administrator through UAC's prompt, as `restart` does: `false` when the user declined it.
pub fn restart_elevated(exe: &Path, args: &[&str]) -> Result<bool> {
    let wide = |text: &OsStr| text.encode_wide().chain([0]).collect::<Vec<u16>>();
    let (file, parameters) = (wide(exe.as_os_str()), wide(OsStr::new(&parameters(process::id(), args))));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("runas"),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // SAFETY: the strings are NUL-terminated and outlive the call; `info` carries its own size.
    if unsafe { ShellExecuteExW(&mut info) } != 0 {
        return Ok(true);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_CANCELLED as i32) {
        return Ok(false);
    }
    Err(error).context("start the executable as administrator")
}

/// The command line `restart_elevated` passes: the restart flag and `pid`, then `args`, one holding a space quoted.
fn parameters(pid: u32, args: &[&str]) -> String {
    let mut line = format!("{RESTARTED} {pid}");
    for arg in args {
        line.push(' ');
        if arg.contains(' ') {
            line.push_str(&format!("\"{arg}\""));
        } else {
            line.push_str(arg);
        }
    }
    line
}

/// The pid of the Impulse this one replaces, when `args` are the ones `restart` passes.
pub fn restarted(mut args: impl Iterator<Item = OsString>) -> Option<u32> {
    args.find(|arg| arg == RESTARTED)?;
    args.next()?.to_str()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

    use super::*;

    fn zipped(name: &str, bytes: &[u8]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file(name, SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)).unwrap();
        zip.write_all(bytes).unwrap();
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn a_body_is_taken_only_for_its_digest() {
        let digest = format!("{:x}", Sha256::digest(b"exe"));
        assert!(verify(b"exe", &digest).is_ok());
        assert!(verify(b"exe!", &digest).is_err());
    }

    #[test]
    fn a_zip_gives_its_executable_and_only_one_of_that_name() {
        let exe = b"MZ".repeat(1000);
        assert_eq!(unzip(&zipped("Impulse.exe", &exe)).unwrap(), exe);
        for name in ["Other.exe", "impulse.exe", "bin/Impulse.exe", "Impulse.exe/"] {
            assert!(unzip(&zipped(name, &exe)).is_err(), "{name}");
        }
        assert!(unzip(b"not a zip").is_err());
    }

    #[test]
    fn the_new_executable_takes_the_old_ones_place_and_the_old_one_stays_beside_it() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let (exe, new) = (dir.join("Impulse.exe"), dir.join("Impulse.exe.new"));
        fs::write(&exe, "old").unwrap();
        fs::write(&new, "new").unwrap();
        swap(&exe).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "new");
        assert_eq!(fs::read_to_string(dir.join("Impulse.exe.old")).unwrap(), "old");
        assert!(!new.exists());
        cleanup(&exe);
        assert!(!dir.join("Impulse.exe.old").exists());
    }

    #[test]
    fn a_swap_without_the_download_leaves_the_executable_where_it_was() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let exe = dir.join("Impulse.exe");
        fs::write(&exe, "old").unwrap();
        assert!(swap(&exe).is_err());
        assert_eq!(fs::read_to_string(&exe).unwrap(), "old");
        assert!(!dir.join("Impulse.exe.old").exists());
    }

    #[test]
    fn an_elevated_restart_names_its_pid_first_and_quotes_what_holds_a_space() {
        assert_eq!(parameters(42, &[]), "--restarted 42");
        assert_eq!(parameters(42, &["--tab", r"C:\My Games\g.exe"]), r#"--restarted 42 --tab "C:\My Games\g.exe""#);
        let line = parameters(7, &["a b"]);
        assert_eq!(restarted(line.split(' ').map(OsString::from)), Some(7));
    }

    #[test]
    fn a_restart_names_the_pid_it_waits_for() {
        let args = |list: &[&str]| restarted(list.iter().map(OsString::from));
        assert_eq!(args(&["--restarted", "4242"]), Some(4242));
        assert_eq!(args(&["x", "--restarted", "7"]), Some(7));
        assert_eq!((args(&[]), args(&["--restarted"]), args(&["--restarted", "soon"])), (None, None, None));
    }
}
