//! The media cache: pictures, map tiles and pin videos from public CDNs (`http(s)://`) and from a source's own URLs
//! (any other scheme, through the registry). A file per URL, named from it, in a folder per kind, so it loads at once
//! and offline; an empty file marks what the server does not have.

mod claim;
pub mod limit;
pub mod panel;
pub mod preload;
mod square;

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anyhow::{Result, anyhow, bail};
use model::{FailureKind, Image};
use sha2::{Digest, Sha256};

pub(crate) use square::thumbnail;
pub use square::{Squares, local_picture};

use crate::{
    Registry,
    storage::{Paths, hex},
};

const ABSENT: [u16; 1] = [404];
// A provider serving a window of a larger pyramid answers 403 or 410 outside it.
const ABSENT_TILE: [u16; 3] = [403, 404, 410];
const TIMEOUT: Duration = Duration::from_secs(120);
const PANEL_TIMEOUT: Duration = Duration::from_secs(10);
const SLUG_LIMIT: usize = 80;

/// A kind of cached file, in a folder of its own: sized, cleared and limited apart.
#[derive(Clone, Copy, PartialEq)]
pub enum Media {
    Pictures,
    Tiles,
    Videos,
}

impl Media {
    pub const ALL: [Self; 3] = [Self::Pictures, Self::Tiles, Self::Videos];

    pub fn dir(self, paths: &Paths) -> PathBuf {
        match self {
            Self::Pictures => paths.pictures(),
            Self::Tiles => paths.tiles(),
            Self::Videos => paths.videos(),
        }
    }
}

pub fn file(cache: &Path, url: &str) -> PathBuf {
    cache.join(name(url))
}

/// Whether the CDN already answered 404 for `url` (blocking), so nothing asks for it again.
pub(crate) fn known_missing(cache: &Path, url: &str) -> bool {
    fs::metadata(file(cache, url)).is_ok_and(|meta| meta.len() == 0)
}

