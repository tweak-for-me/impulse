//! Our copy of Wand's trainer files, for a PC without Wand: read from WeMod's public Squirrel feed, only the files that
//! run trainers, laid out as an install (`<data dir>/wand-files/app-<version>`).

use std::{
    cell::{Cell, OnceCell, RefCell},
    fs::{self, File},
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process,
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
};

use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind};
use zip::ZipArchive;

use crate::{
    install::{self, Install, PUBLISHERS},
    texts::{FILES_UNSIGNED, text},
};

const FEED: &str = "https://storage-cdn.wemod.com/app/releases/stable/";
const DIR: &str = "wand-files";
const STAGING: &str = ".staging-";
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

/// A package of the feed.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    file: String,
    label: String,
    version: Vec<u32>,
    size: u64,
}

impl Release {
    pub fn label(&self) -> String {
        self.label.clone()
    }

    fn url(&self) -> String {
        format!("{FEED}{}", self.file)
    }
}

/// The feed's newest full package (blocking).
pub fn latest() -> Result<Release> {
    let offline = || Failure::new(FailureKind::Offline);
    // With a query, as Squirrel asks: the CDN's cache keeps the bare list for days.
    let answer = fetch::get(&format!("{FEED}RELEASES?id=Wand"), None).context("Wand's release list").context(offline())?;
    if answer.status != 200 {
        return Err(anyhow!("Wand's release list answered {}", answer.status).context(offline()));
    }
    pick_latest(&String::from_utf8_lossy(&answer.body)).context("Wand's release list names no package")
}

/// `<SHA1> <file> <size>` per line: the full package of the highest version, by number (12.100 beats 12.76). A line
/// that does not read is skipped, and a delta is not a package.
fn pick_latest(feed: &str) -> Option<Release> {
    feed.lines().filter_map(release).max_by(|a, b| a.version.cmp(&b.version))
}

fn release(line: &str) -> Option<Release> {
    let mut words = line.trim_start_matches('\u{feff}').split_whitespace();
    let (Some(sha), Some(file), Some(size), None) = (words.next(), words.next(), words.next(), words.next()) else { return None };
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let label = file.strip_prefix("Wand-")?.strip_suffix("-full.nupkg")?;
    // The label names a folder: digits and dots only.
    if !label.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let version = label.split('.').map(str::parse).collect::<Result<Vec<u32>, _>>().ok()?;
    let size = size.parse().ok().filter(|size| *size > 0)?;
    Some(Release { file: file.to_owned(), label: label.to_owned(), version, size })
}

fn root(data_dir: &Path) -> PathBuf {
    data_dir.join(DIR)
}

/// Our copy's newest install (blocking).
pub fn newest(data_dir: &Path) -> Option<Install> {
    install::newest_in(&root(data_dir))
}

pub fn is_ours(data_dir: &Path, install: &Install) -> bool {
    match (fs::canonicalize(install.root()), fs::canonicalize(root(data_dir))) {
        (Ok(install), Ok(ours)) => install.starts_with(ours),
        _ => install.root().starts_with(root(data_dir)),
    }
}

/// Whether `latest` is newer than `install`, which is ours: a real install updates itself.
pub fn newer(data_dir: &Path, install: &Install, latest: &Release) -> bool {
    is_ours(data_dir, install) && latest.version.as_slice() > install.version()
}

/// Removes every version but the newest and any staging folder left by an ended start (blocking); what cannot be
/// removed (a file in use) stays for a later start.
pub fn prune(data_dir: &Path) {
    // Listed before the newest is picked: a copy published meanwhile is in neither, and stays.
    let listed: Vec<_> = fs::read_dir(root(data_dir)).into_iter().flatten().flatten().collect();
    let keep = newest(data_dir).map(|newest| newest.root().to_owned());
    let own = format!("{STAGING}{}-", process::id());
    for entry in listed {
        let name = entry.file_name().to_string_lossy().into_owned();
        let stale = match name.starts_with(STAGING) {
            true => !name.starts_with(&own),
            false => name.starts_with("app-") && keep.as_deref() != Some(entry.path().as_path()),
        };
        if stale && let Err(e) = fs::remove_dir_all(entry.path()) {
            log::debug!("Wand files: {name} stays: {e}");
        }
    }
}

