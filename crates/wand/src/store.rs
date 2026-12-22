use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    env, fs,
    io::Write,
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    rc::Rc,
    time::SystemTime,
};

use anyhow::{Context, Result, anyhow, bail};
use bytes::Bytes;
use model::Chord;
use rusty_leveldb::{DB, MemEnv, Options, env::Env};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::value::RawValue;

// Chromium layout: `_<origin>\0` + script key; both keys and values carry an encoding byte.
const KEY: &[u8] = b"_file://\x00\x01infinity:globalStore";
// Wand 12.x keeps its Electron profile in `wemod`; `Wand` is a stale profile from an older build.
const PROFILES: [&str; 2] = ["wemod", "Wand"];

/// A cheat's hotkey slots the user changed in Wand: VKs, or `None` for unbound.
pub type Slots = BTreeMap<usize, Option<Vec<u16>>>;
/// By game id, then cheat id.
pub type Custom = HashMap<String, HashMap<String, Slots>>;

/// The hotkeys the user changed in Wand (blocking).
pub fn hotkeys() -> Result<Custom> {
    global_store()?.map_or(Ok(Custom::new()), custom)
}

/// Lays the user's Wand hotkeys over the trainer's.
pub fn customize(cheats: &mut [model::Cheat], custom: &HashMap<String, Slots>) {
    for cheat in cheats {
        let slots = cheat.kind.slots();
        for (&slot, vks) in custom.get(&cheat.id).into_iter().flatten().filter(|(slot, _)| **slot < slots) {
            cheat.hotkeys.resize(cheat.hotkeys.len().max(slots), None);
            cheat.hotkeys[slot] = vks.as_deref().and_then(Chord::from_vks);
        }
    }
}

pub(crate) fn has_profile() -> bool {
    profiles().iter().any(|dir| dir.is_dir())
}

fn profiles() -> Vec<PathBuf> {
    let root = env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    PROFILES.iter().map(|profile| root.join(profile).join(r"Local Storage\leveldb")).collect()
}

/// The store of the profile Wand wrote last, another only when that one has none; an error only when none could be read.
/// `T` has the keys to keep: parsed whole, its 4 MB of JSON take ten times that.
pub(crate) fn global_store<T: DeserializeOwned>() -> Result<Option<T>> {
    env::var_os("APPDATA").context("APPDATA is not set")?;
    let mut dirs = profiles();
    // A stale profile's logs replay into ~100 MB in memory: it is read only as a fallback.
    dirs.sort_by_cached_key(|dir| Reverse(written(dir)));
    let mut failed = None;
    for dir in dirs {
        match read_profile(&dir) {
            Ok(Some(store)) => return Ok(Some(store)),
            Ok(None) => {}
            Err(e) => failed = Some(e),
        }
    }
    failed.map_or(Ok(None), Err)
}

fn written(dir: &Path) -> Option<SystemTime> {
    fs::read_dir(dir).ok()?.filter_map(|entry| entry.ok()?.metadata().ok()?.modified().ok()).max()
}

// Staged into MemEnv instead of temp_dir so live LevelDB files (including credentials) never hit disk a second time.
fn read_profile<T: DeserializeOwned>(src: &Path) -> Result<Option<T>> {
    if !src.is_dir() {
        return Ok(None);
    }
    let env = MemEnv::new();
    let db = Path::new("db");
    for entry in fs::read_dir(src).context("list Wand store")? {
        let name = entry.context("list Wand store")?.file_name();
        // Files can vanish mid-copy (leveldb compaction) or be locked; the probe skipped them too.
        if name == "LOCK" {
            continue;
        }
        let Ok(bytes) = fs::read(src.join(&name)) else {
            continue;
        };
        let mut file = env.open_writable_file(&db.join(&name)).context("stage Wand store in memory")?;
        file.write_all(&bytes).context("stage Wand store in memory")?;
    }
    // The database in memory is gone before the parse.
    read_db(db, env)?.map(parse).transpose()
}

