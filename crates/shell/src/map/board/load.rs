//! A board's copy of a map: waited for, taken from the other board or its own load, let go of.

use std::{rc::Rc, sync::Arc};

use anyhow::Result;
use client::{
    library::GameId,
    map::{Content, listing::Haystacks, own::Calibration, state::Saved},
};
use futures::{StreamExt, stream::BoxStream};
use gpui_kit::{AppContext as _, AsyncApp, Context, Entity, WeakEntity};
use model::{Failure, Locale, Map, MapOffer, Snapshot};

use super::{Board, BoardEvent};
use crate::{Load, map::pictures::icons::Icons};

/// A board's copy of a map, as another board takes it.
pub struct Shared {
    pub map: Rc<Map>,
    icons: Entity<Icons>,
    haystacks: Rc<Haystacks>,
    settled: bool,
}

impl Board {
    pub fn requested(&self, offer: &MapOffer, game: Option<&GameId>, locale: &Locale) -> bool {
        self.asked() == Some((&offer.id, game, locale, offer.revision.as_deref()))
    }

    /// `offer`'s map shows, and no load of it is on its way.
    pub fn settled_on(&self, offer: &MapOffer, game: Option<&GameId>, locale: &Locale) -> bool {
        self.requested(offer, game, locale) && self.settled && self.map.ready().is_some()
    }

    pub fn loaded(&self, offer: &MapOffer, game: Option<&GameId>, locale: &Locale) -> Option<Shared> {
        if !self.requested(offer, game, locale) {
            return None;
        }
        self.shared()
    }

    pub fn shared(&self) -> Option<Shared> {
        let (Load::Ready(map), Some((icons, _))) = (&self.map, &self.icons) else { return None };
        Some(Shared { map: map.clone(), icons: icons.clone(), haystacks: self.search.haystacks().clone(), settled: self.settled })
    }

    pub(in crate::map) fn content(&self, map: &Rc<Map>) -> Content {
        Content::new(map.clone(), self.saved.clone(), self.search.haystacks().clone())
    }

    /// Shows another board's copy, if any; true when it is settled and needs no load of its own.
    pub fn take(&mut self, shared: Option<Shared>, cx: &mut Context<Self>) -> bool {
        let Some(shared) = shared else { return false };
        let settled = shared.settled;
        self.share(shared, cx);
        self.settled = settled;
        settled
    }

    /// Shows another board's copy while this board's own load may still be on its way.
    pub fn share(&mut self, shared: Shared, cx: &mut Context<Self>) {
        self.install(shared.map, Some((shared.icons, shared.haystacks)), cx);
    }

    pub fn retie(&mut self, change: Calibration, cx: &mut Context<Self>) {
        let Some(mut shared) = self.shared() else { return };
        change.apply(Rc::make_mut(&mut shared.map));
        self.share(shared, cx);
    }

    /// Waits for the map `offer` names, as `game` has it, in `locale`; the one shown keeps its state on disk first.
    pub fn pending(&mut self, offer: &MapOffer, game: Option<GameId>, locale: Locale, cx: &mut Context<Self>) {
        self.save(cx);
        // The same map again (a revision, a language) keeps its open group.
        if self.id.as_ref() != Some(&offer.id) {
            self.search.set_scope(None, &self.layers);
        }
        self.unload();
        (self.id, self.game, self.locale, self.compare) = (Some(offer.id.clone()), game, Some(locale), None);
        self.revision = offer.revision.clone();
        self.title.clone_from(&offer.name);
        cx.emit(super::MapChange::Content);
        if self.saved.original() {
            self.saved_mut().set_original(false);
        }
        self.watch(cx);
        cx.notify();
    }

