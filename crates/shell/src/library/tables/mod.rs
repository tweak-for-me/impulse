//! What the user does with a game's trainers by engine and with an import: the engine a game uses, an import taken off
//! a game and put back, a newer file in its place, an import deleted. A run occupies its engine of the game (its choices)
//! and the exact trainer it uses (its file, its trust, wherever kept); the game's other engines stay open to edits.
//! Its install is the game's (`Holds::holds`): nothing here changes it.

mod edits;
mod shelf;

use std::cell::Cell;

pub(super) use edits::failed;
pub use edits::use_tables;
pub(super) use shelf::Shelf;
pub use shelf::{BrowseFinders, Indexed, choose_for, find_for};

use client::library::{Choice, Edition, GameId, Removed};
use futures::{
    FutureExt,
    future::{self, BoxFuture},
};
use gpui_kit::{App, Context, Entity, Window};
use i18n::Arg;
use model::{Draft, EngineId, Failure, FailureKind, Imported, Ref};

use super::{Library, LibraryEvent, importing::pick_file};
use crate::ui::{
    assets::Icon,
    key, say_undo,
    text::{app_text, tf},
};

/// Asks for a newer file of `trainer`, an import, checks it and asks before it takes the import's place.
pub fn replace_file(library: &Entity<Library>, trainer: Ref, cx: &mut App) {
    pick_file(library, &trainer.source().clone(), move |library, file, cx| library.check_file(trainer, file, cx), cx);
}

/// Takes `trainer`, an import, off `game`'s engine in use, with no question: the toast's Undo puts it back.
pub fn remove_from_game(library: &Entity<Library>, game: &GameId, trainer: &Ref, window: &mut Window, cx: &mut App) {
    let Some(opened) = library.read(cx).game(game).cloned() else { return };
    let Some(engine) = opened.engine.clone() else { return };
    let tab = opened.tabs.iter().find(|tab| tab.engine == engine);
    let name = tab.and_then(|tab| tab.choices().find(|choice| choice.offer.id == *trainer)).map(|choice| choice.name.clone());
    let Some(removed) = library.update(cx, |library, cx| library.remove(game, &engine, trainer, cx)) else { return };
    let Some(name) = name else { return };
    let (library, removed, trainer) = (library.clone(), Cell::new(Some(removed)), trainer.clone());
    let title = tf(cx, key::PAGE_TABLE_REMOVED, &[("name", Arg::Str(&name))]);
    say_undo(title, Icon::Unlink, window, cx, move |cx| {
        // One deleted meanwhile stays gone.
        let Some(removed) = removed.take().filter(|_| library.read(cx).imported(&trainer).is_some()) else { return };
        library.update(cx, |library, cx| library.restore(removed, cx));
    });
}

impl Library {
    /// A run holds the engine in use of `game`: its trainers there do not change. Another engine's may.
    pub fn held(&self, game: &GameId) -> bool {
        let engine = self.game(game).and_then(|game| game.engine.as_ref());
        engine.is_some_and(|engine| self.holds.holds_engine(game, engine))
    }

    /// A run holds `engine` of `game`, whether it is the one in use or not.
    pub fn engine_held(&self, game: &GameId, engine: &EngineId) -> bool {
        self.holds.holds_engine(game, engine)
    }

    /// A run, in any game, uses exactly `trainer`: its file and its trust do not change.
    pub fn in_a_run(&self, trainer: &Ref) -> bool {
        self.holds.holds_trainer(trainer)
    }

    /// Uses `engine`'s trainer for `game`, a run's engine too: a run goes on in its own.
    pub fn activate(&mut self, game: &GameId, engine: &EngineId, cx: &mut Context<Self>) {
        self.selections.activate(game, engine);
        self.relink(cx);
    }

    /// Resolve the identity the user saw, not the offer a dialog may still hold from an earlier catalog.
    pub fn set_trainer(&mut self, id: &GameId, selected: Option<&Ref>, cx: &mut Context<Self>) -> bool {
        let choice = match selected {
            Some(record) => {
                let Some(choice) = Choice::find(record, &self.catalog, &self.imports) else { return false };
                Some(choice)
            }
            None => None,
        };
        self.link_trainer(id, choice, cx)
    }

