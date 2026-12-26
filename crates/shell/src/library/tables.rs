//! What the user does with a game's trainers by engine and with an import: the engine a game uses, an import taken off
//! a game and put back, a newer file in its place, an import deleted. A run occupies its engine of the game (its choices)
//! and the exact trainer it uses (its file, its trust, wherever kept); the game's other engines stay open to edits.
//! Its install is the game's (`Holds::holds`): nothing here changes it.

use std::cell::Cell;

use client::library::{Choice, Edition, GameId, Removed};
use futures::{
    FutureExt,
    future::{self, BoxFuture},
};
use gpui_kit::{App, Context, Entity, Task, Window};
use i18n::Arg;
use model::{Draft, EngineId, Failure, FailureKind, Imported, Ref};
use tweak_ui::widgets::toast;

use super::{Library, LibraryEvent, importing::pick_file};
use crate::ui::{
    key, say,
    text::{app_text, t, tf},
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
    let note = toast(tf(cx, key::PAGE_TABLE_REMOVED, &[("name", Arg::Str(&name))])).action(t(cx, key::PAGE_UNDO), move |_, cx| {
        // One deleted meanwhile stays gone.
        let Some(removed) = removed.take().filter(|_| library.read(cx).imported(&trainer).is_some()) else { return };
        library.update(cx, |library, cx| library.restore(removed, cx));
    });
    say(note, window, cx);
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

    /// The user's choice of the trainer `id` uses: a catalog record's or an import's; `None` or its own is its own. `false`
    /// when a run holds the engine it is for, or a list made meanwhile has let the game go. One of another edition of the
    /// install uses that edition, unless a run occupies the game or the user's own executable runs one.
    pub fn set_trainer(&mut self, id: &GameId, choice: Option<Choice>, cx: &mut Context<Self>) -> bool {
        let Some(game) = self.game(id) else { return false };
        let own = game.record_id().cloned();
        let own_engine = game.record.as_ref().and_then(|record| Some(record.trainer.as_ref()?.engine.clone()));
        let choice = choice.filter(|choice| choice.instead_of(own.as_ref()));
        let engine = choice.as_ref().map(|choice| choice.offer.engine.clone()).or(own_engine);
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

    /// Every game keeping the import lets it go once its file is deleted.
    pub fn delete(&mut self, offer: &model::Offer, cx: &mut Context<Self>) -> Task<Result<(), Failure>> {
        if self.holds.holds_trainer(&offer.id) {
            return Task::ready(Err(held()));
        }
        let trainer = offer.id.clone();
        let deleted = self.registry.delete(offer);
        cx.spawn(async move |library, cx| {
            deleted.await?;
            library
                .update(cx, |library, cx| {
                    library.selections.purge(&trainer);
                    library.relink(cx);
                    cx.emit(LibraryEvent::Deleted(trainer));
                })
                .ok();
            Ok(())
        })
    }
}

fn held() -> Failure {
    Failure::new(FailureKind::Refused).saying(app_text(key::LIBRARY_HELD))
}
