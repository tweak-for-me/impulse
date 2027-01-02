//! An installed plugin as the app shows and drives it: `plugins` makes these, `client` hands them to the UI.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::{
    Failure, SourceId, Text,
    looks::Look,
    market::{About, Access, Change, Grant, Listed, Needs, Part, Reading},
};

/// The most a plugin keeps of its own data (`Installed::storage_bytes`).
pub const OWN_DATA: u64 = 2 << 20;

/// Blocking operations on installed plugins. Only a successful save changes the running configuration.
pub trait PluginHost: Send + Sync {
    /// Startup needs no manifests or cache sizes to find enabled plugins.
    fn enabled(&self) -> Vec<SourceId>;
    fn list(&self) -> Vec<Installed>;
    /// What installing the folder or `.zip` at `pick` would grant.
    fn inspect(&self, pick: &Path) -> Result<Approval, Refusal>;
    /// Installs and turns on exactly what `approval` showed. Without the user's word it is an update `over` what it was
    /// chosen for: refused once that is not in place or if it asks for more; one that is off stays off. Returns whether it
    /// is on.
    fn install(&self, pick: &Path, approval: &Approval, origin: &PluginOrigin, over: Option<&Installed>) -> Result<bool, Failure>;
    fn open(&self, id: &SourceId) -> Result<crate::extensions::Opened, Failure>;
    fn set_enabled(&self, id: &SourceId, on: bool) -> Result<(), Failure>;
    /// `keep`: its settings and saved data stay for a later install.
    fn remove(&self, id: &SourceId, keep: bool) -> Result<(), Failure>;
    fn clear_storage(&self, id: &SourceId) -> Result<(), Failure>;
    /// Returns whether the saved configuration is enabled, even if the last open failed.
    fn set_value(&self, id: &SourceId, setting: &str, value: Value) -> Result<bool, Failure>;
    /// A file of an installed version (`README.md`, its icon, one of its assets), on or off, as it was approved.
    fn file(&self, id: &SourceId, name: &str) -> Result<Vec<u8>, Failure>;
    /// The approved files that are missing or differ, by name.
    fn changed(&self, id: &SourceId) -> Vec<String>;
    /// A repository's `index.json` read from `at`, its URLs resolved against it.
    fn index(&self, bytes: &[u8], at: &str) -> Result<Reading, Failure>;
    /// The plugin whose `manifest.json` is at `at`, as an index would list it: its one release has no package.
    fn alone(&self, manifest: &[u8], at: &str) -> Result<Listed, Failure>;
}

/// Where an installed plugin came from, and so where its updates are.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum PluginOrigin {
    /// A folder or a .zip on this PC: nothing updates it. `name` is the file's.
    File { name: String },
    /// A repository, by its address (`client::plugins::Address`).
    Repository { address: String },
    /// Its own address.
    Direct { address: String },
    /// Installed before origins were kept.
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Installed {
    pub id: SourceId,
    pub name: String,
    pub version: String,
    pub about: About,
    pub needs: Needs,
    /// As approved.
    pub access: Access,
    pub parts: Vec<Part>,
    /// Its looks, `picture` the name of a file of it.
    pub looks: Vec<Look>,
    pub enabled: bool,
    pub settings: Vec<Setting>,
    /// The user's value of each setting, in `settings` order; a bad or missing one is the default.
    pub values: Vec<Value>,
    pub origin: PluginOrigin,
    /// Of its approved files.
    pub digest: String,
    /// When this version was put in, ms since 1970; 0 when not known.
    pub installed: u64,
    /// When the user approved its access, ms since 1970; 0 when not known.
    pub approved: u64,
    pub folder: PathBuf,
    /// The names of its files.
    pub files: Vec<String>,
    /// Of those files on disk.
    pub file_bytes: u64,
    /// Its answers kept on disk.
    pub bytes: u64,
    pub storage_bytes: u64,
    /// Why it did not open, else its last call's failure.
    pub failure: Option<Failure>,
}

/// What installing a pick would grant, shown before it is installed.
#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
    pub id: SourceId,
    pub name: String,
    pub version: String,
    pub about: About,
    pub needs: Needs,
    pub access: Access,
    pub parts: Vec<Part>,
    /// The installed version it replaces, and what changes.
    pub replaces: Option<Replaced>,
    pub page: Arc<PluginPage>,
    /// What its author wrote and nothing here reads: a typo, or a newer app's words.
    pub notes: Vec<Mistake>,
    /// Of all its files, bytes.
    pub size: u64,
    /// The pick's files: installing refuses a pick changed since.
    pub digest: String,
}

/// The installed version an approval replaces.
#[derive(Clone, Debug, PartialEq)]
pub struct Replaced {
    pub version: String,
    pub access: Change<Grant>,
    pub parts: Change<Part>,
}

impl Replaced {
    /// Whether the new version asks for more than the user let this one have.
    pub fn widens(&self) -> bool {
        !self.access.new.is_empty() || self.parts.new.iter().any(Part::listens)
    }
}

/// The texts and the picture a plugin brings for its page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PluginPage {
    /// From the package itself for approval, not the repository.
    pub looks: Vec<Look>,
    pub readme: Option<String>,
    pub changelog: Option<String>,
    /// The bytes of its `about.icon`.
    pub icon: Option<Vec<u8>>,
}

/// Why a pick cannot be installed, and each thing in its files to mend.
#[derive(Clone, Debug)]
pub struct Refusal {
    pub failure: Box<Failure>,
    pub mistakes: Vec<Mistake>,
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        *refusal.failure
    }
}

impl From<anyhow::Error> for Refusal {
    fn from(error: anyhow::Error) -> Self {
        Failure::from(error).into()
    }
}

impl From<Failure> for Refusal {
    fn from(failure: Failure) -> Self {
        Self { failure: failure.into(), mistakes: Vec::new() }
    }
}

/// Something an author has to mend in a file of the plugin.
#[derive(Clone, Debug, PartialEq)]
pub struct Mistake {
    pub file: String,
    /// Line and column from 1, when they are known.
    pub at: Option<(u32, u32)>,
    pub what: Wrong,
    /// The lines around it by number, the column under `at`'s.
    pub around: Vec<(u32, String)>,
    /// The script's calls at that moment, the innermost first.
    pub stack: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Wrong {
    /// A field nothing reads, and the one it may have meant.
    Field { name: String, near: Option<&'static str> },
    /// In plain English.
    Said(String),
}

/// A setting the plugin declares; its texts are messages of the plugin's catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub id: String,
    pub kind: SettingKind,
    pub label: Text,
    pub hint: Option<Text>,
    /// The plugin does not work while it is empty.
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingKind {
    Switch,
    Text {
        max_length: u32,
    },
    Number {
        min: f64,
        max: f64,
        step: f64,
    },
    /// Option ids with their labels.
    Choice {
        options: Vec<(String, Text)>,
    },
}

/// A setting's value; a choice is the option's id.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Switch(bool),
    Text(String),
    Number(f64),
}
