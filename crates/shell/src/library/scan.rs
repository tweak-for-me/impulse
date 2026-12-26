//! Listing the games: with each copy of the catalog, or without one.

use std::{sync::Arc, time::Instant};

use blocking::unblock;
use client::{Registry, library as listing};
use futures::StreamExt;
use gpui_kit::{AsyncApp, Context, Task, WeakEntity};
use model::{Failure, Snapshot};

use super::{Library, LibraryEvent, OwnersChanged, RowsChanged, rows_changed};

/// What became of a scan's list.
enum Scanned {
    Shown,
    /// The picked executables changed meanwhile.
    Outdated,
    /// A newer scan runs.
    Superseded,
}

impl Library {
    /// The latest picks, selection and open game may differ from those the scan started with.
    pub(super) fn set(&mut self, mut list: listing::Library, cx: &mut Context<Self>) {
        let was = self.open_id().cloned();
        let scanned = self.scanned;
        if scanned {
            list.migrate(&mut self.picked, &mut self.links, &mut self.selections);
        }
        let moved_to = |id: &listing::GameId| list.moved_to(id).filter(|_| scanned).cloned();
        // The one kept, not the one open: a list without its row (no catalog yet) may have opened the first meanwhile.
        let saved = self.settings.read(cx).prefs().game.clone();
        if let Some(row) = saved.as_ref().and_then(moved_to) {
            self.keep_open(row, cx);
        } else if let Some(id) = saved.filter(|id| list.game(id).is_some()) {
            self.open = Some(id);
        }
        // An away favorite shows under its install's id: the install now elsewhere lists it.
        if let Some(row) = self.shown_as.as_ref().and_then(moved_to) {
            self.shown_as = Some(row);
        }
        let on = self.on(cx);
        list.select(&mut self.selections, &self.imports, &on);
        // The browse under way, else the game shown.
        let browsed = self.wanted.clone().or_else(|| Some((self.browsed.as_ref()?.record_id()?.clone(), false)));
        let landing = list.land(self.list.as_ref(), self.open.as_ref(), browsed, self.shown_as.as_ref());
        self.list = Some(list);
        let listed = match landing {
            listing::Landing::Listed(id) => {
                self.stop_browsing();
                self.keep_open(id, cx);
                true
            }
            listing::Landing::Kept { open, browse } => {
                self.open = open;
                if let Some((record, opens)) = browse {
                    self.load_browsed(record, opens, cx);
                }
                false
            }
        };
        if listed || self.open_id() != was.as_ref() {
            cx.emit(LibraryEvent::Opened);
        }
        cx.emit(LibraryEvent::Listed);
        if self.catalog_ready {
            cx.emit(OwnersChanged);
        }
        rows_changed(cx);
    }

    /// Takes in the list of scan `seq`, made with the picked executables of `version`.
    fn scan_done(&mut self, list: listing::Library, seq: u64, version: u64, cx: &mut Context<Self>) -> Scanned {
        if self.scan_seq != seq {
            return Scanned::Superseded;
        }
        if self.picked.version() != version {
            return Scanned::Outdated;
        }
        self.scanned = true;
        self.looked = Some(Instant::now());
        self.set(list, cx);
        self.landed(cx);
        Scanned::Shown
    }

    /// The catalog's stream spoke: with a `copy` of it, or with the `failure` that left none.
    fn catalog_told(&mut self, copy: bool, failure: Option<Failure>, cx: &mut Context<Self>) {
        if copy {
            self.scanned = false;
        }
        let was = self.no_catalog();
        self.catalog_failure = failure;
        if was != self.no_catalog() {
            cx.emit(RowsChanged);
        }
        cx.notify();
    }
}

