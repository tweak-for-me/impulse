//! The map's model: the open game's maps (its record's, then a linked or matched title's), the one chosen,
//! loading it, and the live run both the map and the minimap follow.

use std::{path::PathBuf, sync::Arc, time::Duration};

use blocking::unblock;
use client::{
    Registry,
    library::GameId,
    media::{self, Media},
    storage::Paths,
};
use gpui_kit::{App, AppContext, Context, Entity, SharedString, Task};
use model::{Locale, MapOffer, Ref};

use super::{
    board::{Abilities, Board, KeptCamera, show},
    kept::KeptPictures,
    live::{LiveMap, LiveRun},
    player::PlayerMarker,
    titles::{Titles, TitlesEvent},
};
use crate::{
    library::{Library, LibraryEvent},
    run::{RunEvent, Runs},
    sources::{Sources, SourcesChanged},
    trainer::{TrainerEvent, Trainers},
    ui::text::{Texts, content_locale},
};

mod back;
mod data;
mod events;
mod import;
mod minimap;
mod nearby;
mod offers;
mod pin_here;
mod route;
mod sync;

use back::Back;
pub use events::{MapsEvent, Went};
use route::Tracked;

// A closed map keeps its pins this long, so opening it again soon is instant; later they are read from disk again.
// While a trainer is live in its game, it keeps them until the run ends.
const KEPT_CLOSED: Duration = Duration::from_secs(3 * 60);

/// The stage's camera.
type Camera = Box<dyn Fn(&App) -> Option<KeptCamera>>;

pub struct Maps {
    registry: Arc<Registry>,
    library: Entity<Library>,
    runs: Entity<Runs>,
    // The games' profiles: TELEPORT HEIGHT is the game's.
    trainers: Entity<Trainers>,
    paths: Paths,
    board: Entity<Board>,
    live_map: Entity<LiveMap>,
    // Small copies of the user's pictures, for the card and the Nearby toast.
    pictures: Entity<KeptPictures>,
    titles: Entity<Titles>,
    tiles: PathBuf,
    // The game whose maps are listed, and the one a trainer is live in.
    game: Option<GameId>,
    live: Option<GameId>,
    // The record's offers, then the title's; `offers` is both.
    native: Vec<MapOffer>,
    discovered: Vec<MapOffer>,
    offers: Vec<MapOffer>,
    // The title whose offers `discovered` holds, and their locale.
    asked: Option<(Option<Ref>, Locale)>,
    // The content locale last seen: a new `Texts` in the same language (a source's catalogs) reloads nothing.
    locale: Locale,
    chosen: usize,
    // The map and revision the board was last asked for.
    held: Option<(Ref, Option<String>)>,
    // The minimap or the nearby toast is wanted.
    wanted: bool,
    panel: bool,
    pinning: bool,
    capture: Option<pin_here::Capture>,
    // The Nearby pin's name, from TELEPORT until the live board says it moved the player.
    teleporting: Option<SharedString>,
    back: Option<Back>,
    // The pin the player goes to; the boards hold it to draw.
    tracked: Option<Tracked>,
    camera: Option<Camera>,
    importing: Option<Task<()>>,
    _load: Task<()>,
    _forget: Task<()>,
    _offers: Task<()>,
}