/// Forgets the absences `cache` remembers for the tiles of `templates` (URLs with `{z}`, `{x}`, `{y}`), so they are
/// asked again (blocking). Matched by the file name's slug before the first `{`: a wider match only asks again.
pub fn forget_missing(cache: &Path, templates: &[&str]) {
    let Ok(entries) = fs::read_dir(cache) else { return };
    let heads: Vec<String> = templates
        .iter()
        .filter_map(|template| template.split_once('{'))
        .map(|(head, _)| head)
        .filter(|head| !head.is_empty())
        .map(slug)
        .collect();
    for entry in entries.flatten() {
        let named = entry.file_name().to_str().is_some_and(|file| heads.iter().any(|head| file.starts_with(head.as_str())));
        if named && entry.metadata().is_ok_and(|meta| meta.is_file() && meta.len() == 0) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Strips userinfo, query parameters and fragments before a URL reaches logs or errors.
pub fn safe_url(url: &str) -> String {
    let before = url.split(['?', '#']).next().unwrap_or("");
    let Some((scheme, rest)) = before.split_once("://") else { return before.to_owned() };
    let (authority, tail) = rest.split_once('/').map_or((rest, ""), |(authority, tail)| (authority, tail));
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    if tail.is_empty() && !rest.contains('/') { format!("{scheme}://{host}") } else { format!("{scheme}://{host}/{tail}") }
}

fn slug(url: &str) -> String {
    let keep = |c: char| c.is_ascii_alphanumeric() || c == '.';
    url.trim_start_matches("https://").chars().map(|c| if keep(c) { c } else { '_' }).take(SLUG_LIMIT).collect()
}

fn name(url: &str) -> String {
    format!("{}~{}", slug(url), hex(&Sha256::digest(url.as_bytes())[..8]))
}

pub enum Fetched<T = Vec<u8>> {
    Ready(T),
    /// Not on the server: remembered, never asked again.
    Absent,
    /// Failed this time.
    Retry,
}

impl<T> Fetched<T> {
    pub fn and_then<U>(self, next: impl FnOnce(T) -> Fetched<U>) -> Fetched<U> {
        match self {
            Self::Ready(value) => next(value),
            Self::Absent => Fetched::Absent,
            Self::Retry => Fetched::Retry,
        }
    }
}

/// `url`'s bytes (blocking).
pub fn load(cache: &Path, url: &str, registry: &Registry) -> Result<Vec<u8>> {
    picture(cache, url, registry)?.ok_or_else(|| anyhow!("{} does not exist", safe_url(url)))
}

/// `url`'s bytes, `None` when the server lacks it (blocking).
pub fn picture(cache: &Path, url: &str, registry: &Registry) -> Result<Option<Vec<u8>>> {
    get(cache, url, &ABSENT, registry)
}

/// A tile's bytes (blocking).
pub fn tile(cache: &Path, url: &str, registry: &Registry) -> Fetched {
    match get(cache, url, &ABSENT_TILE, registry) {
        Ok(Some(bytes)) => Fetched::Ready(bytes),
        Ok(None) => Fetched::Absent,
        Err(e) => {
            log::debug!("tile: {e:#}");
            Fetched::Retry
        }
    }
}

/// `url`'s kept bytes, never asked for (blocking); `None` when not kept or absent.
pub(crate) fn cached(cache: &Path, url: &str) -> Option<Vec<u8>> {
    fs::read(file(cache, url)).ok().filter(|bytes| !bytes.is_empty())
}

/// Whether `image` can show (blocking): a file still there, a URL the server did not answer 404 for.
pub(crate) fn usable(cache: &Path, image: &Image) -> bool {
    match image {
        Image::Url(url) => !known_missing(cache, url),
        Image::File(path) => path.is_file(),
    }
}

/// `url`'s file on disk, downloaded first when it is not there (blocking).
pub fn path(cache: &Path, url: &str, registry: &Registry) -> Result<PathBuf> {
    let file = file(cache, url);
    let kept = match fs::metadata(&file) {
        Ok(meta) => meta.len() > 0,
        Err(_) => download(&file, url, &ABSENT, registry, Download::Persist)?.is_some(),
    };
    if !kept {
        bail!("{} does not exist", safe_url(url));
    }
    touch(&file);
    Ok(file)
}

// Disk first and never revalidated: files under one URL do not change. `None`: the server lacks it.
fn get(cache: &Path, url: &str, absent: &[u16], registry: &Registry) -> Result<Option<Vec<u8>>> {
    let file = file(cache, url);
    match fs::read(&file) {
        Ok(bytes) if bytes.is_empty() => Ok(None),
        Ok(bytes) => {
            touch(&file);
            Ok(Some(bytes))
        }
        Err(_) => download(&file, url, absent, registry, Download::Cache),
    }
}

// The media limit drops the least recently used files first; a day's precision spares a write per hit.
fn touch(file: &Path) {
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    let age = fs::metadata(file).and_then(|meta| meta.modified()).map(|at| at.elapsed().unwrap_or_default());
    if age.is_ok_and(|age| age < DAY) {
        return;
    }
    let _ = fs::File::options().write(true).open(file).and_then(|file| file.set_modified(SystemTime::now()));
}

#[derive(Clone, Copy)]
enum Download {
    Cache,
    /// The file itself is wanted: one that cannot be written is an error.
    Persist,
    /// For the remote panel, which waits less: at most so many bytes.
    Panel(usize),
}

impl Download {
    fn timeout(self) -> Duration {
        if matches!(self, Self::Panel(_)) { PANEL_TIMEOUT } else { TIMEOUT }
    }
}

fn download(file: &Path, url: &str, absent: &[u16], registry: &Registry, mode: Download) -> Result<Option<Vec<u8>>> {
    let _claim = if absent == ABSENT {
        let claim = claim::Claim::take(file, mode.timeout())?;
        let kept = match mode {
            Download::Panel(limit) => disk::bounded_file(file, limit as u64),
            _ => fs::read(file),
        };
        match kept {
            Ok(bytes) => return Ok((!bytes.is_empty()).then_some(bytes)),
            Err(e) if e.kind() == ErrorKind::FileTooLarge => return Ok(None),
            Err(_) => Some(claim),
        }
    } else {
        None
    };
    let (status, body) = request(url, registry, mode)?;
    if let Download::Panel(limit) = mode
        && body.len() > limit
    {
        return Ok(None);
    }
    let bytes = if present(url, absent, status, body.is_empty())? { body } else { Vec::new() };
    match disk::replace(file, &bytes) {
        Ok(()) => {}
        Err(e) if matches!(mode, Download::Persist) => return Err(e),
        Err(e) => log::warn!("media not cached: {e:#}"),
    }
    Ok((!bytes.is_empty()).then_some(bytes))
}

fn present(url: &str, absent: &[u16], status: u16, empty: bool) -> Result<bool> {
    if absent.contains(&status) {
        return Ok(false);
    }
    if status != 200 {
        bail!("GET {}: HTTP {status}", safe_url(url));
    }
    if empty {
        bail!("GET {}: empty body", safe_url(url));
    }
    Ok(true)
}

fn web(url: &str) -> bool {
    ["http://", "https://"].iter().any(|scheme| url.get(..scheme.len()).is_some_and(|head| head.eq_ignore_ascii_case(scheme)))
}

/// A status and body: the CDN's, or a source's answer told as the status it stands for (`NotFound` 404, `Refused`
/// 403); any other failure is an error, never a status.
fn request(url: &str, registry: &Registry, mode: Download) -> Result<(u16, Vec<u8>)> {
    if web(url) {
        // CDN URLs come from remote data: guarded rejects plain HTTP, proxies and private addresses on every hop.
        let limit = if let Download::Panel(bytes) = mode { fetch::MAX_BODY.min(bytes as u64) } else { fetch::MAX_BODY };
        let response = fetch::guarded(url, &|_| true, limit, mode.timeout())?;
        return Ok((response.status, response.body));
    }
    match registry.download(url) {
        Ok(body) => Ok((200, body)),
        Err(failure) => match failure.kind {
            FailureKind::NotFound => Ok((404, Vec::new())),
            FailureKind::Refused => Ok((403, Vec::new())),
            _ => Err(anyhow!("GET {}: {failure}", safe_url(url))),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use model::{Downloads, Failure, Source, SourceId};

    use super::*;
    use crate::{
        Capabilities,
        storage::{TempPaths, temp_paths},
    };

    /// Answers `<path>` with its bytes, `gone` with `NotFound`, `refused` with `Refused`; counts requests.
    pub(super) struct Server(AtomicUsize);

    impl Source for Server {
        fn id(&self) -> SourceId {
            SourceId::new("server").unwrap()
        }
    }

    impl Downloads for Server {
        fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
            self.0.fetch_add(1, Ordering::Relaxed);
            match url.rsplit('/').next() {
                Some("gone") => Err(Failure::new(FailureKind::NotFound)),
                Some("refused") => Err(Failure::new(FailureKind::Refused)),
                Some("empty") => Ok(Vec::new()),
                _ => Ok(url.as_bytes().to_vec()),
            }
        }
    }

    /// A folder of its own and a registry with the server; `asked` counts its requests.
    pub(super) fn served() -> (TempPaths, Registry, Arc<Server>) {
        let server = Arc::new(Server(AtomicUsize::new(0)));
        let registry = Registry::default();
        registry.add(Capabilities { downloads: Some(server.clone()), ..Capabilities::default() });
        (temp_paths(), registry, server)
    }

    pub(super) fn asked(server: &Server) -> usize {
        server.0.load(Ordering::Relaxed)
    }

    #[test]
    fn a_kept_file_is_served_without_a_request_and_its_old_time_is_refreshed() {
        let (paths, registry, server) = served();
        let cache = paths.root();
        let url = "server://cdn/a.png";
        assert!(cached(cache, url).is_none() && asked(&server) == 0);
        assert_eq!(load(cache, url, &registry).unwrap(), url.as_bytes());
        assert_eq!(cached(cache, url).as_deref(), Some(url.as_bytes()));
        let kept = file(cache, url);
        let old = SystemTime::now() - Duration::from_secs(3 * 24 * 60 * 60);
        fs::File::options().write(true).open(&kept).unwrap().set_modified(old).unwrap();
        assert_eq!(load(cache, url, &registry).unwrap(), url.as_bytes());
        assert_eq!(asked(&server), 1);
        assert!(fs::metadata(&kept).unwrap().modified().unwrap() > old);
    }

    #[test]
    fn what_the_source_lacks_is_remembered_and_never_asked_again() {
        let (paths, registry, server) = served();
        let cache = paths.root();
        let url = "server://cdn/gone";
        assert!(load(cache, url, &registry).is_err() && known_missing(cache, url) && cached(cache, url).is_none());
        assert!(matches!(tile(cache, url, &registry), Fetched::Absent));
        assert!(path(cache, url, &registry).is_err());
        assert_eq!(asked(&server), 1);
    }

    #[test]
    fn a_refused_tile_is_absent_but_a_refused_picture_is_asked_again() {
        let (paths, registry, server) = served();
        let cache = paths.root();
        let url = "server://cdn/refused";
        for _ in 0..2 {
            assert!(load(cache, url, &registry).is_err() && !known_missing(cache, url));
        }
        assert_eq!(asked(&server), 2);
        assert!(matches!(tile(cache, url, &registry), Fetched::Absent) && known_missing(cache, url));
        assert_eq!(asked(&server), 3);
    }

    #[test]
    fn only_the_remembered_absences_of_the_templates_are_forgotten() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path();
        let ours = "plugin-maps://tiles.example/night/{z}/{x}/{y}.webp";
        let absent = file(cache, &ours.replace("{z}/{x}/{y}", "1/0/0"));
        let kept = file(cache, &ours.replace("{z}/{x}/{y}", "1/0/1"));
        let other = file(cache, "https://cdn.example/day/1/0/0.webp");
        fs::write(&absent, b"").unwrap();
        fs::write(&kept, b"tile").unwrap();
        fs::write(&other, b"").unwrap();
        forget_missing(cache, &[ours]);
        assert!(!absent.exists() && kept.exists() && other.exists());
    }

    #[test]
    fn collisions_long_urls_empty_bodies_and_write_errors_are_handled() {
        assert_ne!(file(Path::new("."), "https://a.example/b_c"), file(Path::new("."), "https://a.example/b-c"));
        let long = format!("https://a.example/{}", "x".repeat(260));
        assert!(name(&long).len() < 110);
        assert_eq!(safe_url("https://user:secret@cdn.example/img.png?token=abc#frag"), "https://cdn.example/img.png");

        let (paths, registry, _) = served();
        let cache = paths.root();
        let empty = "server://cdn/empty";
        assert!(load(cache, empty, &registry).is_err() && !known_missing(cache, empty));
        assert!(matches!(tile(cache, empty, &registry), Fetched::Retry) && !known_missing(cache, empty));
        let blocker = cache.join("not-a-dir");
        fs::write(&blocker, b"file").unwrap();
        assert!(path(&blocker, "server://cdn/video.mp4", &registry).is_err());
    }
}
