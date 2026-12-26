//! The live game's map for the minimap, whatever page is open: picked, loaded and followed on a board of its
//! own, which shares the big map's copy and the user's state of it when both show the same map.

mod nearby;

use std::{path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use anyhow::Result;
use client::{
    Registry,
    map::route::Course,
    storage::{Paths, Stored},
};
use gpui_kit::{App, AppContext, AsyncApp, Context, Entity, EntityId, EventEmitter, SharedString, Subscription, Task, WeakEntity};
use model::{Locale, MapOffer, Ref};
use serde::{Deserialize, Serialize};

use super::board::{Board, BoardEvent, Pinned, show};
use crate::{
    Load,
    run::{Run, Tracked, Tracker},
    ui::text::content_locale,
};
pub use nearby::{Face, Nearby, Picture};

// Tile levels above the map's deepest: where the minimap starts and how far the wheel takes it.
const ZOOM: f64 = 1.;
const ZOOMS: (f64, f64) = (-1., 6.);
// A turn of the wheel is kept once it rests.
const SETTLE: Duration = Duration::from_millis(500);

/// The player moved while a pin is tracked: its strip reads the way again, nothing else of the live map changed.
pub struct Walked;

impl EventEmitter<Walked> for LiveMap {}

/// The pin the player tracks, as the live map has it: its name, and the way to it while the player is placed.
pub struct Tracking {
    pub name: SharedString,
    pub course: Option<Course>,
}

/// A live run whose trainer can place the player, with its game's maps.
pub struct LiveRun {
    pub offers: Vec<MapOffer>,
    pub run: Run,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    zoom: f64,
    /// The minimap turns with the player's heading; else north is up.
    heading_up: bool,
    /// The minimap draws the Nearby toast's pin as a selected one.
    accent_nearby: bool,
}

impl Default for Kept {
    fn default() -> Self {
        Self { zoom: ZOOM, heading_up: false, accent_nearby: true }
    }
}

pub struct LiveMap {
    registry: Arc<Registry>,
    pub(super) board: Entity<Board>,
    big: Entity<Board>,
    nearby: Entity<Nearby>,
    pub(super) tile_dir: PathBuf,
    kept: Stored<Kept>,
    offers: Vec<MapOffer>,
    // The run's tracker.
    following: Option<EntityId>,
    // The tracked pin's map: the one the live map holds first, so the HUD can read the way to it.
    prefer: Option<Ref>,
    // The trainer tells where the player is now: not in menus and loading screens.
    placed: bool,
    zoom: f64,
    _tracked: Option<Subscription>,
    _load: Task<()>,
    _save: Task<()>,
}

impl LiveMap {
    pub(super) fn new(
        registry: Arc<Registry>,
        board: Entity<Board>,
        big: Entity<Board>,
        tile_dir: PathBuf,
        paths: &Paths,
        cx: &mut Context<Self>,
    ) -> Self {
        // Every change to the big board's state of a map makes a new copy, and comes with a notify.
        cx.observe(&big, |live, _, cx| live.adopt(cx)).detach();
        // A copy either board installs goes to the other when it shows the same map, so both hold one.
        cx.subscribe(&big, |live, big, event: &BoardEvent, cx| {
            if matches!(event, BoardEvent::Installed { .. }) {
                share(&big, &live.board, cx);
            }
        })
        .detach();
        cx.subscribe(&board, |live, board, event: &BoardEvent, cx| match event {
            BoardEvent::Installed { .. } => {
                share(&board, &live.big, cx);
                // The HUD may show it now, with the big board's state of the same map.
                live.adopt(cx);
                cx.notify();
            }
            // The tracked pin's distance moves with the player.
            BoardEvent::Moved { fix: true } if board.read(cx).route().is_some() => cx.emit(Walked),
            _ => {}
        })
        .detach();
        let kept = Stored::<Kept>::load(paths.minimap());
        let zoom = kept.zoom;
        let nearby = cx.new(|cx| Nearby::new(board.clone(), cx));
        Self {
            registry,
            board,
            big,
            nearby,
            tile_dir,
            kept,
            offers: Vec::new(),
            following: None,
            prefer: None,
            placed: false,
            zoom,
            _tracked: None,
            _load: Task::ready(()),
            _save: Task::ready(()),
        }
    }

    /// The map is up and can place the player.
    pub fn ready(&self, cx: &App) -> bool {
        matches!(&self.board.read(cx).map, Load::Ready(map) if map.frame.is_some())
    }

    /// Known only while some map follows the player.
    pub fn placed(&self) -> bool {
        self.placed
    }

    /// While shown over the game, the minimap follows the player closely.
    pub fn set_shown(&self, shown: bool, cx: &mut App) {
        self.board.update(cx, |board, cx| board.set_open(shown, cx));
    }

    pub(super) fn set_run(&mut self, run: Option<LiveRun>, cx: &mut Context<Self>) {
        let Some(LiveRun { offers, run }) = run else {
            // No run followed, none to follow: an unrelated event leaves the board as it is.
            if self.following.is_none() && self.offers.is_empty() {
                return;
            }
            (self.offers, self.following, self.placed, self._tracked, self._load) = (Vec::new(), None, false, None, Task::ready(()));
            self.nearby.update(cx, |nearby, cx| nearby.dismiss(cx));
            self.board.update(cx, |board, cx| {
                board.forget();
                board.set_run(None, cx);
            });
            return cx.notify();
        };
        // Asked again for the run it follows: nothing changes.
        let tracker = run.tracker.as_ref().map(Entity::entity_id);
        if tracker == self.following && offers == self.offers {
            return;
        }
        if tracker != self.following {
            self.track(run.tracker.as_ref(), cx);
            if let Some(tracker) = tracker {
                self.nearby.update(cx, |nearby, cx| nearby.follow(tracker, cx));
            }
        }
        self.following = tracker;
        self.board.update(cx, |board, cx| board.set_run(Some(run), cx));
        if offers != self.offers {
            self.offers = offers;
            self.load(cx);
        }
    }

    /// Tells only when the player comes or goes, not each fix.
    fn track(&mut self, tracker: Option<&Entity<Tracker>>, cx: &mut Context<Self>) {
        self.placed = tracker.is_some_and(|tracker| tracker.read(cx).last().is_some());
        self._tracked = tracker.map(|tracker| {
            cx.subscribe(tracker, |live, source, _: &Tracked, cx| {
                let placed = source.read(cx).last().is_some();
                if placed != live.placed {
                    live.placed = placed;
                    cx.notify();
                }
            })
        });
        cx.notify();
    }

    /// The big map's choice first when it is one of the game's maps, then the rest in order, until one can
    /// place the player.
    fn load(&mut self, cx: &mut Context<Self>) {
        let mut offers = self.offers.clone();
        let (big, prefer) = (self.big.read(cx).id(), self.prefer.as_ref());
        for first in [big, prefer].into_iter().flatten() {
            if let Some(at) = offers.iter().position(|offer| &offer.id == first) {
                offers[..=at].rotate_right(1);
            }
        }
        let (registry, board, big, locale) = (self.registry.clone(), self.board.downgrade(), self.big.downgrade(), content_locale(cx));
        self._load = cx.spawn(async move |live, cx| {
            let _ = load(live, board, big, registry, offers, &locale, cx).await;
        });
    }

    /// Tracking `map` (or no longer): the live map holds it first, loading it again when it holds another.
    pub(super) fn prefer(&mut self, map: Option<Ref>, cx: &mut Context<Self>) {
        if self.prefer == map {
            return;
        }
        self.prefer = map;
        let held = self.board.read(cx).id();
        if self.prefer.as_ref().is_some_and(|map| held != Some(map) && self.offers.iter().any(|offer| &offer.id == map)) {
            self.load(cx);
        }
    }

    pub(super) fn sources_changed(&mut self, changed: &[model::SourceId], cx: &mut Context<Self>) {
        if self.board.read(cx).id().is_some_and(|id| changed.contains(id.source())) {
            self.board.update(cx, |board, _| board.forget());
            self.load(cx);
        }
    }

    /// Another content language: the search for a map that places the player starts over in it.
    pub(super) fn relocalize(&mut self, cx: &mut Context<Self>) {
        if !self.offers.is_empty() {
            self.load(cx);
        }
    }

    /// Takes the big board's state of the same map; only that board writes it.
    fn adopt(&mut self, cx: &mut Context<Self>) {
        let (big, board) = (self.big.read(cx), self.board.read(cx));
        let ready = |board: &Board| matches!(board.map, Load::Ready(_));
        let same = board.id().is_some() && big.id() == board.id() && ready(big) && ready(board);
        if !same || Rc::ptr_eq(&big.saved, &board.saved) {
            return;
        }
        let saved = big.saved.clone();
        self.board.update(cx, |board, cx| board.adopt(saved, cx));
    }

    /// The camera's span for tiles at most `max_zoom` deep at the kept zoom; `tile` is a tile's side in view pixels.
    pub(super) fn span(&self, max_zoom: u8, tile: f64) -> f64 {
        tile * 2f64.powf(f64::from(max_zoom) - self.zoom)
    }

    pub fn nearby(&self) -> &Entity<Nearby> {
        &self.nearby
    }

    pub(super) fn set_nearby(&self, on: bool, cx: &mut App) {
        self.nearby.update(cx, |nearby, cx| nearby.set_on(on, cx));
    }

    pub fn heading_up(&self) -> bool {
        self.kept.heading_up
    }

    pub fn set_heading_up(&mut self, on: bool, cx: &mut Context<Self>) {
        self.kept.edit(|kept| kept.heading_up = on);
        cx.notify();
    }

    pub fn accents_nearby(&self) -> bool {
        self.kept.accent_nearby
    }

    pub fn set_accents_nearby(&mut self, on: bool, cx: &mut Context<Self>) {
        self.kept.edit(|kept| kept.accent_nearby = on);
        cx.notify();
    }

    /// The tracked pin, while the live map holds its map.
    pub fn tracking(&self, cx: &App) -> Option<Tracking> {
        let board = self.board.read(cx);
        let to = board.routed()?;
        Some(Tracking { name: to.name.to_owned().into(), course: board.course(&to) })
    }

    /// Whether a pin is tracked on the live map.
    pub fn tracks(&self, cx: &App) -> bool {
        self.board.read(cx).route().is_some()
    }

    /// The Nearby toast's pin, while the minimap marks it.
    pub(super) fn accented<'a>(&self, cx: &'a App) -> Option<&'a Pinned> {
        let nearby = self.nearby.read(cx);
        nearby.toast().filter(|_| self.kept.accent_nearby).map(|toast| &toast.spot.pin)
    }

    /// Closer for more `levels`, further for fewer.
    pub(super) fn zoom_by(&mut self, levels: f64, cx: &mut Context<Self>) {
        self.zoom = (self.zoom - levels).clamp(ZOOMS.0, ZOOMS.1);
        let zoom = self.zoom;
        self._save = cx.spawn(async move |live, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = live.update(cx, |live, _| live.kept.edit(|kept| kept.zoom = zoom));
        });
        cx.notify();
    }
}

