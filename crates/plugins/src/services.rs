//! What a call may ask the host for: a page, an archive's files, a match, the plugin's own files and storage.

use std::{collections::HashMap, fmt::Display, io::Cursor, path::PathBuf, sync::Arc, time::Instant};

use anyhow::{Context, Result, ensure};
use parking_lot::Mutex;
use sdk::wire::{Error, ErrorKind};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use zip::ZipArchive;

use crate::{
    assets::Assets,
    runtime::{Net, Service, guest_error, line},
};

const QUOTA: usize = model::OWN_DATA as usize;
const KEYS: usize = 1024;
const BODY: u64 = 16 << 20;
const ENTRIES: usize = 256;

struct Saved {
    /// An object.
    entries: Arc<Value>,
    bytes: usize,
}

#[derive(Serialize, Deserialize)]
struct Document<E> {
    version: u64,
    entries: E,
}

pub struct Storage {
    path: PathBuf,
    /// `None`: not granted, or a file that does not read, which stays as it is.
    saved: Mutex<Option<Saved>>,
    /// Held while the file is written, so that `saved` is not: the UI reads it.
    writing: Mutex<()>,
}

impl Storage {
    pub fn open(dir: PathBuf, granted: bool) -> Self {
        let path = dir.join("values.json");
        let read = || -> Option<Saved> {
            let Some(bytes) = disk::found(disk::bounded_file(&path, QUOTA as u64)).ok()? else {
                return Some(Saved { entries: Arc::new(json!({})), bytes: 0 });
            };
            let document: Document<Map<String, Value>> = serde_json::from_slice(&bytes).ok()?;
            (document.version == disk::VERSION).then(|| Saved { entries: Arc::new(document.entries.into()), bytes: bytes.len() })
        };
        Self { saved: Mutex::new(granted.then(read).flatten()), writing: Mutex::new(()), path }
    }

    pub fn kept(&self) -> Option<Arc<Value>> {
        self.saved.lock().as_ref().map(|saved| saved.entries.clone())
    }

    pub fn begin(&self, net: Net, assets: Assets) -> Call {
        let saved = self.saved.lock();
        let staged = saved.as_ref().map(|saved| Staged {
            kept: saved.entries.clone(),
            changes: HashMap::new(),
            bytes: saved.bytes,
            keys: saved.entries.as_object().map_or(0, Map::len),
        });
        Call { net, assets, staged: Arc::new(Mutex::new(staged)) }
    }

    /// Lays only the keys `call` wrote over what is saved: another call may have saved since it began.
    pub fn commit(&self, call: Call) -> Result<()> {
        let Some(staged) = call.staged.lock().take().filter(|staged| !staged.changes.is_empty()) else { return Ok(()) };
        let _alone = self.writing.lock();
        let mut entries = self.kept().context("no storage")?.as_object().cloned().unwrap_or_default();
        for (key, value) in staged.changes {
            match value {
                Some(value) => entries.insert(key, value),
                None => entries.remove(&key),
            };
        }
        let bytes = serde_json::to_vec(&Document { version: disk::VERSION, entries: &entries })?;
        ensure!(entries.len() <= KEYS && bytes.len() <= QUOTA, "{FULL}");
        disk::replace(&self.path, &bytes)?;
        *self.saved.lock() = Some(Saved { entries: Arc::new(entries.into()), bytes: bytes.len() });
        Ok(())
    }
}

const FULL: &str = "storage is full: it holds 2 MB in 1024 keys";

struct Staged {
    kept: Arc<Value>,
    changes: HashMap<String, Option<Value>>,
    /// Of the file and in it, were this saved now.
    bytes: usize,
    keys: usize,
}

impl Staged {
    fn get(&self, key: &str) -> Option<&Value> {
        self.changes.get(key).map_or_else(|| self.kept.get(key), Option::as_ref)
    }

