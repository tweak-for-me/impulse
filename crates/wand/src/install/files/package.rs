//! The trainer files out of a package on the server: a zip read by ranges, only the entries we keep.

use std::{
    cell::{Cell, OnceCell, RefCell},
    fs::{self, File},
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind};
use zip::ZipArchive;

use crate::install;

// Where the package keeps the app.
const ROOT: &str = "lib/net45/";
// The central directory comes in blocks of this size; an entry's data in larger ones, never past the entry.
const BLOCK: u64 = 1 << 20;
const AHEAD: u64 = 4 << 20;
const LEAST: u64 = 16 << 10;
// A local header is 30 bytes and its name; the room covers names and extra fields.
const HEADER_ROOM: u64 = 1 << 10;
// What a package may say it holds of the files taken: a bound on the disk it can fill.
const MAX_UNPACKED: u64 = 1 << 30;

/// `range` as bytes, with a server that must go on serving the same file: a changed ETag is a package replaced
/// midway, and what was read before would not fit what comes after. Only an answer that never came is `Offline`.
pub(super) fn pinned(range: impl Fn(u64, u64) -> Result<fetch::Response>) -> impl Fn(u64, u64) -> Result<Vec<u8>> {
    let first = OnceCell::new();
    move |from, len| {
        let answer = range(from, len).context(Failure::new(FailureKind::Offline))?;
        if answer.status != 206 {
            return Err(anyhow!("the server answered {} to a range", answer.status).context(Failure::new(FailureKind::Server)));
        }
        ensure!(*first.get_or_init(|| answer.etag.clone()) == answer.etag, "the package changed while it was read");
        Ok(answer.body)
    }
}

/// The path inside the install (`resources/...`) of an entry we keep, from its normalized name in the package.
fn wanted(name: &str) -> Option<&str> {
    let inner = name.strip_prefix(ROOT)?;
    let under = inner.strip_prefix(install::UNPACKED)?.strip_prefix('/')?;
    // A colon names a stream of a file; a backslash would be a separator on disk and none in the package.
    if under.contains([':', '\\']) {
        return None;
    }
    let lib = under.strip_prefix(install::TRAINERLIB).and_then(|rest| rest.strip_prefix('/'));
    let kept = lib.is_some_and(|file| !file.is_empty() && !file.ends_with('/'))
        || under == install::GAME_LAUNCHER
        || install::OVERLAYS.contains(&under);
    kept.then_some(inner)
}

/// A name inside the package as `a/b/c`, whatever separators and `..` it was written with.
fn slashed(path: &Path) -> Option<String> {
    let parts = path.components().map(|part| part.as_os_str().to_str()).collect::<Option<Vec<_>>>()?;
    Some(parts.join("/"))
}

struct Pick {
    index: usize,
    path: String,
    header: u64,
    packed: u64,
}

/// Reads the wanted entries of the zip of `size` bytes that `get(from, len)` serves into `dest`, in the order they lie
/// in it; `progress` as in `files::get`. Returns the files written.
pub(super) fn extract(
    get: impl Fn(u64, u64) -> Result<Vec<u8>>,
    size: u64,
    dest: &Path,
    progress: impl FnMut(u64, u64) -> bool,
) -> Result<Vec<PathBuf>> {
    let plan = Rc::new(Plan::default());
    plan.ahead.set(BLOCK);
    let ranged = Ranged { size, at: 0, get, progress, block: None, plan: plan.clone() };
    let mut archive = ZipArchive::new(ranged).map_err(|e| fault(&plan, e))?;
    let picks = picks(&mut archive, &plan)?;
    plan.total.set(picks.iter().map(|pick| pick.packed).sum::<u64>().max(1));
    plan.ahead.set(AHEAD);
    let mut files = Vec::with_capacity(picks.len());
    for pick in &picks {
        plan.end.set(pick.header + HEADER_ROOM + pick.packed);
        let mut entry = archive.by_index(pick.index).map_err(|e| fault(&plan, e))?;
        let file = dest.join(&pick.path);
        fs::create_dir_all(file.parent().unwrap_or(dest)).with_context(|| format!("create the folder of {}", pick.path))?;
        let mut out = BufWriter::new(File::create(&file).with_context(|| format!("create {}", pick.path))?);
        // The zip's reader checks the entry's CRC and its declared size.
        io::copy(&mut entry, &mut out).map_err(|e| fault(&plan, e))?;
        out.flush().with_context(|| format!("write {}", pick.path))?;
        files.push(file);
    }
    Ok(files)
}

