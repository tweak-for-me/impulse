//! A board's copy of a map: waited for, taken from the other board or its own load, let go of.

use std::rc::Rc;

use anyhow::Result;
use client::map::state::Saved;
use futures::{StreamExt, stream::BoxStream};
use gpui_kit::{AppContext as _, AsyncApp, Context, Entity, WeakEntity};
use model::{Failure, Locale, Map, Ref, Snapshot};

use super::{Board, BoardEvent};
use crate::{Load, map::icons::Icons};

/// A board's copy of a map, as another board takes it.
pub struct Shared {
    pub map: Rc<Map>,
    icons: Entity<Icons>,
    settled: bool,
}

impl Board {
    pub fn loaded(&self, id: &Ref, locale: &Locale) -> Option<Shared> {
        let (Load::Ready(map), Some((icons, _))) = (&self.map, &self.icons) else { return None };
        (self.asked() == Some((id, locale))).then(|| Shared { map: map.clone(), icons: icons.clone(), settled: self.settled })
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
        self.install(shared.map, Some(shared.icons), cx);
    }

    /// Waits for the map `id` in `locale`; the one shown keeps its state on disk first.
    pub fn pending(&mut self, id: Ref, title: &str, locale: Locale, cx: &mut Context<Self>) {
        self.save(cx);
        // The same map again (a revision, a language) keeps its open group.
        if self.id.as_ref() != Some(&id) {
            self.scope = None;
        }
        self.unload();
        (self.id, self.locale, self.compare) = (Some(id), Some(locale), None);
        title.clone_into(&mut self.title);
        if self.saved.original() {
            self.saved_mut().set_original(false);
        }
        self.watch(cx);
        cx.notify();
    }

    /// A fresh copy of the map on screen keeps the user's state and the open card, its pin found by id.
    /// `icons`: those of another board's copy; `None` cuts this copy's own.
    fn install(&mut self, map: Rc<Map>, icons: Option<Entity<Icons>>, cx: &mut Context<Self>) {
        let icons = icons.unwrap_or_else(|| cx.new(|cx| Icons::new(&map, self.art.clone(), cx)));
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
        }
        // Titles an older build saved turn into ids once a copy names them.
        if !self.saved.view().hidden_labels.is_empty() {
            self.saved_mut().view_mut().resolve(&map.regions);
        }
        let selected = match (&self.map, self.selected) {
            (Load::Ready(shown), Some(at)) => shown.pins.get(at).and_then(|pin| map.pins.iter().position(|again| again.id == pin.id)),
            _ => None,
        };
        (self.map, self.selected, self.haystacks) = (Load::Ready(map), selected, Vec::new());
        self.index();
        self.index_route();
        self.recount();
        self.want_icons(cx);
        self.watch(cx);
        cx.emit(BoardEvent::Installed { first, retiled });
        self.waited(cx);
        cx.notify();
    }

    /// The map could not be loaded; a copy on screen stays.
    pub fn fail(&mut self, why: Failure, cx: &mut Context<Self>) {
        if matches!(self.map, Load::Pending) {
            self.map = Load::Failed(why);
            cx.emit(crate::map::PanelChange::Content);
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
        (self.id, self.locale, self.saved, self.layers) = (None, None, Rc::default(), Rc::default());
    }

    /// Lets go of the copy shown and of what points into it.
    fn unload(&mut self) {
        (self.map, self.icons, self.settled, self.haystacks) = (Load::Pending, None, false, Vec::new());
        (self.selected, self.mark, self.waiting) = (None, None, None);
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