/// `to` shows the map `from` just installed: it takes the same copy.
fn share(from: &Entity<Board>, to: &Entity<Board>, cx: &mut App) {
    let from = from.read(cx);
    let target = to.read(cx);
    if from.asked().is_none() || from.asked() != target.asked() {
        return;
    }
    let Some(shared) = from.shared() else { return };
    if !target.map.ready().is_some_and(|map| Rc::ptr_eq(map, &shared.map)) {
        to.update(cx, |board, cx| board.share(shared, cx));
    }
}

/// Loads `offers` in order until one can place the player; none can: the last is let go of.
async fn load(
    live: WeakEntity<LiveMap>,
    board: WeakEntity<Board>,
    big: WeakEntity<Board>,
    registry: Arc<Registry>,
    offers: Vec<MapOffer>,
    locale: &Locale,
    cx: &mut AsyncApp,
) -> Result<()> {
    for offer in offers {
        let shared = big.read_with(cx, |big, _| big.loaded(&offer, locale))?;
        board.update(cx, |board, cx| board.pending(&offer, locale.clone(), cx))?;
        // The big board's copy; a load of its own unless the big board's is done.
        if !board.update(cx, |board, cx| board.take(shared, cx))? {
            show(&board, registry.map(&offer, locale), cx).await?;
        }
        if live.read_with(cx, |live, cx| live.ready(cx))? {
            return Ok(());
        }
    }
    board.update(cx, |board, _| board.forget())?;
    live.update(cx, |_, cx| cx.notify())
}
