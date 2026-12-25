//! `games.json`: what the user keeps about a game, the star and the play time, and about its trainer, the mods a
//! run starts with, their collections, the pins and the folded sections.

mod collections;

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::LazyLock,
};

use model::{Ref, TrainerVersion};
use serde::{Deserialize, Serialize};

pub use collections::{Active, COLLECTIONS_LIMIT, Collection, NAME_LENGTH};

use crate::{
    library::GameId,
    storage::{BEFORE_MOVES, Paths, Stored},
};

/// Cheat values by cheat id.
pub type Values = BTreeMap<String, f64>;

/// A trainer's release the user chose, in place of the one that fits the build.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReleasePick {
    /// Its `TrainerVersion::id`.
    pub id: String,
    /// The newest release's date when it was chosen: a newer one ends the choice.
    newest: Option<String>,
}

impl ReleasePick {
    /// The one at `at` in `releases`, newest first; the offer's `revision` may know a newer one than the list.
    pub fn new(releases: &[TrainerVersion], at: usize, revision: Option<&str>) -> Option<Self> {
        let newest = releases.first().and_then(|release| release.released.as_deref()).max(revision);
        Some(Self { id: releases.get(at)?.id.clone(), newest: newest.map(str::to_owned) })
    }

    pub fn outdated(&self, revision: Option<&str>) -> bool {
        revision > self.newest.as_deref()
    }
}

/// How a game's overlay shows: inside its picture, as a window over it, or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayMode {
    InGame,
    Over,
    Off,
}

impl OverlayMode {
    /// As this system can show it: under Wine never over the game, where no window works.
    pub fn here(self) -> Self {
        if self == Self::Over && crate::wine() { Self::InGame } else { self }
    }
}

/// A chosen `OverlayMode` as the files keep it, the app's or a game's own.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OverlayChoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    overlay_in_game: Option<bool>,
    /// Apart, as it came later: a build before it reads OFF as nothing chosen.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    overlay_off: bool,
}

impl OverlayChoice {
    pub fn get(&self) -> Option<OverlayMode> {
        match (self.overlay_off, self.overlay_in_game) {
            (true, _) => Some(OverlayMode::Off),
            (false, in_game) => in_game.map(|in_game| if in_game { OverlayMode::InGame } else { OverlayMode::Over }),
        }
    }
}

impl From<Option<OverlayMode>> for OverlayChoice {
    fn from(mode: Option<OverlayMode>) -> Self {
        let overlay_in_game = match mode {
            Some(OverlayMode::InGame) => Some(true),
            Some(OverlayMode::Over) => Some(false),
            Some(OverlayMode::Off) | None => None,
        };
        Self { overlay_in_game, overlay_off: mode == Some(OverlayMode::Off) }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GameProfile {
    pub favorite: bool,
    /// Off the game list, starred or not; a search still finds it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Runs that went live.
    pub sessions: u32,
    /// Seconds live: in all runs, and in the last one.
    pub played: u64,
    pub last: u64,
    /// When the last run went live, in seconds since the Unix epoch; 0 never.
    pub played_at: u64,
    #[serde(flatten)]
    overlay: OverlayChoice,
    /// The game's own hotkeys switch; `None`: the app's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hotkeys: Option<bool>,
    /// Game units added to the height of a map's teleports (TELEPORT HEIGHT); `None` is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teleport_lift: Option<f64>,
    /// The map its maps open on, the one the user picked last, as `source:id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    map: Option<String>,
    /// The release chosen of each trainer it used.
    #[serde(with = "crate::storage::by_ref", skip_serializing_if = "HashMap::is_empty")]
    pub releases: HashMap<Ref, ReleasePick>,
    /// The source's game it showed as when starred: a favorite's while its install is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    record: Option<String>,
}

impl GameProfile {
    /// The game's own overlay mode; `None`: the app's.
    pub fn overlay(&self) -> Option<OverlayMode> {
        self.overlay.get()
    }

    /// Counts a play at `now` (Unix seconds).
    pub fn opened(&mut self, now: u64) {
        self.sessions += 1;
        self.played_at = now;
    }

    /// Keeps a run's `secs` live.
    pub fn closed(&mut self, secs: u64) {
        self.played += secs;
        self.last = secs;
    }

    pub fn map(&self) -> Option<Ref> {
        Ref::parse(self.map.as_deref()?)
    }

    pub fn set_map(&mut self, map: &Ref) {
        self.map = Some(map.to_string());
    }

    /// Stars or unstars the game, shown as `record` while not listed.
    pub fn toggle_favorite(&mut self, record: Option<&Ref>) {
        self.favorite = !self.favorite;
        if let Some(record) = record.filter(|_| self.favorite) {
            self.record = Some(record.to_string());
        }
    }

    /// Takes in `other`, kept under another id of the same game: counts add up, its choices fill those not made.
    fn absorb(&mut self, other: GameProfile) {
        self.favorite |= other.favorite;
        self.hidden |= other.hidden;
        self.sessions += other.sessions;
        self.played += other.played;
        self.played_at = self.played_at.max(other.played_at);
        if self.last == 0 {
            self.last = other.last;
        }
        if self.overlay().is_none() {
            self.set_overlay(other.overlay());
        }
        self.hotkeys = self.hotkeys.or(other.hotkeys);
        self.teleport_lift = self.teleport_lift.or(other.teleport_lift);
        self.map = self.map.take().or(other.map);
        for (trainer, pick) in other.releases {
            self.releases.entry(trainer).or_insert(pick);
        }
        self.record = self.record.take().or(other.record);
    }

    pub fn set_overlay(&mut self, mode: Option<OverlayMode>) {
        self.overlay = mode.into();
    }
}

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
        &BLANK_TRAINER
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

static BLANK_GAME: LazyLock<GameProfile> = LazyLock::new(GameProfile::default);
static BLANK_TRAINER: LazyLock<TrainerProfile> = LazyLock::new(TrainerProfile::default);

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    games: HashMap<GameId, GameProfile>,
    #[serde(with = "crate::storage::by_ref")]
    trainers: HashMap<Ref, TrainerProfile>,
}

pub struct Profiles {
    kept: Stored<Kept>,
}

impl Profiles {
    pub fn load(paths: &Paths) -> Self {
        Self { kept: Stored::load(paths.games()) }
    }