    fn set(&mut self, key: String, value: Option<Value>) -> Result<(), Error> {
        // `"key":value,`
        let size = |value: &Value| key.len() + 4 + serde_json::to_vec(value).map_or(0, |bytes| bytes.len());
        let old = self.get(&key).map(size);
        let bytes = self.bytes.saturating_sub(old.unwrap_or_default()) + value.as_ref().map_or(0, size);
        let keys = self.keys + usize::from(value.is_some()) - usize::from(old.is_some());
        if value.is_some() && (bytes > QUOTA || keys > KEYS) {
            return Err(refused(FULL));
        }
        (self.bytes, self.keys) = (bytes, keys);
        self.changes.insert(key, value);
        Ok(())
    }
}

pub struct Call {
    net: Net,
    assets: Assets,
    staged: Arc<Mutex<Option<Staged>>>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum Request {
    Http {
        url: String,
    },
    /// Without `index`: what is inside.
    Archive {
        url: String,
        index: Option<usize>,
    },
    /// A large recursive file tree filtered before it enters the guest VM.
    Paths {
        url: String,
        extensions: Vec<String>,
    },
    Scan {
        url: String,
        pattern: String,
    },
    Match {
        pattern: String,
        text: String,
    },
    Asset {
        path: String,
    },
    StorageGet {
        key: String,
    },
    StoragePut {
        key: String,
        value: Value,
    },
    StorageDelete {
        key: String,
    },
}

fn refused(why: impl Display) -> Error {
    Error::new(ErrorKind::Refused, line(why.to_string().as_bytes()))
}

impl Call {
    pub fn service(&self) -> Service {
        let (net, assets, staged) = (self.net.clone(), self.assets.clone(), self.staged.clone());
        Arc::new(move |bytes, left| {
            let request: Request = serde_json::from_slice(bytes).map_err(|e| refused(format!("request: {e}")))?;
            match request {
                Request::Http { url } => net(&url, BODY, left),
                Request::Archive { url, index: Some(index) } => archive(net(&url, BODY, left)?, index),
                Request::Archive { url, index: None } => listing(net(&url, BODY, left)?),
                Request::Paths { url, extensions } => paths(net(&url, BODY, left)?, &extensions),
                Request::Scan { url, pattern } => {
                    let deadline = Instant::now() + left;
                    let pattern = expression(&pattern)?;
                    scan(net(&url, 2 << 20, deadline.saturating_duration_since(Instant::now()))?, &pattern, deadline)
                }
                Request::Match { pattern, text } => matched(&pattern, &text),
                Request::Asset { path } => assets.read(&path).map_err(guest_error),
                Request::StorageGet { key } => stored(&staged, key, |staged, key| serde_json::to_vec(&staged.get(&key)).map_err(refused)),
                Request::StoragePut { key, value } => {
                    stored(&staged, key, |staged, key| staged.set(key, Some(value)).map(|()| b"true".to_vec()))
                }
                Request::StorageDelete { key } => stored(&staged, key, |staged, key| staged.set(key, None).map(|()| b"true".to_vec())),
            }
        })
    }
}

fn stored(
    staged: &Mutex<Option<Staged>>,
    key: String,
    run: impl FnOnce(&mut Staged, String) -> Result<Vec<u8>, Error>,
) -> Result<Vec<u8>, Error> {
    if key.is_empty() || key.len() > 128 || key.chars().any(char::is_control) {
        return Err(refused("a storage key takes 1 to 128 bytes"));
    }
    let mut staged = staged.lock();
    run(staged.as_mut().ok_or_else(|| refused("no storage: ask for the storage permission"))?, key)
}

fn expression(pattern: &str) -> Result<regex::Regex, Error> {
    if pattern.len() > 512 {
        return Err(refused("a pattern past 512 bytes"));
    }
    regex::RegexBuilder::new(pattern).size_limit(256 << 10).dfa_size_limit(512 << 10).build().map_err(refused)
}

/// Pass only relevant fragments of a large page to the guest, never a partial last record.
fn scan(bytes: Vec<u8>, pattern: &regex::Regex, deadline: Instant) -> Result<Vec<u8>, Error> {
    let text = String::from_utf8_lossy(&bytes);
    let mut result = Vec::new();
    for (i, item) in pattern.find_iter(&text).enumerate() {
        if Instant::now() >= deadline {
            return Err(Error::new(ErrorKind::Offline, "page scan timed out"));
        }
        if i >= 2048 || result.len() + item.len() + 1 > 256 << 10 {
            return Err(refused("too many matches"));
        }
        result.extend(item.as_str().bytes().map(|byte| if matches!(byte, b'\n' | b'\r') { b' ' } else { byte }));
        result.push(b'\n');
    }
    Ok(result)
}

fn matched(pattern: &str, text: &str) -> Result<Vec<u8>, Error> {
    let pattern = expression(pattern)?;
    let captures = pattern.captures(text);
    let groups = captures.map(|captures| captures.iter().take(32).map(|m| m.map(|found| found.as_str().to_owned())).collect::<Vec<_>>());
    serde_json::to_vec(&groups).map_err(refused)
}

fn unpacked(bytes: Vec<u8>) -> Result<ZipArchive<Cursor<Vec<u8>>>, Error> {
    let zip = ZipArchive::new(Cursor::new(bytes)).map_err(refused)?;
    if zip.len() > ENTRIES {
        return Err(refused(format!("an archive of more than {ENTRIES} files")));
    }
    Ok(zip)
}

/// A named plain member. Never infer an index from a listing of an older download.
pub fn named(bytes: Vec<u8>, path: &str) -> Result<Vec<u8>, Error> {
    if bytes.len() as u64 > BODY || path.contains(['\\', ':']) || path.split('/').any(|p| matches!(p, "" | "." | "..")) {
        return Err(refused("invalid archive member"));
    }
    let mut zip = unpacked(bytes)?;
    let entry = zip.by_name(path).map_err(refused)?;
    if entry.name().map_err(refused)? != path {
        return Err(refused("archive member changed"));
    }
    crate::bundle::member(entry, BODY).map_err(refused)
}

/// A numbered plain member only: an archive's paths are never followed.
pub fn archive(bytes: Vec<u8>, index: usize) -> Result<Vec<u8>, Error> {
    let mut zip = unpacked(bytes)?;
    let entry = zip.by_index(index).map_err(refused)?;
    crate::bundle::member(entry, BODY).map_err(refused)
}

/// Each file's number, its name without the folders, and its size.
fn listing(bytes: Vec<u8>) -> Result<Vec<u8>, Error> {
    let mut zip = unpacked(bytes)?;
    let mut files = Vec::with_capacity(zip.len());
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index).map_err(refused)?;
        if entry.is_file() {
            let path = entry.name().map_err(refused)?;
            let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
            files.push(json!({ "index": index, "name": name, "path":path, "size": entry.size() }));
        }
    }
    serde_json::to_vec(&files).map_err(refused)
}

