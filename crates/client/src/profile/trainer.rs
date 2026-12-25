//! What the user keeps about a trainer: how its list shows, the mods a run starts with, their collections, the pins and
//! the folded sections.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use serde::{Deserialize, Serialize};

use super::collections::{self, Active, Collection};

/// Cheat values by cheat id.
pub type Values = BTreeMap<String, f64>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModLayout {
    #[default]
    Auto,
    List,
    #[serde(alias = "dense")]
    Table,
}

impl ModLayout {
    pub fn resolve(self, total: usize) -> Self {
        match (self, total) {
            (Self::Auto, 80..) => Self::Table,
            (Self::Auto, _) => Self::List,
            _ => self,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TrainerProfile {
    pub layout: ModLayout,
    /// Until explicitly chosen, only List is numbered.
    pub numbers: Option<bool>,
    /// The list is on its Pinned tab.
    pub pinned_only: bool,
    /// A run starts with `values` set.
    pub save_mods: bool,
    /// What the last run left on.
    pub values: Values,
    /// The rows Save passes over by the user's choice, by their own cheats.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub never_saved: BTreeSet<String>,
    /// The collection the last run left on, kept with `values`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<Active>,
    #[serde(deserialize_with = "collections::numbered")]
    pub collections: Vec<Collection>,
    /// Cheat ids; `None` until the user pins or unpins: the source's pins.
    pub pinned: Option<BTreeSet<String>>,
    /// Section and group ids.
    pub folded: BTreeSet<String>,
    /// v1's folded sections, by printed title: a sheet turns the ones it has into ids.
    pub folded_labels: BTreeSet<String>,
    /// The user folded or unfolded one: a big trainer's default folds no longer apply.
    pub folds_chosen: bool,
    /// Section ids the list hides; their hotkeys still fire.
    pub hidden: BTreeSet<String>,
}

impl TrainerProfile {
    /// A trainer's before the user keeps anything.
    pub fn blank() -> &'static Self {
        static BLANK: LazyLock<TrainerProfile> = LazyLock::new(TrainerProfile::default);
        &BLANK
    }

    /// The mods a run starts with, as kept; `None` unless the trainer saves them.
    pub fn saved(&self) -> Option<&Values> {
        self.save_mods.then_some(&self.values)
    }

    /// Keeps what a run `left` on, less `never_saved`; asked for only when the trainer saves mods.
    pub fn keep(&mut self, left: impl FnOnce(&BTreeSet<String>) -> (Values, Option<Active>)) {
        if self.save_mods {
            (self.values, self.active) = left(&self.never_saved);
        }
    }

    /// Nothing comes back at the next run.
    pub fn forget_kept(&mut self) {
        (self.values, self.active) = (Values::new(), None);
    }
}