/// Lists with each copy of the catalog; until there is one, the launchers' games without their records.
pub(super) fn listen(registry: &Arc<Registry>, cx: &mut Context<Library>) -> Task<()> {
    let mut games = registry.games();
    cx.spawn(async move |library, cx| {
        // The list without a catalog runs beside the stream: a slow scan holds up neither a copy nor its failure.
        let (mut have_copy, mut without) = (false, None::<Task<()>>);
        while let Some(snapshot) = games.next().await {
            let (all, failure) = match snapshot {
                Snapshot::Cached(Some(all)) | Snapshot::Fresh(Ok(all)) => (Some(all), None),
                Snapshot::Fresh(Err(e)) if !have_copy => (None, Some(e)),
                Snapshot::Cached(None) => (None, None),
                Snapshot::Fresh(Err(_)) => continue,
            };
            have_copy |= all.is_some();
            library.update(cx, |library, cx| library.catalog_told(all.is_some(), failure, cx)).ok();
            match all {
                Some(all) => {
                    without = None;
                    rescan(&library, Arc::new(all), cx).await;
                }
                None if without.is_none() => {
                    let library = library.clone();
                    without = Some(cx.spawn(async move |cx| rescan(&library, Arc::default(), cx).await));
                }
                None => {}
            }
        }
        // A source may end its stream after a failure: the list without a catalog still lands.
        if let Some(without) = without {
            without.await;
        }
        library
            .update(cx, |library, cx| {
                library.catalog_ready = true;
                cx.emit(OwnersChanged);
            })
            .ok();
    })
}

/// Lists again only with a newer catalog: the disk copy is the one listed, a failure keeps it.
pub(super) fn refresh(registry: &Arc<Registry>, cx: &mut Context<Library>) -> Task<()> {
    let mut games = registry.games();
    cx.spawn(async move |library, cx| {
        while let Some(snapshot) = games.next().await {
            if let Snapshot::Fresh(Ok(all)) = snapshot {
                rescan(&library, Arc::new(all), cx).await;
            }
        }
    })
}

/// Lists the installed games of `games` anew, with the executables the user picked. A first list shows the last
/// scan's installs at once: reading the launchers takes minutes on a cold disk with hundreds of games.
pub(super) async fn rescan(library: &WeakEntity<Library>, mut games: Arc<Vec<model::Game>>, cx: &mut AsyncApp) {
    loop {
        let Ok((picked, version, seq, paths, registry, first)) = library.update(cx, |library, _| {
            library.scan_seq += 1;
            library.looked = None;
            let first = library.list.is_none();
            (library.picked.snapshot(), library.picked.version(), library.scan_seq, library.paths.clone(), library.registry.clone(), first)
        }) else {
            return;
        };
        if first {
            let (all, picked, paths) = (games.clone(), picked.clone(), paths.clone());
            let kept = unblock(move || listing::kept(&all, &picked, &paths)).await;
            let show = |library: &mut Library, cx: &mut Context<Library>| {
                // Another scan's list may have come meanwhile: it is newer.
                if let Some(list) = kept.filter(|_| library.scan_seq == seq && library.picked.version() == version) {
                    library.set(list, cx);
                }
            };
            library.update(cx, show).ok();
        }
        let (all, scan_paths) = (games.clone(), paths.clone());
        let (list, installs) = unblock(move || listing::scan(&all, &picked, &scan_paths)).await;
        match library.update(cx, |library, cx| library.scan_done(list, seq, version, cx)) {
            Ok(Scanned::Shown) => {
                // Kept once shown: a list dropped for a newer one never reaches the next start.
                if let Some(installs) = installs {
                    unblock(move || installs.keep(&paths)).await;
                }
                return;
            }
            Ok(Scanned::Outdated) => {}
            Ok(Scanned::Superseded) | Err(_) => return,
        }
        // Again, with the catalog as it is now.
        if let Some(all) = catalog(registry.as_ref()).await {
            games = Arc::new(all);
        }
    }
}

/// The source's games, the disk copy when there is one.
pub(super) async fn catalog(registry: &Registry) -> Option<Vec<model::Game>> {
    let mut snapshots = registry.games();
    while let Some(snapshot) = snapshots.next().await {
        match snapshot {
            Snapshot::Cached(Some(all)) | Snapshot::Fresh(Ok(all)) => return Some(all),
            Snapshot::Fresh(Err(_)) => return None,
            Snapshot::Cached(None) => {}
        }
    }
    None
}
