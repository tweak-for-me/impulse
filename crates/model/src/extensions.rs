//! A single installation can contribute to several owners without being a data source.

use std::{
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU8, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use futures::future::BoxFuture;
use parking_lot::Mutex;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    Capabilities, Failure, Files, Mistake, SourceId, automation::Operation, discovery::Finder, looks::Look, panels::View, styles::Style,
    visits::Rule,
};

pub struct Opened {
    pub capabilities: Capabilities,
    pub active: Arc<Active>,
}

pub struct Active {
    pub id: SourceId,
    pub name: String,
    /// The name of its file.
    pub icon: Option<String>,
    /// Of the approved files.
    pub digest: String,
    pub life: Arc<Lifetime>,
    pub texts: Files,
    pub items: Vec<Item>,
    pub permissions: Vec<String>,
    pub looks: Vec<Look>,
    pub look_source: Option<Arc<dyn crate::looks::LookSource>>,
    pub styles: Vec<Style>,
    pub guest: Option<Arc<dyn Guest>>,
    pub rule: Option<Arc<dyn Rule>>,
    pub finder: Option<Arc<dyn Finder>>,
}

impl Active {
    pub fn new(id: SourceId, life: Arc<Lifetime>) -> Self {
        Self {
            name: id.as_str().to_owned(),
            icon: None,
            id,
            digest: String::new(),
            life,
            texts: Files::default(),
            items: vec![],
            permissions: vec![],
            looks: vec![],
            look_source: None,
            styles: vec![],
            guest: None,
            rule: None,
            finder: None,
        }
    }

    /// The app's address of a file the plugin names: `assets/...` of its own, or `https://` on one of its hosts. Its
    /// `Downloads` holds it to that.
    pub fn address(&self, file: &str) -> Option<String> {
        match file.strip_prefix("assets/") {
            Some(name) => Some(assets(&self.id, &self.digest) + name),
            None => file.strip_prefix("https://").map(|rest| format!("{}://{rest}", self.id.as_str())),
        }
    }
}

/// Before a file's name inside `assets/`, in the address the app fetches it by. A host has a dot, `assets` has none; the
/// digest keeps one version's picture from being shown for the next one's.
pub fn assets(source: &SourceId, digest: &str) -> String {
    format!("{}://assets/{digest}/", source.as_str())
}

/// So many faults in a row stop a plugin.
pub const FAULTS: u8 = 5;

const LIVE: u8 = 0;
const STOPPED: u8 = 1;
const RETIRED: u8 = 2;

/// A UI admission never waits for a disk write. A retiring worker drains already admitted writes before publishing its successor.
pub struct Lifetime {
    pub generation: u64,
    status: AtomicU8,
    writes: Mutex<()>,
    listener: OnceLock<Box<dyn Fn(Told) + Send + Sync>>,
}

/// What happened in a running plugin, told as it happens.
#[derive(Debug, PartialEq)]
pub enum Told {
    /// A call of `part` (its bare id) failed by the plugin's own doing.
    Fault { part: String, mistake: Mistake },
    /// A call of `part` went well. `drawn`: one the user waits on, the time it took and the time it may take.
    Ran { part: String, drawn: Option<(Duration, Duration)> },
    /// What it wrote to its log.
    Said(Level, String),
    /// It failed too often in a row: nothing calls it any more.
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Default for Lifetime {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            generation: NEXT.fetch_add(1, Ordering::Relaxed),
            status: AtomicU8::new(LIVE),
            writes: Mutex::new(()),
            listener: OnceLock::new(),
        }
    }
}

impl Lifetime {
    /// The first listener holds. It is called on the plugin's worker.
    pub fn listen(&self, listener: impl Fn(Told) + Send + Sync + 'static) {
        let _ = self.listener.set(Box::new(listener));
    }

    pub fn tell(&self, told: Told) {
        if let Some(listener) = self.listener.get() {
            listener(told);
        }
    }

    pub fn live(&self) -> bool {
        self.status.load(Ordering::Acquire) == LIVE
    }

    /// A fault stop leaves the installation and its validated cached answers available.
    pub fn current(&self) -> bool {
        self.status.load(Ordering::Acquire) & RETIRED == 0
    }