    /// A fresh copy of the map on screen keeps the user's state and the open card, its pin found by id.
    fn install(&mut self, map: Rc<Map>, shared: Option<(Entity<Icons>, Rc<Haystacks>)>, cx: &mut Context<Self>) {
        let (icons, haystacks) = shared.unwrap_or_else(|| (cx.new(|cx| Icons::new(&map, self.art.clone(), cx)), Rc::default()));
        self.icons = Some((icons.clone(), cx.observe(&icons, |_, _, cx| cx.notify())));
        // A copy shared after this board's own load failed is a first one too.
        let first = !matches!(self.map, Load::Ready(_));
        let retiled = !matches!(&self.map, Load::Ready(shown) if shown.tile_sets == map.tile_sets);
        if first {
            self.saved = Rc::new(self.id.as_ref().map_or_else(Saved::default, |id| {
                let mut saved = Saved::load(&self.paths, id, &map);
                saved.set_title(&self.title);
                saved
            }));
            self.follow_look(cx);
        }
        // Titles an older build saved turn into ids once a copy names them.
        if !self.saved.view().hidden_labels.is_empty() {
            self.saved_mut().view_mut().resolve(&map.regions);
        }
        let card = self.map.ready().zip(self.card.as_ref()).and_then(|(shown, place)| place.carried(shown, &map));
        self.search.install(haystacks);
        (self.map, self.card) = (Load::Ready(map), card);
        self.index_route();
        self.recount();
        self.want_icons(cx);
        self.watch(cx);
        cx.emit(super::MapChange::Content);
        cx.emit(BoardEvent::Installed { first, retiled });
        self.waited(cx);
        cx.notify();
    }

    /// The map could not be loaded; a copy on screen stays.
    pub fn fail(&mut self, why: Failure, cx: &mut Context<Self>) {
        if matches!(self.map, Load::Pending) {
            self.map = Load::Failed(why);
            cx.emit(super::MapChange::Content);
            cx.notify();
        }
    }

    /// Whether showing the map has to load it: it failed, or it was let go of.
    pub fn unloaded(&self) -> bool {
        matches!(self.map, Load::Failed(_)) || self.id.is_none()
    }

    /// Lets go of the map, closed for a while; the user's state of it was saved when it closed.
    pub fn forget(&mut self) {
        self.unload();
        (self.id, self.game, self.locale, self.revision) = (None, None, None, None);
        (self.saved, self.layers) = (Rc::default(), Rc::default());
    }

    /// Lets go of the copy shown and of what points into it.
    fn unload(&mut self) {
        // Same run, but pending teleports belong to the old map.
        self.run_id = Arc::new(*self.run_id);
        self.search.unload();
        (self.map, self.icons, self.settled) = (Load::Pending, None, false);
        (self.card, self.waiting, self._fixes) = (None, None, None);
    }
}

/// Shows each copy on `board`, then marks it settled; a cached one only when the board holds none, as the other board
/// may have shared its own.
pub async fn show(board: &WeakEntity<Board>, mut snapshots: BoxStream<'static, Snapshot<Map>>, cx: &mut AsyncApp) -> Result<()> {
    while let Some(snapshot) = snapshots.next().await {
        board.update(cx, |board, cx| match snapshot {
            Snapshot::Cached(Some(_)) if matches!(board.map, Load::Ready(_)) => {}
            Snapshot::Cached(Some(map)) | Snapshot::Fresh(Ok(map)) => board.install(Rc::new(map), None, cx),
            // The network is next.
            Snapshot::Cached(None) => {}
            Snapshot::Fresh(Err(e)) => board.fail(e, cx),
        })?;
    }
    board.update(cx, |board, _| board.settled = true)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use client::storage::Paths;

    use super::*;

    #[test]
    fn even_a_settled_board_needs_the_same_map_game_revision_and_locale() {
        let mut board = Board::new(Paths::new(""), PathBuf::new());
        let mut offer =
            MapOffer { id: model::Ref::parse("test:bay").unwrap(), name: "Bay".into(), revision: Some("a".into()), thumbnail: None };
        let locale = Locale::new("en");
        board.id = Some(offer.id.clone());
        board.locale = Some(locale.clone());
        let [game, other] = ["wand:1", "wand:2"].map(GameId::parse);
        board.game = game.clone();
        board.revision = offer.revision.clone();
        board.settled = true;
        assert!(board.requested(&offer, game.as_ref(), &locale));
        assert!(!board.requested(&offer, game.as_ref(), &Locale::new("fr")));
        assert!(!board.requested(&offer, other.as_ref(), &locale), "each may tie it otherwise");
        offer.revision = Some("b".into());
        assert!(!board.requested(&offer, game.as_ref(), &locale));
        let pending_move = Arc::downgrade(&board.run_id);
        board.forget();
        assert!(board.asked().is_none());
        assert!(pending_move.upgrade().is_none());
    }
}