/// Downloads `release`'s trainer files into our copy and returns it (blocking). `progress(done, total)` counts the
/// package's bytes fetched; `false` (nobody listens) stops and keeps nothing, and so does `installing` answering
/// `false`, asked once the files are checked and before they are put in place.
pub fn get(
    data_dir: &Path,
    release: &Release,
    progress: impl FnMut(u64, u64) -> bool,
    installing: impl FnOnce() -> bool,
) -> Result<Install> {
    let root = root(data_dir);
    let target = root.join(format!("app-{}", release.label));
    if let Some(kept) = install::resolve(&target).filter(|kept| kept.root() == target) {
        return Ok(kept);
    }
    let staging = Staging::new(&root)?;
    let url = release.url();
    let range = pinned(|from, len| fetch::range(&url, from, len));
    let read = |from, len| range(from, len).context(Failure::new(FailureKind::Offline));
    let files = extract(read, release.size, staging.path(), progress)?;
    verify(&files)?;
    ensure!(install::resolve(staging.path()).is_some(), "the package lacks Wand's trainer files");
    ensure!(installing(), "nobody is waiting for the files");
    // A folder of the version that is not complete: an ended copy, in no use.
    if target.exists() {
        fs::remove_dir_all(&target).with_context(|| format!("remove {}", target.display()))?;
    }
    staging.publish(&target)?;
    log::info!("Wand files {}: {} files", release.label, files.len());
    install::resolve(&target).context("the files are not where they were put")
}

/// Every file must be signed by WeMod: the package's SHA-1 covers all of it, comes from the same host, and proves
/// nothing more.
fn verify(files: &[PathBuf]) -> Result<()> {
    for file in files {
        agent::signed(file, PUBLISHERS).context(Failure::new(FailureKind::Refused).saying(text(FILES_UNSIGNED)))?;
    }
    Ok(())
}

/// A folder beside the install that is removed unless published.
struct Staging(Option<PathBuf>);

impl Staging {
    fn new(root: &Path) -> Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = root.join(format!("{STAGING}{}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&path).with_context(|| format!("create {}", path.display()))?;
        Ok(Self(Some(path)))
    }

    fn path(&self) -> &Path {
        self.0.as_deref().unwrap_or(Path::new(""))
    }

    fn publish(mut self, to: &Path) -> Result<()> {
        disk::rename(self.path(), to).with_context(|| format!("move the files to {}", to.display()))?;
        self.0 = None;
        Ok(())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_dir_all(path);
        }
    }
}

/// `range` as bytes, with a server that must go on serving the same file: a changed ETag is a package replaced
/// midway, and what was read before would not fit what comes after.
fn pinned(range: impl Fn(u64, u64) -> Result<fetch::Response>) -> impl Fn(u64, u64) -> Result<Vec<u8>> {
    let first = OnceCell::new();
    move |from, len| {
        let answer = range(from, len)?;
        ensure!(answer.status == 206, "the server answered {} to a range", answer.status);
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
/// in it; `progress` as in [`get`]. Returns the files written.
fn extract(
    get: impl Fn(u64, u64) -> Result<Vec<u8>>,
    size: u64,
    dest: &Path,
    progress: impl FnMut(u64, u64) -> bool,
) -> Result<Vec<PathBuf>> {
    let plan = Rc::new(Plan::default());
    plan.ahead.set(BLOCK);
    let mut archive =
        ZipArchive::new(Ranged { size, at: 0, get, progress, block: None, plan: plan.clone() }).map_err(|e| fault(&plan, e))?;
    let (mut picks, mut unpacked) = (Vec::new(), 0u64);
    for index in 0..archive.len() {
        let entry = archive.by_index_data(index).map_err(|e| fault(&plan, e))?;
        let Some(path) = entry.enclosed_name().and_then(|path| slashed(&path)) else { continue };
        if entry.is_file()
            && let Some(inner) = wanted(&path)
        {
            unpacked = unpacked.saturating_add(entry.size());
            picks.push(Pick { index, path: inner.to_owned(), header: entry.header_start(), packed: entry.compressed_size() });
        }
    }
    ensure!(unpacked <= MAX_UNPACKED, "the package holds more files than Wand's trainer files");
    ensure!(!picks.is_empty(), "the package holds no trainer files");
    // In the order they lie, each read from one request.
    picks.sort_by_key(|pick| pick.header);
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
mod tests;