    /// Users can clear stopped installations' caches, but not a successor's cache.
    pub fn clear_cache(&self, clear: impl FnOnce()) {
        let _guard = self.writes.lock();
        if self.current() {
            clear();
        }
    }

    pub fn commit<T>(&self, write: impl FnOnce() -> T) -> Option<T> {
        let _guard = self.writes.lock();
        self.live().then(write)
    }

    pub fn retire(&self) {
        self.status.fetch_or(RETIRED, Ordering::AcqRel);
        drop(self.writes.lock());
    }

    pub fn stop(&self) {
        if self.status.compare_exchange(LIVE, STOPPED, Ordering::AcqRel, Ordering::Acquire).is_err() {
            return;
        }
        drop(self.writes.lock());
        self.tell(Told::Stopped);
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub title: String,
    /// One line for the plugin's page.
    pub description: Option<String>,
    pub slot: Slot,
    /// Topics the script reads. A bound panel can display a large topic without serializing it into every call.
    pub inputs: Option<Vec<String>>,
}

pub fn qualified(source: &SourceId, id: &str) -> String {
    format!("{}/{id}", source.as_str())
}

impl Item {
    pub fn key(&self, source: &SourceId) -> String {
        qualified(source, &self.id)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, serde::Serialize, Ord, PartialOrd)]
#[serde(rename_all = "kebab-case")]
pub enum Slot {
    Settings,
    Session,
    Panel,
    Dock,
    Status,
    Menu,
    Command,
    Tables,
    Automation,
    Autofind,
    Background,
    Info,
    Search,
    Home,
}

impl Slot {
    pub fn visual(self) -> bool {
        matches!(self, Self::Settings | Self::Home | Self::Session | Self::Panel | Self::Info | Self::Dock | Self::Status)
    }

    pub fn replacement(self) -> bool {
        matches!(self, Self::Autofind | Self::Session | Self::Home)
    }
}

#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Message {
    Mount,
    Tick,
    Action {
        id: String,
        value: Value,
        /// The list's row the control is in.
        #[serde(skip_serializing_if = "Option::is_none")]
        row: Option<Value>,
        /// What every field of the screen holds.
        input: Arc<Value>,
    },
    Press {
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
    },
    Event {
        name: &'static str,
        data: Value,
    },
    /// What its own answer asked for, with the network, beside its other messages.
    Work(Work),
    /// The work's answer, or why there is none.
    Done {
        id: String,
        #[serde(flatten)]
        result: Outcome,
    },
}

#[derive(Clone, Debug, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub id: String,
    #[serde(default)]
    pub input: Value,
}

#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Data(Value),
    /// `offline`: the network or the time was out; `failed`: the work itself.
    Error(&'static str),
}

impl Message {
    /// Whether the press was of what `handle` names: its value, or the row it is in.
    pub fn pressed(&self, handle: u64) -> bool {
        let Self::Action { value, row, .. } = self else { return false };
        [Some(value), row.as_ref()].into_iter().flatten().any(|pressed| pressed.as_u64() == Some(handle))
    }

    /// The user's own hand: nothing that changes the page under them comes of an event.
    pub fn by_hand(&self) -> bool {
        matches!(self, Self::Action { .. } | Self::Press { .. })
    }

    pub fn allows_operations(&self) -> bool {
        self.by_hand() || matches!(self, Self::Event { .. })
    }
}

pub struct Update {
    pub locale: crate::Locale,
    pub item: String,
    pub message: Message,
    pub topics: Arc<crate::panels::Snapshot>,
    pub state: Arc<Value>,
    pub deadline: Instant,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ResultRow {
    pub id: String,
    pub title: String,
}

#[derive(Default)]
pub struct Reply {
    pub results: Option<Vec<ResultRow>>,
    pub again_seconds: Option<u32>,
    pub work: Option<Work>,
    /// The work's data, in the answer to `Message::Work`.
    pub state: Value,
    pub view: Option<Arc<View>>,
    pub operations: Vec<Operation>,
}

pub trait Guest: Send + Sync {
    fn update(&self, update: Update) -> BoxFuture<'static, Result<Reply, Failure>>;

    /// What it has in its storage now: the same copy until an answer of it changed something. None without one.
    fn kept(&self) -> Option<Arc<Value>>;
}
