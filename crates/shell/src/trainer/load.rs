//! Only a selected trainer starts a load. Switching tabs doesn't redirect its replies.

use client::{
    library::{Game, GameId, Stamp},
    trainer::{Sheet, Slot},
};
use futures::StreamExt;
use gpui_kit::{App, Context};
use model::{EngineId, FailureKind, Locale, Offer, Ref, Snapshot, Trainer};

use super::{ReleaseReset, SessionLost, Trainers, content_locale};

/// What a load was asked for.
struct Ask {
    slot: Slot,
    trainer: Ref,
    stamp: Stamp,
    locale: Locale,
}

fn engine_of(game: &Game) -> Option<EngineId> {
    game.engine.clone().or_else(|| Some(game.offer()?.engine.clone()))
}

impl Trainers {
    pub(super) fn asked(&self, game: &Game, engine: &EngineId) -> Stamp {
        let mut stamp = game.stamp_for(engine);
        if let Some(id) = &stamp.trainer {
            stamp.version = self.profiles.game(&game.id).releases.get(id).map(|pick| pick.id.clone());
        }
        stamp
    }

    fn listed<'a>(&self, id: &GameId, cx: &'a App) -> Option<&'a Game> {
        let library = self.library.read(cx);
        library.opened().filter(|open| open.id == *id).or_else(|| library.game(id)).map(AsRef::as_ref)
    }

    pub(super) fn dropped(&mut self, cx: &mut Context<Self>) {
        self.loading.clear();
        self.shelf.outdate(None);
        for (id, engine) in self.shelf.drop_unheld() {
            if self.shelf.shows(&id, &engine) {
                self.changed(&id, cx);
            }
        }
    }

    pub(super) fn reconcile(&mut self, id: &GameId, cx: &mut Context<Self>) {
        let Some(game) = self.listed(id, cx) else { return };
        let mut changed = false;
        for engine in self.shelf.engines_of(id) {
            let offer = game.offer_for(&engine);
            if self.shelf.trainer(id, &engine).is_some_and(|old| Some(old) != offer.map(|offer| &offer.id))
                && self.shelf.forget(id, &engine)
                && self.shelf.shows(id, &engine)
            {
                changed = true;
            }
        }
        if changed {
            self.changed(id, cx);
        }
    }

    pub(super) fn open(&mut self, cx: &mut Context<Self>) {
        let Some(game) = self.library.read(cx).opened().cloned() else { return };
        let engine = engine_of(&game);
        self.reconcile(&game.id, cx);
        if self.shelf.select(&game.id, engine.clone()) {
            match self.shelf.sheet(&game.id) {
                Some(_) => self.installed(&game.id, cx),
                None => self.changed(&game.id, cx),
            }
        }
        let (Some(engine), Some(offer)) = (engine, game.offer()) else { return };
        self.end_old_pick(&game.id, offer, cx);
        let stamp = self.asked(&game, &engine);
        let slot = (game.id.clone(), engine);
        if self.shelf.is_current(&slot.0, &slot.1, &stamp) || self.loading.get(&slot).is_some_and(|(asked, _)| *asked == stamp) {
            return;
        }
        let ask = Ask { slot: slot.clone(), trainer: offer.id.clone(), stamp: stamp.clone(), locale: content_locale(cx) };
        let mut snapshots = self.registry.trainer(offer, stamp.build, &ask.locale, stamp.version.as_deref());
        let task = cx.spawn(async move |trainers, cx| {
            while let Some(snapshot) = snapshots.next().await {
                _ = trainers.update(cx, |trainers, cx| trainers.arrived(&ask, snapshot, cx));
            }
            _ = trainers.update(cx, |trainers, cx| trainers.ended(&ask, cx));
        });
        self.loading.insert(slot, (stamp, task));
    }

    /// A release newer than the chosen one ends the choice.
    fn end_old_pick(&mut self, id: &GameId, offer: &Offer, cx: &mut Context<Self>) {
        if self.profiles.game(id).releases.get(&offer.id).is_none_or(|pick| !pick.outdated(offer.revision.as_deref())) {
            return;
        }
        self.profiles.edit_game(id, |profile| profile.releases.remove(&offer.id));
        // The menu's list is as old; the menu may be open.
        if self.releases.remove(&offer.id).is_some() {
            self.load_releases(cx);
        }
        cx.emit(ReleaseReset);
    }

    /// An answer to what the game no longer asks for is dropped.
    fn arrived(&mut self, ask: &Ask, snapshot: Snapshot<Trainer>, cx: &mut Context<Self>) {
        let (id, engine) = &ask.slot;
        if self.listed(id, cx).is_none_or(|game| self.asked(game, engine) != ask.stamp) {
            return;
        }
        let mut installed = false;
        match snapshot {
            Snapshot::Cached(Some(trainer)) | Snapshot::Fresh(Ok(trainer)) => {
                let sheet = Sheet::new(trainer, ask.trainer.clone(), ask.stamp.clone(), self.profiles.trainer(&ask.trainer));
                installed = self.shelf.put(id, engine, sheet);
            }
            Snapshot::Cached(None) => self.shelf.pending(id, engine),
            Snapshot::Fresh(Err(error)) => {
                if error.kind == FailureKind::SignedOut {
                    cx.emit(SessionLost);
                }
                self.shelf.failed(id, engine, error);
            }
        }
        match self.shelf.shows(id, engine) {
            true if installed => self.installed(id, cx),
            true => self.changed(id, cx),
            false => {}
        }
    }

    fn ended(&mut self, ask: &Ask, cx: &mut Context<Self>) {
        self.loading.remove(&ask.slot);
        let (id, engine) = &ask.slot;
        let relocalized = content_locale(cx) != ask.locale;
        if relocalized {
            self.shelf.outdate(Some((id, engine)));
        }
        if self.shelf.shows(id, engine) {
            self.changed(id, cx);
            if relocalized && self.library.read(cx).open_id() == Some(id) {
                self.open(cx);
            }
        }
    }
}
