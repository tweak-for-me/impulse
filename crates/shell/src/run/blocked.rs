//! Why a game cannot start now: one answer for the window's LAUNCH and the panel's Start.

use client::library::Game;
use gpui_kit::App;

use super::Runs;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blocked {
    /// One run at a time: a run is under way or handing over.
    Busy,
    NotInstalled,
    /// Under Wine only the hosted game: another would start in its Proton prefix.
    NotHosted,
    /// Its cheat list is not there yet.
    NoTrainer,
}

impl Runs {
    pub fn blocked(&self, game: &Game, cx: &App) -> Option<Blocked> {
        if self.is_active() {
            Some(Blocked::Busy)
        } else if !game.installed() {
            Some(Blocked::NotInstalled)
        } else if client::wine() && self.hosted.as_ref() != Some(&game.id) {
            Some(Blocked::NotHosted)
        } else if self.trainers.read(cx).sheet(&game.id).is_none() {
            Some(Blocked::NoTrainer)
        } else {
            None
        }
    }
}
