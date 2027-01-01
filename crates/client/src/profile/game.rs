//! What the user keeps about a game: the star, the play time, its overlay, map and trainers' releases.

use std::{collections::HashMap, sync::LazyLock};

use model::{Ref, TrainerVersion};
use serde::{Deserialize, Serialize};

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
    /// Played with no trainer beside the files of an anti-cheat: the user was warned.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub at_own_risk: bool,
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
    /// How far above the middle of the picture PIN THERE aims, one of `AIMS`: in third person the player stands in the middle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aim: Option<u8>,
    /// How far the game's camera hangs behind the player, one of `BEHIND`; `None`: as `camera::Orbit` finds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behind: Option<u8>,
    /// The trainer's coordinates place the player on a map before the game's camera does, where both can.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub prefer_trainer: bool,
    /// The map its maps open on, the one the user picked last, as `source:id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    map: Option<String>,
    /// The release chosen of each trainer it used.
    #[serde(with = "crate::storage::by_ref", skip_serializing_if = "HashMap::is_empty")]
    pub releases: HashMap<Ref, ReleasePick>,
    /// The source's game it showed as when starred: a favorite's while its install is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) record: Option<String>,
}

impl GameProfile {
    /// A game's before the user keeps anything.
    pub(super) fn blank() -> &'static Self {
        static BLANK: LazyLock<GameProfile> = LazyLock::new(GameProfile::default);
        &BLANK
    }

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
    pub(super) fn absorb(&mut self, other: GameProfile) {
        self.favorite |= other.favorite;
        self.hidden |= other.hidden;
        self.at_own_risk |= other.at_own_risk;
        self.sessions += other.sessions;
        self.played += other.played;
        if other.played_at > self.played_at || (other.played_at == self.played_at && self.last == 0) {
            (self.played_at, self.last) = (other.played_at, other.last);
        }
        if self.overlay().is_none() {
            self.set_overlay(other.overlay());
        }
        self.hotkeys = self.hotkeys.or(other.hotkeys);
        self.teleport_lift = self.teleport_lift.or(other.teleport_lift);
        self.aim = self.aim.or(other.aim);
        self.behind = self.behind.or(other.behind);
        self.prefer_trainer |= other.prefer_trainer;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_release_is_kept_until_a_newer_one_than_the_user_saw() {
        let release = |id: &str, date: &str| TrainerVersion { id: id.into(), released: Some(date.into()), cheats: 1, builds: Vec::new() };
        let (old, seen, new) = ("2026-11-05T23:23:32Z", "2026-11-22T19:12:07Z", "2026-12-01T00:00:00Z");
        let releases = [release("2", seen), release("1", old)];
        let pick = ReleasePick::new(&releases, 1, Some(old)).unwrap();
        assert!(!pick.outdated(Some(old)) && !pick.outdated(Some(seen)), "the catalog catching up with the list ends nothing");
        assert!(pick.outdated(Some(new)) && !pick.outdated(None));
        assert!(!ReleasePick::new(&releases, 1, Some(new)).unwrap().outdated(Some(new)), "a list older than the catalog");
        assert_eq!(ReleasePick::new(&releases, 2, None), None);

        let trainer = Ref::parse("s:1").unwrap();
        let kept = GameProfile { releases: HashMap::from([(trainer.clone(), pick.clone())]), ..Default::default() };
        let back: GameProfile = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        let mut row = GameProfile::default();
        assert!(!serde_json::to_string(&row).unwrap().contains("releases"));
        row.absorb(back);
        assert_eq!(row.releases[&trainer], pick, "kept through a restart and a move");
    }

    #[test]
    fn a_game_counts_each_run_and_its_time() {
        let mut game = GameProfile::default();
        game.opened(100);
        game.closed(30);
        game.opened(200);
        game.closed(12);
        assert_eq!((game.sessions, game.played, game.last, game.played_at), (2, 42, 12, 200));
    }

    #[test]
    fn a_game_keeps_its_own_overlay_mode_and_writes_none_without_one() {
        let mut earlier: GameProfile = serde_json::from_str(r#"{"favorite":true}"#).unwrap();
        assert_eq!(earlier.overlay(), None);
        assert!(!serde_json::to_string(&earlier).unwrap().contains("overlay"));
        for mode in [OverlayMode::InGame, OverlayMode::Over, OverlayMode::Off] {
            earlier.set_overlay(Some(mode));
            let back: GameProfile = serde_json::from_str(&serde_json::to_string(&earlier).unwrap()).unwrap();
            assert_eq!(back.overlay(), Some(mode));
        }
        earlier.set_overlay(None);
        assert!(!serde_json::to_string(&earlier).unwrap().contains("overlay"));
    }

    #[test]
    fn the_trainer_is_not_preferred_until_chosen_and_the_choice_survives_a_merge() {
        let mut game: GameProfile = serde_json::from_str(r#"{"favorite":true}"#).unwrap();
        assert!(!game.prefer_trainer && !serde_json::to_string(&game).unwrap().contains("prefer_trainer"));
        let chosen: GameProfile = serde_json::from_str(r#"{"prefer_trainer":true}"#).unwrap();
        game.absorb(chosen);
        assert!(game.prefer_trainer);
        game.absorb(GameProfile::default());
        assert!(game.prefer_trainer);
    }

    #[test]
    fn a_mode_kept_before_off_existed_reads_as_it_was() {
        let over: GameProfile = serde_json::from_str(r#"{"overlay_in_game":false}"#).unwrap();
        assert_eq!(over.overlay(), Some(OverlayMode::Over));
    }
}
