//! What stands beside a mod's name: one choice for all games.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModsChoices {
    /// In every list.
    pub numbers: bool,
    /// In the HUD's MODS dock, where room is short.
    pub hotkeys: bool,
}

impl Default for ModsChoices {
    fn default() -> Self {
        Self { numbers: true, hotkeys: true }
    }
}
