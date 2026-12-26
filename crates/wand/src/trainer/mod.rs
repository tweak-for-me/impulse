//! Trainer metadata: the cheat list of a game. Kept on disk, so a game that was
//! seen once works offline and costs no request until its trainer changes.

mod controls;
mod history;
mod plan;
#[cfg(test)]
mod tests;

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result};
use blocking::unblock;
use model::Runner;
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{DeserializeOwned, Error as _},
};
use serde_json::Value;

use crate::{or_default, proxy::Proxy, safe_id, session::Session, transport::Transport};

pub use history::history;
pub use plan::{Activate, Binary, Load};

const DIR: &str = "trainers";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trainer {
    blueprint: Blueprint,
    /// Cheat uuids the user pinned in Wand.
    #[serde(default, deserialize_with = "or_default")]
    pinned_mods: Vec<String>,
    #[serde(default, deserialize_with = "or_default")]
    broken_cheat_uuids: HashSet<String>,
    // What running it takes: read by `plan`.
    loader: Option<String>,
    #[serde(default, deserialize_with = "object_or_default")]
    loader_args: LoaderArgs,
    #[serde(default, deserialize_with = "or_default")]
    game_events: Vec<Value>,
    /// Which release it is: the history's id for it.
    #[serde(default)]
    id: Value,
    /// The answer's `i18n.strings`: the English text of a name, description or instruction to its translation.
    #[serde(skip)]
    strings: HashMap<String, String>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoaderArgs {
    binary_url: Option<String>,
    binary_hash: Option<String>,
}

#[derive(Deserialize)]
struct Blueprint {
    #[serde(default, deserialize_with = "cheats")]
    cheats: Vec<Cheat>,
    #[serde(default, deserialize_with = "or_default")]
    flags: u32,
    // Free-form on purpose: a shape we do not read must not make the trainer unreadable.
    #[serde(default)]
    config: Value,
    /// What to read before playing, markdown.
    #[serde(default)]
    notes: Value,
}

// Bits of `Blueprint::flags`.
const TELEPORTS: u32 = 4;
const LOCATES: u32 = 8;
// A bit of `Cheat::flags`: a kept value of it may come back at the next run.
const RESTORES: u32 = 1;

#[derive(Deserialize)]
struct Cheat {
    uuid: String,
    name: String,
    category: String,
    /// The variable the trainer exposes for this cheat.
    #[serde(default, deserialize_with = "or_default")]
    target: String,
    #[serde(rename = "type")]
    kind: Kind,
    /// Key chords as Windows virtual-key codes.
    #[serde(default, deserialize_with = "hotkeys")]
    hotkeys: Vec<Vec<u16>>,
    #[serde(default, deserialize_with = "object_or_default")]
    args: Args,
    #[serde(default, deserialize_with = "or_default")]
    parent: Option<String>,
    instructions: Option<String>,
    description: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    flags: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Toggle,
    Number,
    Slider,
    Scalar,
    Incremental,
    Button,
    Selection,
    #[serde(other)]
    Unknown,
}

/// Wand sends an empty object as `[]`: anything but an object is the defaults.
fn object_or_default<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(deserializer: D) -> Result<T, D::Error> {
    match Value::deserialize(deserializer)? {
        object @ Value::Object(_) => T::deserialize(object).map_err(D::Error::custom),
        _ => Ok(T::default()),
    }
}

// Skip individually malformed cheats so one bad entry never drops valid cheats or the trainer's binary.
fn cheats<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Cheat>, D::Error> {
    let items = Option::<Vec<Value>>::deserialize(deserializer)?.unwrap_or_default();
    Ok(items
        .iter()
        .filter_map(|item| {
            let cheat = Cheat::deserialize(item).inspect_err(|e| log::debug!("skipping malformed cheat: {e}")).ok()?;
            if matches!(cheat.kind, Kind::Unknown) {
                log::debug!("cheat {} has a type we do not support: {}", cheat.uuid, item["type"]);
            }
            Some(cheat)
        })
        .collect())
}

// Preserve slot indexing (`None` for unbound/bad slots) without rejecting the whole cheat on a null chord.
fn hotkeys<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Vec<u16>>, D::Error> {
    let items = Option::<Vec<Value>>::deserialize(deserializer)?.unwrap_or_default();
    Ok(items.into_iter().map(|item| Vec::<u16>::deserialize(item).unwrap_or_default()).collect())
}

#[derive(Default, Deserialize)]
struct Args {
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    #[serde(default)]
    default: Value,
    #[serde(default, deserialize_with = "or_default")]
    postfix: String,
    /// Each is a string, a number or `{label, value}`.
    #[serde(default, deserialize_with = "or_default")]
    options: Vec<Value>,
    /// A label or `true` when the value is applied with a button.
    button: Option<Value>,
    /// What a button cheat sends when pressed; 1 (a toggle on) without it.
    value: Option<Value>,
}

impl Trainer {
    /// Builds both the model trainer and its runner from this single `Trainer`.
    pub fn into_model(self, runner: impl FnOnce(Load) -> Arc<dyn Runner>) -> model::Trainer {
        let load = self.load();
        let proxy_game = load.proxy.as_ref().ok().and_then(Option::as_ref).map(Proxy::game);
        let plan = self.plan(proxy_game, runner(load));
        let flags = self.blueprint.flags;
        let strings = self.strings;
        model::Trainer {
            version: text(&self.id).filter(|id| safe_id(id)),
            notes: notes(&self.blueprint.notes, &strings),
            cheats: self.blueprint.controls(&strings, &self.broken_cheat_uuids),
            pinned: self.pinned_mods,
            location: flags & LOCATES != 0,
            teleport: flags & TELEPORTS != 0,
            plan,
        }
    }
}

/// The trainer of an answer, with its translations; a bad `i18n` gives none.
fn read(Answer { trainer, i18n }: &Answer) -> Result<Trainer, serde_json::Error> {
    let mut trainer = Trainer::deserialize(trainer)?;
    if let Some(strings) = i18n.get("strings").and_then(Value::as_object) {
        let text = |(english, text): (&String, &Value)| Some((english.clone(), text.as_str()?.to_owned()));
        trainer.strings = strings.iter().filter_map(text).collect();
    }
    Ok(trainer)
}

/// The notes in the answer's language; blank ones are none.
fn notes(notes: &Value, strings: &HashMap<String, String>) -> Option<String> {
    let notes = notes.as_str()?;
    let notes = strings.get(notes).map_or(notes, String::as_str).trim();
    (!notes.is_empty()).then(|| notes.to_owned())
}

/// What a stored copy was fetched for. A copy with another stamp is stale.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Stamp {
    /// The catalog's `updatedAt` of the game's trainer.
    pub updated_at: Option<String>,
    /// The installed game version the server picked the trainer for.
    pub version: Option<u32>,
    /// The content locale Wand was asked for (one it serves).
    #[serde(default = "crate::locale::english")]
    pub locale: String,
}