fn paths(bytes: Vec<u8>, extensions: &[String]) -> Result<Vec<u8>, Error> {
    #[derive(Deserialize)]
    struct Tree {
        tree: Vec<Node>,
        truncated: bool,
    }
    #[derive(Deserialize, Serialize)]
    struct Node {
        path: String,
        #[serde(rename = "type")]
        kind: String,
        mode: String,
        size: Option<u64>,
    }
    if extensions.len() > 16 || extensions.iter().any(|s| s.len() > 16) {
        return Err(refused("too many file kinds"));
    }
    let tree: Tree = serde_json::from_slice(&bytes).map_err(|_| refused("not a file tree"))?;
    let mut files = tree.tree.into_iter().filter(|node| {
        node.kind == "blob"
            && matches!(node.mode.as_str(), "100644" | "100755")
            && node.path.len() <= 1024
            && node.path.rsplit_once('.').is_some_and(|(_, ext)| extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)))
    });
    let rows: Vec<_> = files.by_ref().take(512).collect();
    serde_json::to_vec(&json!({"tree":rows,"truncated":tree.truncated,"limited":files.next().is_some()})).map_err(refused)
}

#[cfg(test)]
mod tests {
    use std::{io::Write, time::Duration};

    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    fn begin(storage: &Storage) -> Call {
        storage.begin(Arc::new(|_, _, _| panic!()), Assets::none())
    }

