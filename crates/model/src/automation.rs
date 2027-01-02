//! What a plugin may read, hear and ask for, each behind its own permission. An operation sets a state, so one sent twice
//! changes nothing, and names its target by a handle the app gave out.

use anyhow::{Result, ensure};
use serde::Deserialize;

pub const RUN_LIVE: &str = "event.run.live";
pub const RUN_ENDED: &str = "event.run.ended";
pub const PIN_FOUND: &str = "event.pin.found";

pub const READ_RUN: &str = "read.run";
pub const READ_GAME: &str = "read.game";
pub const READ_GAMES: &str = "read.games";
pub const READ_SHEET: &str = "read.sheet";
pub const READ_VALUES: &str = "read.values";
pub const READ_MAP: &str = "read.map";
pub const READ_PLAYER: &str = "read.player";
pub const READ_SETTINGS: &str = "read.settings";
pub const WRITE_RUN: &str = "write.run";
pub const WRITE_COLLECTION: &str = "write.collection";
pub const WRITE_VALUE: &str = "write.value";
pub const WRITE_FAVORITE: &str = "write.favorite";
pub const WRITE_SELECTION: &str = "write.selection";
pub const WRITE_FOUND: &str = "write.found";
pub const WRITE_SETTING: &str = "write.setting";

/// A grant of anything else means nothing.
pub const PERMISSIONS: &[&str] = &[
    READ_RUN,
    READ_GAME,
    READ_GAMES,
    READ_SHEET,
    READ_VALUES,
    READ_MAP,
    READ_PLAYER,
    READ_SETTINGS,
    RUN_LIVE,
    RUN_ENDED,
    PIN_FOUND,
    WRITE_RUN,
    WRITE_COLLECTION,
    WRITE_VALUE,
    WRITE_FAVORITE,
    WRITE_SELECTION,
    WRITE_FOUND,
    WRITE_SETTING,
];

/// Handles are JSON integers below 2^53.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Operation {
    SetCollection {
        run: u64,
        collection: u64,
        on: bool,
    },
    /// `cheat`: its place in the run's sheet. Only a mod with a rest to go back to, never a button or a one-time write.
    SetValue {
        run: u64,
        cheat: u32,
        value: f64,
    },
    SelectGame {
        game: u64,
    },
    /// What PLAY does, with its questions: the game starts with its trainer; one that runs comes to the front. Only the
    /// game of the row or the button pressed.
    Play {
        game: u64,
    },
    SetFavorite {
        game: u64,
        on: bool,
    },
    /// The library is listed again.
    LookAgain,
    /// The full-screen home gives way to the window.
    Desktop,
    SetFound {
        pin: u64,
        on: bool,
    },
    SetSetting {
        setting: Switch,
        on: bool,
    },
}

/// The settings a plugin may switch: how a list or a page looks, never what the user agrees to or what leaves the PC.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Switch {
    WithTrainerOnly,
    Banner,
}

impl Operation {
    pub fn permission(&self) -> &'static str {
        match self {
            Self::SetCollection { .. } => WRITE_COLLECTION,
            Self::SetValue { .. } => WRITE_VALUE,
            Self::SelectGame { .. } | Self::LookAgain | Self::Desktop => WRITE_SELECTION,
            Self::Play { .. } => WRITE_RUN,
            Self::SetFavorite { .. } => WRITE_FAVORITE,
            Self::SetFound { .. } => WRITE_FOUND,
            Self::SetSetting { .. } => WRITE_SETTING,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if let Self::SetValue { value, .. } = self {
            ensure!(value.is_finite(), "a mod's value is not a number");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_needs_a_permission_that_exists() {
        let operations = [
            Operation::SetCollection { run: 1, collection: 2, on: true },
            Operation::SetValue { run: 1, cheat: 0, value: 1. },
            Operation::SelectGame { game: 1 },
            Operation::Play { game: 1 },
            Operation::SetFavorite { game: 1, on: true },
            Operation::LookAgain,
            Operation::Desktop,
            Operation::SetFound { pin: 1, on: true },
            Operation::SetSetting { setting: Switch::Banner, on: true },
        ];
        for operation in operations {
            assert!(PERMISSIONS.contains(&operation.permission()), "{operation:?}");
            assert!(operation.validate().is_ok());
        }
    }

    #[test]
    fn a_value_that_is_no_number_is_refused() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Operation::SetValue { run: 1, cheat: 0, value }.validate().is_err());
        }
    }
}