/// The entries we keep, in the order they lie, so each is read from one request.
fn picks<R: Read + Seek>(archive: &mut ZipArchive<R>, plan: &Plan) -> Result<Vec<Pick>> {
    let (mut picks, mut unpacked) = (Vec::new(), 0u64);
    for index in 0..archive.len() {
        let entry = archive.by_index_data(index).map_err(|e| fault(plan, e))?;
        let Some(path) = entry.enclosed_name().and_then(|path| slashed(&path)) else { continue };
        let Some(inner) = wanted(&path).filter(|_| entry.is_file()) else { continue };
        unpacked = unpacked.saturating_add(entry.size());
        picks.push(Pick { index, path: inner.to_owned(), header: entry.header_start(), packed: entry.compressed_size() });
    }
    ensure!(unpacked <= MAX_UNPACKED, "the package holds more files than Wand's trainer files");
    ensure!(!picks.is_empty(), "the package holds no trainer files");
    picks.sort_by_key(|pick| pick.header);
    Ok(picks)
}

/// The error a failed range left behind, else `error`.
fn fault(plan: &Plan, error: impl Into<anyhow::Error>) -> anyhow::Error {
    plan.error.take().unwrap_or_else(|| error.into().context("the package is damaged"))
}

/// What the reader and `extract` tell each other: how much to ask for, and what went wrong.
#[derive(Default)]
struct Plan {
    /// The most one request asks for.
    ahead: Cell<u64>,
    /// Where the entry being read ends in the package, 0 outside an entry.
    end: Cell<u64>,
    /// The compressed bytes to fetch for the entries, 0 until they are known.
    total: Cell<u64>,
    fetched: Cell<u64>,
    error: RefCell<Option<anyhow::Error>>,
}

/// A `Read + Seek` over a remote file: one block held, refilled by `get(from, len)` when a read leaves it.
struct Ranged<G, P> {
    size: u64,
    at: u64,
    get: G,
    progress: P,
    block: Option<(u64, Vec<u8>)>,
    plan: Rc<Plan>,
}

impl<G: Fn(u64, u64) -> Result<Vec<u8>>, P: FnMut(u64, u64) -> bool> Ranged<G, P> {
    fn holds(&self, at: u64) -> bool {
        self.block.as_ref().is_some_and(|(from, bytes)| *from <= at && at < *from + bytes.len() as u64)
    }

    fn fail(&self, error: anyhow::Error) -> io::Error {
        *self.plan.error.borrow_mut() = Some(error);
        io::Error::other("a range failed")
    }

    fn fill(&mut self) -> io::Result<()> {
        let plan = self.plan.clone();
        let ahead = plan.ahead.get();
        let want = match plan.end.get() {
            0 => ahead,
            end => end.saturating_sub(self.at).clamp(LEAST, ahead),
        }
        .min(self.size);
        // A request that would reach the end is moved back to end there, so a search from the end finds it held.
        let from = if self.at + want >= self.size { self.size - want } else { self.at };
        let bytes = (self.get)(from, want).map_err(|e| self.fail(e))?;
        let len = bytes.len() as u64;
        if len == 0 || len > want || from + len <= self.at {
            return Err(self.fail(anyhow!("the server's range does not hold what was asked")));
        }
        let total = plan.total.get();
        if total > 0 {
            plan.fetched.set(plan.fetched.get() + len);
            if !(self.progress)(plan.fetched.get().min(total), total) {
                return Err(self.fail(anyhow!("nobody is waiting for the files")));
            }
        }
        self.block = Some((from, bytes));
        Ok(())
    }
}