/// The API's answer, stored as received: the trainer host needs fields `Trainer` skips.
#[derive(Serialize, Deserialize)]
struct Answer {
    trainer: Value,
    #[serde(default)]
    i18n: Value,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    game_id: Option<String>,
    stamp: Stamp,
    #[serde(flatten)]
    answer: Answer,
}

impl Stamp {
    /// A release never changes: its copy is stale only in another language, whatever the revision or build.
    pub fn new(revision: Option<String>, build: Option<u32>, release: Option<&str>, locale: String) -> Self {
        match release {
            Some(release) => Self { updated_at: Some(release.to_owned()), version: None, locale },
            None => Self { updated_at: revision, version: build, locale },
        }
    }
}

/// The disk copy and the stamp it was fetched for (blocking); `version`: the release asked for, else the game's own.
pub fn cached(data_dir: &Path, game_id: &str, version: Option<&str>) -> Option<(Trainer, Stamp)> {
    let stored: Stored = disk::read(&file(data_dir, game_id, version)?)?;
    let another_game = stored.game_id.as_deref().is_some_and(|saved| saved != game_id);
    if another_game || version.is_some_and(|version| !is_release(&stored.answer, version)) {
        return None;
    }
    Some((read(&stored.answer).ok()?, stored.stamp))
}

pub fn size(data_dir: &Path) -> u64 {
    disk::size(&data_dir.join(DIR))
}

pub fn forget(data_dir: &Path) {
    let _ = fs::remove_dir_all(data_dir.join(DIR));
}

/// Asks the API for the trainer that fits the installed version, or for the release `version` names, and stores it.
pub async fn fetch(
    session: &Session,
    t: &Transport,
    data_dir: &Path,
    game_id: &str,
    version: Option<&str>,
    stamp: Stamp,
) -> Result<Trainer> {
    let file = file(data_dir, game_id, version).context("unusable game or trainer id")?;
    let format = format!("locale={}&supportedLoaders=artifacts&v=3", stamp.locale);
    let path = match version {
        Some(version) => format!("/v3/trainers/{version}?{format}"),
        None => {
            let builds = stamp.version.map(|v| v.to_string()).unwrap_or_default();
            format!("/v3/games/{game_id}/trainer?gameVersions={builds}&{format}")
        }
    };
    let answer: Answer = session.get(t, &path).await?;
    if let Some(version) = version {
        // Another game's release would run against this one, another release is not the one chosen.
        anyhow::ensure!(text(&answer.trainer["gameId"]).as_deref() == Some(game_id), "trainer of another game");
        anyhow::ensure!(is_release(&answer, version), "another release than asked");
    }
    let trainer = read(&answer).context("unexpected trainer format")?;
    let stored = Stored { game_id: Some(game_id.to_owned()), stamp, answer };
    let saved = unblock(move || disk::write_json(&file, &stored)).await;
    if let Err(e) = saved {
        log::warn!("trainer {game_id} not cached: {e:#}");
    }
    Ok(trainer)
}

/// A string or a number as text.
pub(super) fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Whether the answer is the release `version` names.
fn is_release(answer: &Answer, version: &str) -> bool {
    text(&answer.trainer["id"]).as_deref() == Some(version)
}

// Only safe ids reach a name; one that a `-` in both ids makes twice is told apart by the copy's game and release.
fn file(data_dir: &Path, game_id: &str, version: Option<&str>) -> Option<PathBuf> {
    let name = version.map_or_else(|| game_id.to_owned(), |version| format!("{game_id}-{version}"));
    (safe_id(game_id) && version.is_none_or(safe_id)).then(|| data_dir.join(DIR).join(format!("{name}.json")))
}
