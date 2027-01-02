//! `plugins.lock`: what the user approved for each installed plugin, and the user's settings beside it.

use std::collections::BTreeMap;

use model::{PluginOrigin, market::Access};
use serde::{Deserialize, Serialize};

use crate::Values;

/// Keyed by source id (`plugin-<manifest id>`).
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Lock {
    pub plugins: BTreeMap<String, Entry>,
    /// The settings of removed plugins whose data the user kept, for a later install of the same id.
    pub kept: BTreeMap<String, Values>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// The folder under the plugins' folder.
    pub dir: String,
    pub version: String,
    pub enabled: bool,
    /// What the user approved.
    #[serde(flatten)]
    pub access: Access,
    pub origin: PluginOrigin,
    /// When this version was put in, and when the user approved its access: ms since 1970, 0 when not known.
    pub installed: u64,
    pub approved: u64,
    /// Sha256 by file name: `open` refuses a folder that differs.
    pub files: BTreeMap<String, String>,
    /// The user's settings by field id.
    pub values: Values,
}