impl<G: Fn(u64, u64) -> Result<Vec<u8>>, P: FnMut(u64, u64) -> bool> Read for Ranged<G, P> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() || self.at >= self.size {
            return Ok(0);
        }
        if !self.holds(self.at) {
            self.fill()?;
        }
        let Some((from, bytes)) = &self.block else { return Err(io::ErrorKind::UnexpectedEof.into()) };
        let start = (self.at - from) as usize;
        let len = buf.len().min(bytes.len() - start);
        buf[..len].copy_from_slice(&bytes[start..start + len]);
        self.at += len as u64;
        Ok(len)
    }
}

impl<G, P> Seek for Ranged<G, P> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let next = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.size.checked_add_signed(by),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
        };
        self.at = next.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "a seek before the start"))?;
        Ok(self.at)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

    use super::*;
    use crate::install::files::tests::walk;

    const APP: &str = "lib/net45/resources/app.asar.unpacked/static/unpacked/";

    #[test]
    fn only_the_trainer_files_are_wanted_by_their_path_in_the_install() {
        let path = |rest: &str| wanted(&format!("{APP}{rest}")).map(str::to_owned);
        let inside = |rest: &str| Some(format!("resources/app.asar.unpacked/static/unpacked/{rest}"));
        assert_eq!(path("trainerlib/tophat_service_x64.dll"), inside("trainerlib/tophat_service_x64.dll"));
        assert_eq!(path("trainerlib/stub/TrainerLib_x64.dll"), inside("trainerlib/stub/TrainerLib_x64.dll"));
        assert_eq!(path("auxiliary/GameLauncher.exe"), inside("auxiliary/GameLauncher.exe"));
        assert_eq!(path("overlay/overlay_game_x64.dll"), inside("overlay/overlay_game_x64.dll"));
        for other in [
            "trainerlib/",
            "trainerlib/stub/",
            "auxiliary/WandAuxiliaryService.exe",
            "overlay/overlay_addon.node",
            "icon.ico",
            "trainerlib/a.dll:x",
        ] {
            assert_eq!(path(other), None, "{other}");
        }
        assert_eq!(wanted("lib/net45/trainerlib/a.dll"), None);
        assert_eq!(wanted("other/resources/app.asar.unpacked/static/unpacked/trainerlib/a.dll"), None);
    }

    /// Bytes that deflate hardly at all (xorshift).
    fn noise(len: usize) -> Vec<u8> {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        (0..len).map(|_| (next() >> 24) as u8).collect()
    }

    fn package(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, data) in entries {
            match name.ends_with('/') {
                true => zip.add_directory(name, options).unwrap(),
                false => {
                    zip.start_file(name, options).unwrap();
                    zip.write_all(data).unwrap();
                }
            }
        }
        zip.finish().unwrap().into_inner()
    }

    fn memory(bytes: &[u8]) -> impl Fn(u64, u64) -> Result<Vec<u8>> + '_ {
        move |from, len| Ok(bytes[from as usize..(from + len).min(bytes.len() as u64) as usize].to_vec())
    }

    /// The wanted entries come first in the package and an unwanted big one last, as the real package lays them out.
    fn sample() -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
        let wanted: Vec<_> = [
            ("trainerlib/tophat_service_x64.dll", noise(3 << 20)),
            ("trainerlib/stub/TrainerLib_x64.dll", b"stub".repeat(100)),
            ("auxiliary/GameLauncher.exe", b"launcher".repeat(500)),
            ("overlay/overlay_game_x64.dll", noise(100_000)),
        ]
        .map(|(name, data)| (format!("{APP}{name}"), data))
        .into();
        let mut entries = vec![(format!("{APP}trainerlib/"), Vec::new())];
        entries.extend(wanted.iter().cloned());
        entries.extend([
            (format!("{APP}overlay/overlay_addon.node"), noise(50_000)),
            ("lib/net45/Wand.exe".to_owned(), b"app".to_vec()),
            // Normalizes to a name that is not wanted; the second leaves the package and is not an entry at all.
            (format!("{APP}trainerlib/../../../../evil.dll"), b"evil".to_vec()),
            (format!("{APP}trainerlib/../../../../../../../../evil.dll"), b"evil".to_vec()),
            (format!("{APP}capture/big.bin"), noise(8 << 20)),
        ]);
        (package(&entries), wanted)
    }

    #[test]
    fn the_wanted_entries_are_extracted_from_a_package_read_by_ranges() {
        let (zip, wanted) = sample();
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path();
        let fetched = Cell::new(0);
        let get = |from, len| {
            fetched.set(fetched.get() + len);
            memory(&zip)(from, len)
        };
        let mut seen = Vec::new();
        let files = extract(get, zip.len() as u64, dest, |done, total| {
            seen.push((done, total));
            true
        })
        .unwrap();
        assert_eq!(files.len(), 4);
        for (name, data) in &wanted {
            let inside = name.strip_prefix(ROOT).unwrap();
            assert_eq!(&fs::read(dest.join(inside)).unwrap(), data, "{inside}");
        }
        assert!(!dest.join("evil.dll").exists() && !dest.parent().unwrap().join("evil.dll").exists());
        let written: usize = walk(dest).len();
        assert_eq!(written, 4, "nothing else is written");
        assert!(
            fetched.get() < zip.len() as u64 / 2,
            "the big entry past the wanted ones is not fetched: {} of {}",
            fetched.get(),
            zip.len()
        );
        assert!(seen.windows(2).all(|pair| pair[0].0 <= pair[1].0) && seen.iter().all(|(done, total)| done <= total), "{seen:?}");
        assert!(seen.len() >= 2);
    }

    #[test]
    fn a_package_whose_etag_changes_midway_is_refused() {
        let (zip, _) = sample();
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path();
        let calls = Cell::new(0);
        let range = |from, len| {
            calls.set(calls.get() + 1);
            let etag = if calls.get() <= 1 { "a" } else { "b" };
            Ok(fetch::Response { status: 206, etag: Some(etag.into()), body: memory(&zip)(from, len)?, edge: String::new(), wait: None })
        };
        let error = extract(pinned(range), zip.len() as u64, dest, |_, _| true).unwrap_err();
        assert!(format!("{error:#}").contains("changed while it was read"), "{error:#}");

        let same = |from, len| {
            Ok(fetch::Response { status: 206, etag: Some("a".into()), body: memory(&zip)(from, len)?, edge: String::new(), wait: None })
        };
        assert_eq!(extract(pinned(same), zip.len() as u64, dest, |_, _| true).unwrap().len(), 4);
        let other = |_, _| Ok(fetch::Response { status: 200, etag: None, body: Vec::new(), edge: String::new(), wait: None });
        assert!(pinned(other)(0, 1).is_err(), "a range answered by anything but a 206");
    }

    #[test]
    fn a_range_the_server_refused_is_its_error_and_only_one_that_never_came_is_offline() {
        let kind = |error| Failure::from(error).kind;
        let missing = |_, _| Ok(fetch::Response { status: 404, etag: None, body: Vec::new(), edge: String::new(), wait: None });
        assert_eq!(kind(pinned(missing)(0, 1).unwrap_err()), FailureKind::Server, "a package the server no longer has");
        assert_eq!(kind(pinned(|_, _| Err(anyhow!("connection reset")))(0, 1).unwrap_err()), FailureKind::Offline);
    }

    #[test]
    fn a_receiver_that_is_gone_stops_the_read() {
        let (zip, _) = sample();
        let temp = tempfile::tempdir().unwrap();
        let error = extract(memory(&zip), zip.len() as u64, temp.path(), |_, _| false).unwrap_err();
        assert!(format!("{error:#}").contains("nobody is waiting"), "{error:#}");
    }
}