impl Maps {
    pub fn new(
        registry: Arc<Registry>,
        paths: &Paths,
        library: Entity<Library>,
        runs: Entity<Runs>,
        trainers: Entity<Trainers>,
        sources: &Entity<Sources>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&runs, |maps, _, event: &RunEvent, cx| {
            if event.changes_state() {
                maps.follow(cx);
            }
        })
        .detach();
        cx.subscribe(&trainers, |maps, _, event: &TrainerEvent, cx| {
            // A copy shows (`Installed`), or goes with no other yet (`Changed`, as a switch's load).
            if let TrainerEvent::Installed(game) | TrainerEvent::Changed(game) = event
                && maps.game.as_ref() == Some(game)
            {
                maps.follow_trainer(Some(game), cx);
            }
        })
        .detach();
        cx.observe_global::<Texts>(Self::relocalize).detach();
        cx.subscribe(&library, |maps, _, event: &LibraryEvent, cx| {
            // An import's progress changes no game.
            if !matches!(event, LibraryEvent::Importing | LibraryEvent::ImportChanged) {
                maps.gather(cx);
            }
        })
        .detach();
        // After `Titles`' own: a source gone has left the titles before the offers are gathered.
        let titles = cx.new(|cx| Titles::new(registry.clone(), sources, cx));
        cx.subscribe(sources, |maps, _, SourcesChanged { changed, .. }, cx| maps.sources_changed(changed, cx)).detach();
        // Whoever offers LINK A MAP reads the titles through `Maps`.
        cx.subscribe(&titles, |maps, _, _: &TitlesEvent, cx| {
            maps.gather(cx);
            cx.notify();
        })
        .detach();
        let art = Media::Pictures.dir(paths);
        let board = cx.new(|_| Board::new(paths.clone(), art.clone()));
        PlayerMarker::init(paths, cx);
        let live_board = cx.new(|_| Board::live(paths.clone(), art));
        Self::hear_boards(&board, &live_board, cx);
        let live_map = cx.new(|cx| LiveMap::new(registry.clone(), live_board, board.clone(), Media::Tiles.dir(paths), paths, cx));
        Self {
            registry,
            library,
            runs,
            trainers,
            paths: paths.clone(),
            board,
            live_map,
            pictures: cx.new(|_| KeptPictures::new(paths.map_media())),
            titles,
            tiles: Media::Tiles.dir(paths),
            game: None,
            live: None,
            native: Vec::new(),
            discovered: Vec::new(),
            offers: Vec::new(),
            asked: None,
            locale: content_locale(cx),
            chosen: 0,
            held: None,
            wanted: false,
            panel: false,
            pinning: false,
            capture: None,
            teleporting: None,
            back: None,
            tracked: None,
            camera: None,
            importing: None,
            _load: Task::ready(()),
            _forget: Task::ready(()),
            _offers: Task::ready(()),
        }
    }

    pub fn mapped(&self) -> bool {
        !self.offers.is_empty()
    }

    pub(super) fn titles(&self) -> &Entity<Titles> {
        &self.titles
    }

    /// TELEPORT HEIGHT for the open game: kept in its profile, and given to the board at once.
    pub(super) fn set_lift(&mut self, lift: f64, cx: &mut Context<Self>) {
        let Some(game) = &self.game else { return };
        let lift = self.trainers.update(cx, |trainers, _| trainers.set_teleport_lift(game, lift));
        self.board.update(cx, |board, cx| board.set_lift(lift, cx));
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.board.read(cx).is_open()
    }

    pub fn live_map(&self) -> &Entity<LiveMap> {
        &self.live_map
    }

    pub fn pictures(&self) -> &Entity<KeptPictures> {
        &self.pictures
    }

    pub(super) fn board(&self) -> &Entity<Board> {
        &self.board
    }

    pub(super) fn offers(&self) -> &[MapOffer] {
        &self.offers
    }

    pub(super) fn chosen(&self) -> usize {
        self.chosen
    }

    /// Where the camera is read: the board keeps it with the map's state before it lets go of the map.
    pub(super) fn set_camera(&mut self, camera: impl Fn(&App) -> Option<KeptCamera> + 'static) {
        self.camera = Some(Box::new(camera));
    }

    pub fn set_panel(&mut self, watched: bool, cx: &mut Context<Self>) {
        if self.panel == watched {
            if watched && self.board.read(cx).unloaded() {
                self.ensure_loaded(cx);
            }
            return;
        }
        self.panel = watched;
        self.board.update(cx, |board, _| board.set_panel(watched));
        if watched {
            self.ensure_loaded(cx);
        }
        self.follow(cx);
        self.forget_later(cx);
        cx.emit(super::PanelChange::Content);
    }

    pub(super) fn panel_ready(&self, cx: &App) -> bool {
        let board = self.board.read(cx);
        self.panel
            && self.game.as_ref() == self.library.read(cx).open_id()
            && self.offers.get(self.chosen).is_some_and(|offer| board.ready_for(&offer.id))
    }

    pub(super) fn panel_busy(&self, cx: &App) -> bool {
        self.pinning || self.board.read(cx).teleporting
    }

    fn ensure_loaded(&mut self, cx: &mut Context<Self>) {
        self._forget = Task::ready(());
        let chosen = self.offers.get(self.chosen).map(|offer| (offer.id.clone(), offer.revision.clone()));
        if self.held != chosen || self.board.read(cx).unloaded() {
            self.choose(self.chosen, cx);
        }
    }

    pub(super) fn open(&mut self, cx: &mut Context<Self>) {
        self.ensure_loaded(cx);
        self.board.update(cx, |board, cx| board.set_open(true, cx));
        self.follow(cx);
        cx.notify();
    }

    pub(super) fn close(&mut self, cx: &mut Context<Self>) {
        self.importing = None;
        self.keep_view(cx);
        self.board.update(cx, |board, cx| {
            board.save(cx);
            board.set_open(false, cx);
        });
        self.forget_later(cx);
        cx.notify();
    }

    /// The board saves the map it lets go of.
    pub(super) fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.is_open(cx) {
            self.keep_view(cx);
        }
        cx.emit(super::PanelChange::Content);
        self.chosen = index;
        cx.notify();
        let Some(offer) = self.offers.get(index).cloned() else { return };
        if self.held.as_ref().is_none_or(|(held, _)| *held != offer.id) {
            self.importing = None;
        }
        self.held = Some((offer.id.clone(), offer.revision.clone()));
        let locale = content_locale(cx);
        let shared = self.live_map.read(cx).board.read(cx).loaded(&offer.id, &locale);
        self.board.update(cx, |board, cx| board.pending(offer.id.clone(), &offer.name, locale, cx));
        // The minimap's copy, when it shows this map; a load of its own unless the minimap's is done.
        if self.board.update(cx, |board, cx| board.take(shared, cx)) && !self.panel {
            self._load = Task::ready(());
            return;
        }
        self.load(&offer, cx);
    }

    fn load(&mut self, offer: &MapOffer, cx: &mut Context<Self>) {
        let snapshots = self.registry.map(offer, &content_locale(cx));
        let board = self.board.downgrade();
        self._load = cx.spawn(async move |_, cx| {
            let _ = show(&board, snapshots, cx).await;
        });
    }

    pub(super) fn ask_shot_pin(&mut self, cx: &mut Context<Self>) {
        cx.emit(MapsEvent::PinWithShot);
    }

    /// Marks the chosen map stale at its source, forgets its tiles remembered absent and loads it again.
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(offer) = self.offers.get(self.chosen).cloned() else { return };
        // A map that failed or still loads is asked again too; it has no tiles to forget yet.
        let sets = self.board.read(cx).map.ready().map_or(&[][..], |map| &map.tile_sets[..]);
        let templates: Vec<String> = sets.iter().map(|set| set.tiles.template.clone()).collect();
        self.registry.refresh(&offer.id);
        let (tiles, board) = (self.tiles.clone(), self.board.downgrade());
        // As `_load`: choosing another map or language drops it.
        self._load = cx.spawn(async move |maps, cx| {
            unblock(move || media::forget_missing(&tiles, &templates.iter().map(String::as_str).collect::<Vec<_>>())).await;
            let Ok(snapshots) = maps.update(cx, |maps, cx| {
                cx.emit(MapsEvent::Retile);
                maps.registry.map(&offer, &content_locale(cx))
            }) else {
                return;
            };
            let _ = show(&board, snapshots, cx).await;
        });
    }

    /// Another content language: the open map loads again in it, a closed one lets go of its copy; the minimap's
    /// search starts over.
    fn relocalize(&mut self, cx: &mut Context<Self>) {
        let locale = content_locale(cx);
        if locale == self.locale {
            return;
        }
        self.locale = locale;
        if self.is_open(cx) || self.panel {
            self.choose(self.chosen, cx);
        } else {
            self._load = Task::ready(());
            self.board.update(cx, |board, _| board.forget());
        }
        self.live_map.update(cx, |live, cx| live.relocalize(cx));
        self.gather(cx);
    }

    fn keep_view(&mut self, cx: &mut Context<Self>) {
        let Some(camera) = &self.camera else { return };
        let view = camera(cx);
        self.board.update(cx, |board, _| board.keep_camera(view));
    }

    /// The board shows what the open game's trainer can do, from its copy on show.
    fn follow_trainer(&self, game: Option<&GameId>, cx: &mut Context<Self>) {
        let sheet = game.and_then(|game| self.trainers.read(cx).sheet(game));
        let abilities = sheet.map_or_else(Abilities::default, |sheet| Abilities { location: sheet.location, teleport: sheet.teleport });
        self.board.update(cx, |board, cx| board.set_abilities(abilities, cx));
    }

    /// The open map follows the live run of its game; the minimap the live run, wherever.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let open = self.is_open(cx) || self.panel;
        let runs = self.runs.read(cx);
        let run = runs.live_run().filter(|(game, _)| open && self.game.as_ref() == Some(*game)).map(|(_, run)| run.clone());
        let live = runs.live().cloned();
        self.board.update(cx, |board, cx| board.set_run(run, cx));
        if self.live != live {
            self.live = live;
            self.forget_later(cx);
        }
        self.follow_minimap(cx);
        self.reconcile(cx);
    }

    fn kept(&self, cx: &App) -> bool {
        self.panel || self.is_open(cx) || self.live.is_some() && self.live == self.game
    }

    /// A closed map whose game has no live trainer lets go of its pins after a while.
    fn forget_later(&mut self, cx: &mut Context<Self>) {
        if self.kept(cx) || self.board.read(cx).unloaded() {
            self._forget = Task::ready(());
            return;
        }
        self._forget = cx.spawn(async move |maps, cx| {
            cx.background_executor().timer(KEPT_CLOSED).await;
            maps.update(cx, |maps, cx| {
                // Opened or gone live meanwhile (PIN HERE may have chosen the map): kept.
                if maps.kept(cx) {
                    return;
                }
                // A load on its way would install into the map let go of.
                maps._load = Task::ready(());
                maps.board.update(cx, |board, _| board.forget());
            })
            .ok();
        });
    }
}