    /// A completed import can precede its first appearance in the list.
    pub(super) fn link_trainer(&mut self, id: &GameId, choice: Option<Choice>, cx: &mut Context<Self>) -> bool {
        let Some(game) = self.game(id) else { return false };
        let own = game.record_id();
        let engine = match (&choice, own) {
            (Some(choice), _) => Some(choice.offer.engine.clone()),
            (None, Some(id)) => {
                let Some(record) = self.catalog.iter().find(|record| record.id == *id) else { return false };
                record.trainer.as_ref().map(|offer| offer.engine.clone())
            }
            (None, None) => None,
        };
        let choice = choice.filter(|choice| choice.instead_of(own));
        if engine.as_ref().is_some_and(|engine| self.holds.holds_engine(id, engine)) {
            return false;
        }
        // An executable is replaced by its row alone, never by a trainer.
        let follows = |edition: &Edition| game.install.as_ref().is_some_and(|found| game.edition_exe(found, &edition.file).is_none());
        let other = choice.as_ref().and_then(|choice| game.edition_of(choice.record.as_ref()?)).filter(follows);
        if other.is_some() && self.holds.holds(id) {
            return false;
        }
        let choice = choice.filter(|choice| other.as_ref().is_none_or(|other| choice.instead_of(Some(&other.record.id))));
        let other = other.map(|other| other.file);
        let edition = other.clone().or_else(|| game.edition());
        match choice {
            Some(choice) => self.selections.choose(id, edition.as_deref(), &choice),
            None => self.selections.own(id, edition.as_deref(), engine.as_ref()),
        }
        match other {
            Some(edition) => self.use_source(id, false, Some(&edition), cx),
            None => self.relink(cx),
        }
        true
    }

    /// Takes `trainer` off `game`'s `engine`: in use, the one used before takes its place. What puts it back.
    pub fn remove(&mut self, game: &GameId, engine: &EngineId, trainer: &Ref, cx: &mut Context<Self>) -> Option<Removed> {
        if self.holds.holds_engine(game, engine) {
            return None;
        }
        let removed = self.selections.remove(game, engine, trainer)?;
        self.relink(cx);
        Some(removed)
    }

    /// Puts a removed choice back, unless a run holds its engine by now.
    pub fn restore(&mut self, removed: Removed, cx: &mut Context<Self>) {
        if removed.engine().is_some_and(|engine| !self.holds.holds_engine(removed.game(), &engine)) {
            self.selections.restore(removed);
            self.relink(cx);
        }
    }

    /// Commits a checked file: the import keeps its id, so the games keeping it keep their pins, collections and keys.
    /// The import's new list brings the new revision to them.
    pub fn replace(&self, draft: Draft) -> BoxFuture<'static, Result<Imported, Failure>> {
        if self.holds.holds_trainer(&draft.id) {
            return future::ready(Err(held())).boxed();
        }
        self.registry.replace(draft)
    }

    /// The user's answer to `trainer`'s code, as of the offer's `revision` they saw. The import's new revision reloads
    /// the games keeping it (`relink`).
    pub fn trust(&self, trainer: &Ref, revision: &str, trusted: bool) -> BoxFuture<'static, Result<(), Failure>> {
        if self.holds.holds_trainer(trainer) {
            return future::ready(Err(held())).boxed();
        }
        self.registry.trust(trainer, revision, trusted)
    }

    pub(in crate::library) fn delete_tables(&self, offers: &[model::Offer], window: &mut Window, cx: &mut Context<Self>) {
        use crate::ui::{
            say,
            text::{t, why},
        };
        use tweak_ui::{Role, widgets::toast};
        let mut ready = Vec::new();
        let mut locked = Vec::new();
        for offer in offers {
            if self.in_a_run(&offer.id) {
                if let Some(table) = self.imported(&offer.id) {
                    locked.push(table.name.as_str());
                }
            } else {
                ready.push(offer.clone());
            }
        }
        if !locked.is_empty() {
            say(toast(tf(cx, key::TABLES_HELD, &[("name", Arg::Str(&locked.join(", ")))])).role(Role::Warning), window, cx);
        }
        if ready.is_empty() {
            return;
        }
        let registry = self.registry.clone();
        let progress = tweak_ui::widgets::Toasts::of(window, cx).map(|toasts| toasts.push(toast(t(cx, key::TABLES_DELETING)).sticky(), cx));
        cx.spawn_in(window, async move |library, cx| {
            let results = registry.delete_many(&ready).await;
            _ = library.update_in(cx, |library, window, cx| {
                if let Some(progress) = progress {
                    progress.dismiss(cx);
                }
                let mut deleted = Vec::new();
                for (offer, result) in ready.into_iter().zip(results) {
                    match result {
                        Ok(()) => deleted.push(offer.id),
                        Err(failure) => {
                            let name = library.imported(&offer.id).map_or("", |t| t.name.as_str());
                            let reason = tf(cx, key::SOURCES_TABLE_NOT_DELETED, &[("why", Arg::Str(&why(cx, &failure)))]);
                            say(
                                toast(tf(cx, key::TABLES_IN_PROGRESS, &[("file", Arg::Str(name)), ("stage", Arg::Str(&reason))]))
                                    .role(Role::Danger),
                                window,
                                cx,
                            );
                        }
                    }
                }
                if !deleted.is_empty() {
                    library.selections.purge_many(deleted.iter());
                    library.relink(cx);
                    for id in deleted {
                        cx.emit(LibraryEvent::Deleted(id));
                    }
                }
            });
        })
        .detach();
    }
}

fn held() -> Failure {
    Failure::new(FailureKind::Refused).saying(app_text(key::LIBRARY_HELD))
}