    pub fn game(&self, game: &GameId) -> &GameProfile {
        self.kept.games.get(game).unwrap_or(&BLANK_GAME)
    }

    pub fn trainer(&self, trainer: &Ref) -> &TrainerProfile {
        self.kept.trainers.get(trainer).unwrap_or(&BLANK_TRAINER)
    }

    /// Forgets what the user kept of `trainer`: pins, collections, values.
    pub fn forget_trainer(&mut self, trainer: &Ref) {
        if self.kept.trainers.contains_key(trainer) {
            self.kept.edit(|kept| kept.trainers.remove(trainer));
        }
    }

    /// The games the user starred, installed or not, in no order, each with the record it shows as while not listed.
    pub fn favorites(&self) -> impl Iterator<Item = (&GameId, Option<Ref>)> {
        let record = |id: &GameId, profile: &GameProfile| id.as_record().or_else(|| Ref::parse(profile.record.as_deref()?));
        self.kept.games.iter().filter(|(_, profile)| profile.favorite).map(move |(id, profile)| (id, record(id, profile)))
    }

    /// The games the user hid, in no order.
    pub fn hidden(&self) -> impl Iterator<Item = &GameId> {
        self.kept.games.iter().filter(|(_, game)| game.hidden).map(|(id, _)| id)
    }

    /// Each game Impulse ran, in no order: when its last run went live and its seconds live.
    pub fn played(&self) -> impl Iterator<Item = (&GameId, (u64, u64))> {
        self.kept.games.iter().filter(|(_, game)| game.sessions > 0).map(|(id, game)| (id, (game.played_at, game.played)))
    }

    /// Takes each game to the row its key moved to (`Library::moved_to`), merged in key order with what the row has;
    /// whether one moved.
    pub fn moved(&mut self, moved_to: impl Fn(&GameId) -> Option<GameId>) -> bool {
        let mut moves: Vec<(GameId, GameId)> = self.kept.games.keys().filter_map(|key| Some((key.clone(), moved_to(key)?))).collect();
        if moves.is_empty() {
            return false;
        }
        moves.sort();
        self.kept.keep_copy(BEFORE_MOVES);
        self.kept.edit(|kept| {
            for (from, to) in moves {
                if let Some(mut profile) = kept.games.remove(&from) {
                    if let Some(record) = from.as_record() {
                        profile.record.get_or_insert_with(|| record.to_string());
                    }
                    kept.games.entry(to).or_default().absorb(profile);
                }
            }
        });
        true
    }

    /// Whether a collection of any trainer has a hotkey.
    pub fn keyed(&self) -> bool {
        self.kept.trainers.values().any(|trainer| trainer.keyed().next().is_some())
    }

    pub fn unkey_all(&mut self) {
        self.kept.edit(|kept| kept.trainers.values_mut().for_each(TrainerProfile::unkey));
    }

    /// Changes a game's profile and saves.
    pub fn edit_game<R>(&mut self, game: &GameId, change: impl FnOnce(&mut GameProfile) -> R) -> R {
        self.kept.edit(|kept| change(kept.games.entry(game.clone()).or_default()))
    }

    /// Changes a trainer's profile and saves.
    /// `edit_trainer` for what may change many times a second: written by `flush`, or with the next edit.
    pub fn change_trainer(&mut self, trainer: &Ref, change: impl FnOnce(&mut TrainerProfile)) {
        change(self.kept.get_mut().trainers.entry(trainer.clone()).or_default());
    }

    pub fn flush(&mut self) {
        self.kept.flush();
    }

    pub fn edit_trainer<R>(&mut self, trainer: &Ref, change: impl FnOnce(&mut TrainerProfile) -> R) -> R {
        self.kept.edit(|kept| change(kept.trainers.entry(trainer.clone()).or_default()))
    }
}

#[cfg(test)]
mod tests;
