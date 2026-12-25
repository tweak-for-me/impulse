//! The list's shape the user keeps per trainer (`TrainerProfile`): pins, folds and hidden sections.

use client::{
    library::GameId,
    profile::{ModLayout, TrainerProfile},
    trainer::Sheet,
};
use gpui_kit::Context;

use super::Trainers;

impl Trainers {
    /// Pins those of `rows` not pinned yet, or unpins all once they are.
    pub fn toggle_pins(&mut self, game: &GameId, rows: &[usize], cx: &mut Context<Self>) {
        if self.edit_sheet(game, |sheet, profile| sheet.toggle_pins(rows, profile)) {
            self.changed(game, cx);
        }
    }

    /// The mods do not come back at the next start.
    pub fn unsave(&mut self, game: &GameId, rows: &[usize], cx: &mut Context<Self>) {
        if self.edit_sheet(game, |sheet, profile| sheet.unsave(rows, &mut profile.values)) {
            self.changed(game, cx);
        }
    }

    /// Save passes over the mods, or keeps them again once it does over all.
    pub fn toggle_never_saved(&mut self, game: &GameId, rows: &[usize], cx: &mut Context<Self>) {
        if self.edit_sheet(game, |sheet, profile| sheet.toggle_never_saved(rows, profile)) {
            self.changed(game, cx);
        }
    }

    pub fn set_layout(&mut self, game: &GameId, layout: ModLayout, cx: &mut Context<Self>) {
        self.edit_view(game, |profile| profile.layout = layout, cx);
    }

    pub fn set_numbers(&mut self, game: &GameId, show: bool, cx: &mut Context<Self>) {
        self.edit_view(game, |profile| profile.numbers = Some(show), cx);
    }

    pub fn set_pinned_only(&mut self, game: &GameId, on: bool, cx: &mut Context<Self>) {
        if self.trainer_profile(game).pinned_only != on {
            self.edit_view(game, |profile| profile.pinned_only = on, cx);
        }
    }

    pub fn fold_all(&mut self, game: &GameId, folded: bool, cx: &mut Context<Self>) {
        if self.edit_sheet(game, |sheet, profile| sheet.fold_all(folded, profile)) {
            cx.notify();
        }
    }

    pub fn reveal(&mut self, game: &GameId, index: usize, cx: &mut Context<Self>) {
        if self.sheet(game).is_some_and(|sheet| sheet.behind_fold(index))
            && self.edit_sheet(game, |sheet, profile| sheet.reveal(index, profile))
        {
            cx.notify();
        }
    }

    pub fn toggle_fold(&mut self, game: &GameId, section: &str, cx: &mut Context<Self>) {
        if self.edit_sheet(game, |sheet, profile| sheet.toggle_fold(section, profile)) {
            cx.notify();
        }
    }

    /// Hides or shows a section of `game`'s list; `None` shows them all.
    pub fn toggle_hidden(&mut self, game: &GameId, section: Option<&str>, cx: &mut Context<Self>) {
        self.edit_view(
            game,
            |profile| match section {
                Some(section) => {
                    if !profile.hidden.remove(section) {
                        profile.hidden.insert(section.to_owned());
                    }
                }
                None => profile.hidden.clear(),
            },
            cx,
        );
    }

    fn edit_view(&mut self, game: &GameId, change: impl FnOnce(&mut TrainerProfile), cx: &mut Context<Self>) {
        let Some(sheet) = self.shelf.sheet(game) else { return };
        self.profiles.edit_trainer(&sheet.trainer, change);
        cx.notify();
    }

    /// Edits the profile of `game`'s trainer through its sheet; every copy of that trainer shows the change.
    pub(super) fn edit_sheet(&mut self, game: &GameId, change: impl FnOnce(&Sheet, &mut TrainerProfile)) -> bool {
        let Some(sheet) = self.shelf.sheet(game) else { return false };
        let trainer = sheet.trainer.clone();
        self.profiles.edit_trainer(&trainer, |profile| change(sheet, profile));
        self.shelf.restore(&trainer, self.profiles.trainer(&trainer));
        true
    }
}
