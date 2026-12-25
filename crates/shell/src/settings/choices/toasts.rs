//! Which notes the overlay shows over the game, and for how long: one choice for all games.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// What the user may pick for `ToastChoices::seconds`.
pub const SHOW_FOR: [u8; 4] = [3, 5, 8, 12];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToastChoices {
    /// The overlay can open, once per run.
    pub ready: bool,
    /// A mod changed while the game is in front.
    pub mods: bool,
    pub teleported: bool,
    pub found: bool,
    pub pinned: bool,
    /// One of `SHOW_FOR`.
    pub seconds: u8,
}

impl Default for ToastChoices {
    fn default() -> Self {
        Self { ready: true, mods: true, teleported: true, found: true, pinned: true, seconds: 5 }
    }
}

impl ToastChoices {
    pub fn shows_for(&self) -> Duration {
        Duration::from_secs(self.seconds.into())
    }
}