fn read_db(dir: &Path, env: MemEnv) -> Result<Option<Bytes>> {
    // A full write buffer turns a log into a table as it opens: several more copies of the store.
    let opt = Options { env: Rc::new(Box::new(env)), create_if_missing: false, write_buffer_size: usize::MAX, ..Options::default() };
    // The decoder can panic on a damaged store; that must not end the app.
    panic::catch_unwind(AssertUnwindSafe(|| {
        let mut db = DB::open(dir, opt).context("open Wand store copy")?;
        Ok(db.get(KEY))
    }))
    .unwrap_or_else(|_| Err(anyhow!("Wand store is damaged")))
}

fn parse<T: DeserializeOwned>(raw: Bytes) -> Result<T> {
    let text = decode(&raw)?;
    drop(raw);
    serde_json::from_str(&text).map_err(|_| anyhow!("Wand store is not valid JSON"))
}

#[derive(Deserialize)]
struct Games {
    #[serde(rename = "gamePreferences")]
    preferences: Option<Box<RawValue>>,
}

#[derive(Deserialize)]
struct Preferences {
    #[serde(default, rename = "customHotkeys")]
    custom_hotkeys: HashMap<String, Slots>,
}

fn custom(store: Games) -> Result<Custom> {
    let Some(games) = store.preferences else { return Ok(Custom::new()) };
    let games: HashMap<String, Preferences> = serde_json::from_str(games.get()).context("Wand's game preferences have an unknown shape")?;
    Ok(games
        .into_iter()
        .filter(|(_, preferences)| !preferences.custom_hotkeys.is_empty())
        .map(|(game, preferences)| (game, preferences.custom_hotkeys))
        .collect())
}

// First byte: 0 = UTF-16LE, 1 = Latin-1.
fn decode(raw: &[u8]) -> Result<String> {
    match raw.split_first() {
        Some((0, rest)) => {
            let units = rest.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c));
            Ok(char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect())
        }
        Some((1, rest)) => Ok(rest.iter().map(|&b| b as char).collect()),
        _ => bail!("unknown Wand store encoding"),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    const JSON: &str = r#"{"token":{"accessToken":"tok-1","expiresAt":2000.5}}"#;

    fn utf16(s: &str) -> Vec<u8> {
        std::iter::once(0).chain(s.encode_utf16().flat_map(u16::to_le_bytes)).collect()
    }

    fn latin1(s: &str) -> Vec<u8> {
        std::iter::once(1).chain(s.bytes()).collect()
    }

    #[test]
    fn parses_both_encodings() {
        for raw in [utf16(JSON), latin1(JSON)] {
            let value: Value = parse(raw.into()).unwrap();
            assert_eq!(value["token"]["accessToken"].as_str(), Some("tok-1"));
        }
        assert!(decode(&[7, 1]).is_err());
        assert!(parse::<Value>(latin1(r#"{"token":{}}"#).into()).unwrap()["token"]["accessToken"].is_null());
    }

    #[test]
    fn custom_hotkeys_lay_over_the_trainer_and_null_unbinds() {
        let store: Games =
            serde_json::from_str(r#"{"gamePreferences":{"g":{"customHotkeys":{"a":{"1":[17,113],"0":null,"7":[65]}}},"h":{}}}"#).unwrap();
        let custom = custom(store).unwrap();
        assert_eq!(custom.keys().collect::<Vec<_>>(), ["g"]);
        let mut cheats = vec![model::Cheat {
            id: "a".into(),
            key: None,
            name: String::new(),
            category: String::new(),
            category_name: None,
            kind: model::Kind::Number,
            args: model::Args::default(),
            hotkeys: vec![Chord::from_vks(&[112])],
            instructions: None,
            description: None,
            parent: None,
            shown: model::Shown::default(),
        }];
        customize(&mut cheats, &custom["g"]);
        assert_eq!(cheats[0].hotkeys, [None, Chord::from_vks(&[17, 113])]);
    }

    #[test]
    fn reads_leveldb_through_memory_without_leaving_temp_files() {
        let dir = env::temp_dir().join(format!("impulse-wand-memtest-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        {
            let mut db = DB::open(&dir, Options::default()).unwrap();
            db.put(KEY, &latin1(JSON)).unwrap();
            db.flush().unwrap();
        }
        let value: Value = read_profile(&dir).unwrap().unwrap();
        assert_eq!(value["token"]["accessToken"].as_str(), Some("tok-1"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