    fn ask(call: &Call, request: Value) -> Result<Value, Error> {
        call.service()(&serde_json::to_vec(&request).unwrap(), Duration::ZERO).map(|bytes| serde_json::from_slice(&bytes).unwrap())
    }

    fn put(call: &Call, key: &str, value: Value) -> Result<Value, Error> {
        ask(call, json!({"kind":"storage-put", "key":key, "value":value}))
    }

    fn get(call: &Call, key: &str) -> Value {
        ask(call, json!({"kind":"storage-get", "key":key})).unwrap()
    }

    #[test]
    fn calls_that_overlap_keep_each_others_keys_and_see_nothing_staged() {
        let root = tempfile::tempdir().unwrap();
        let storage = Storage::open(root.path().into(), true);
        assert!(ask(&begin(&Storage::open(root.path().into(), false)), json!({"kind":"storage-get", "key":"a"})).is_err());
        let (index, screen, reader) = (begin(&storage), begin(&storage), begin(&storage));
        put(&index, "index", json!(42)).unwrap();
        put(&index, "both", json!("index")).unwrap();
        assert_eq!(get(&screen, "index"), Value::Null);
        put(&screen, "choice", json!("b")).unwrap();
        put(&screen, "both", json!("screen")).unwrap();
        storage.commit(index).unwrap();
        storage.commit(screen).unwrap();
        let kept = storage.kept().unwrap();
        storage.commit(reader).unwrap();
        assert!(Arc::ptr_eq(&kept, &storage.kept().unwrap()) && kept["both"] == "screen", "a reader changes nothing");
        let reopened = begin(&Storage::open(root.path().into(), true));
        assert_eq!(["index", "choice", "both"].map(|key| get(&reopened, key)), [json!(42), json!("b"), json!("screen")]);
    }

    #[test]
    fn a_full_store_is_told_when_it_is_written_and_making_room_helps() {
        let root = tempfile::tempdir().unwrap();
        let storage = Storage::open(root.path().into(), true);
        let call = begin(&storage);
        let half = json!("x".repeat(QUOTA / 2));
        put(&call, "a", half.clone()).unwrap();
        assert!(put(&call, "b", half.clone()).unwrap_err().message.contains("full"));
        put(&call, "a", half.clone()).unwrap();
        ask(&call, json!({"kind":"storage-delete", "key":"a"})).unwrap();
        put(&call, "b", half).unwrap();
        storage.commit(call).unwrap();
        let many = begin(&storage);
        for n in 1..KEYS {
            put(&many, &n.to_string(), json!(n)).unwrap();
        }
        assert!(put(&many, "one more", json!(1)).is_err());
        put(&many, "1", json!(2)).unwrap();
        storage.commit(many).unwrap();
    }

    #[test]
    fn a_named_member_never_follows_paths_or_falls_back_to_a_neighbor() {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for name in ["a/Game.ct", "b/Game.ct", "../Game.ct"] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(name.as_bytes()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        assert_eq!(named(bytes.clone(), "b/Game.ct").unwrap(), b"b/Game.ct");
        for path in ["Game.ct", "../Game.ct", "a/game.ct", "/a/Game.ct"] {
            assert!(named(bytes.clone(), path).is_err());
        }
    }

    #[test]
    fn an_archive_lists_its_files_by_number_without_their_folders() {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.add_directory("tables", SimpleFileOptions::default()).unwrap();
        zip.start_file("../tables/Game.CT", SimpleFileOptions::default()).unwrap();
        zip.write_all(b"<CheatTable/>").unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let files: Value = serde_json::from_slice(&listing(bytes.clone()).unwrap()).unwrap();
        assert_eq!(files, json!([{"index":1, "name":"Game.CT", "path":"../tables/Game.CT", "size":13}]));
        assert_eq!(archive(bytes.clone(), 1).unwrap(), b"<CheatTable/>");
        assert!(archive(bytes.clone(), 0).is_err() && archive(bytes, 2).is_err());
        assert!(listing(b"<html>".to_vec()).is_err());
    }
}
