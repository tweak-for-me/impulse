//! What the user keeps about a game itself (`GameProfile`): the star, whether it is hidden, the map's teleport height,
//! where PIN THERE aims, which tells the player's place, its overlay mode and hotkeys switch.

use client::{
    library::GameId,
    profile::{GameProfile, OverlayMode},
};
use gpui_kit::Context;
use model::Ref;

use super::{TrainerEvent, Trainers};

impl Trainers {
    pub fn toggle_favorite(&mut self, game: &GameId, cx: &mut Context<Self>) {
        let record = self.library.read(cx).game(game).and_then(|listed| listed.record_id().cloned());
        self.edit_marks(game, |profile| profile.toggle_favorite(record.as_ref()), cx);
    }

    pub fn set_hidden(&mut self, game: &GameId, hidden: bool, cx: &mut Context<Self>) {
        self.edit_marks(game, |profile| profile.hidden = hidden, cx);
    }

    /// Changes what the game lists show of the game, here and on a phone.
    fn edit_marks(&mut self, game: &GameId, change: impl FnOnce(&mut GameProfile), cx: &mut Context<Self>) {
        self.profiles.edit_game(game, change);
        cx.emit(super::GameMarksChanged);
        self.changed(game, cx);
    }

    /// The map's TELEPORT HEIGHT for the game, as kept (not a number is 0). Only the map shows it: no `TrainerEvent`.
    pub fn set_teleport_lift(&mut self, game: &GameId, lift: f64) -> f64 {
        let lift = if lift.is_finite() { lift } else { 0. };
        self.profiles.edit_game(game, |profile| profile.teleport_lift = (lift != 0.).then_some(lift));
        lift
    }

    /// How far above the middle PIN THERE aims in the game.
    pub fn set_aim(&mut self, game: &GameId, aim: u8, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |profile| profile.aim = (aim != 0).then_some(aim));
        cx.notify();
    }

    /// How far the game's camera hangs behind the player.
    pub fn set_behind(&mut self, game: &GameId, behind: u8, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |profile| profile.behind = (behind != 0).then_some(behind));
        cx.notify();
    }

    /// Whether the game's trainer places the player on a map before the game's camera does.
    pub fn set_prefer_trainer(&mut self, game: &GameId, prefer: bool, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |profile| profile.prefer_trainer = prefer);
        cx.notify();
    }

    /// The map the user picked among the game's: they open on it from now on.
    pub fn set_map(&mut self, game: &GameId, map: &Ref) {
        if self.profiles.game(game).map().as_ref() != Some(map) {
            self.profiles.edit_game(game, |profile| profile.set_map(map));
        }
    }

    /// The game's own overlay mode; `None`: the OVERLAY tab's.
    pub fn set_overlay(&mut self, game: &GameId, mode: Option<OverlayMode>, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |profile| profile.set_overlay(mode));
        self.changed(game, cx);
    }

    /// The user was warned of its anti-cheat and plays on.
    pub fn accept_risk(&mut self, game: &GameId, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |profile| profile.at_own_risk = true);
        cx.notify();
    }

    /// The game's own hotkeys switch; `None`: the app's.
    pub fn set_hotkeys(&mut self, game: &GameId, on: Option<bool>, cx: &mut Context<Self>) {
        self.profiles.edit_game(game, |profile| profile.hotkeys = on);
        cx.emit(TrainerEvent::HotkeysSwitched(game.clone()));
        cx.notify();
    }
}
