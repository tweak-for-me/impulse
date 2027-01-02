//! The map's model: the open game's maps (its record's, then a linked or matched title's), the one chosen,
//! loading it, and the live run both the map and the minimap follow.

mod autofind;
mod back;
mod data;
mod events;
mod import;
mod minimap;
mod nearby;
mod offers;
mod own;
mod pin_here;
mod route;
mod shared;
mod sync;
mod tie;
mod world;

use std::{
    path::PathBuf,
    sync::{Arc, Weak},
    time::Duration,
};

use blocking::unblock;
use client::{
    Registry,
    library::GameId,
    map::{autofind::Visits, own::OwnMaps},
    media::{self, Media},
    storage::Paths,
};
use gpui_kit::{App, AppContext, Context, Entity, SharedString, Task};
use model::{Locale, MapOffer, Ref, Session};

use super::{
    board::{Abilities, Board, KeptCamera, MapChange, show},
    live::{LiveMap, LiveRun, put_first},
    pictures::KeptPictures,
    player::PlayerMarker,
    screen::MapScreen,
    titles::{Titles, TitlesEvent},
};
use crate::{
    library::{Library, LibraryEvent},
    run::{RunEvent, Runs},
    sources::{Sources, SourcesChanged},
    trainer::{TrainerEvent, Trainers},
    ui::text::{Texts, content_locale},
};

use back::Back;
pub use events::{MapsEvent, Went};
use route::Tracked;
pub use tie::{FAR, TieStep};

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
    own: Arc<OwnMaps>,
    board: Entity<Board>,
    live_map: Entity<LiveMap>,
    // Small copies of the user's pictures, for the card and the Nearby toast.
    pictures: Entity<KeptPictures>,
    titles: Entity<Titles>,
    tiles: PathBuf,
    // The game whose maps are listed, and the one a trainer is live in.
    game: Option<GameId>,
    live: Option<GameId>,
    // The linked or matched title's offers, for the open game only.
    discovered: Vec<MapOffer>,
    offers: Vec<MapOffer>,
    // The title whose offers `discovered` holds, and their locale.
    asked: Option<(Option<Ref>, Locale)>,
    // The content locale last seen: a new `Texts` in the same language (a source's catalogs) reloads nothing.
    locale: Locale,
    chosen: usize,
    // The game's map of last time, until it is listed or the user goes to another.
    owed: Option<Ref>,
    // Data demand without a desktop window, camera or tracker.
    watched: bool,
    // What wants the live map: its docks over the game, its pins in the game's world.
    docked: bool,
    standing: bool,
    // The Nearby pin's name, from TELEPORT until the live board says it moved the player.
    teleporting: Option<SharedString>,
    // The session the maps follow, and the moves made for it: a change of it ends them (`Maps::follow`).
    followed: Option<Weak<dyn Session>>,
    epoch: Arc<()>,
    back: Option<Back>,
    // The pin the player goes to; the boards hold it to draw.
    tracked: Option<Tracked>,
    // The pins the player is at, for autofind.
    visits: Visits,
    _stay: Task<()>,
    // As it was told last.
    step: Option<TieStep>,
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
        cx.subscribe(&runs, Self::run_event).detach();
        cx.subscribe(&trainers, Self::trainer_event).detach();
        cx.observe_global::<Texts>(Self::relocalize).detach();
        cx.subscribe(&library, Self::library_event).detach();
        // After `Titles`' own: a source gone has left the titles before the offers are gathered.
        let titles = cx.new(|cx| Titles::new(registry.clone(), sources, cx));
        cx.subscribe(sources, |maps, _, SourcesChanged { changed, .. }, cx| maps.sources_changed(changed, cx)).detach();
        // Whoever offers LINK A MAP reads the titles through `Maps`.
        cx.subscribe(&titles, |maps, _, _: &TitlesEvent, cx| {
            maps.gather(false, cx);
            cx.notify();
        })
        .detach();
        let art = Media::Pictures.dir(paths);
        let board = cx.new(|_| Board::new(paths.clone(), art.clone()));
        PlayerMarker::init(paths, cx);
        MapScreen::init(paths, cx);
        let live_board = cx.new(|_| Board::live(paths.clone(), art));
        for board in [&board, &live_board] {
            board.update(cx, |_, cx| cx.observe_global::<MapScreen>(Board::look_changed).detach());
        }
        cx.observe_global::<MapScreen>(Self::autofind_changed).detach();
        cx.subscribe(&live_board, Self::live_board_event).detach();
        cx.subscribe(&board, |_, _, change: &MapChange, cx| cx.emit(change.clone())).detach();
        cx.subscribe(&board, Self::board_event).detach();
        let own = OwnMaps::open(paths, &registry);
        own.set_picks(library.read(cx).local_game_ids());
        let sources = (registry.clone(), own.clone());
        let live_map = cx.new(|cx| LiveMap::new(sources, live_board, board.clone(), Media::Tiles.dir(paths), paths, cx));
        Self {
            registry,
            library,
            runs,
            trainers,
            own,
            paths: paths.clone(),
            board,
            live_map,
            pictures: cx.new(|_| KeptPictures::new(paths.map_media())),
            titles,
            tiles: Media::Tiles.dir(paths),
            game: None,
            live: None,
            discovered: Vec::new(),
            offers: Vec::new(),
            asked: None,
            locale: content_locale(cx),
            chosen: 0,
            owed: None,
            watched: false,
            docked: false,
            standing: false,
            teleporting: None,
            followed: None,
            epoch: Arc::new(()),
            back: None,
            tracked: None,
            visits: Visits::default(),
            _stay: Task::ready(()),
            step: None,
            camera: None,
            importing: None,
            _load: Task::ready(()),
            _forget: Task::ready(()),
            _offers: Task::ready(()),
        }
    }

    fn run_event(&mut self, _: Entity<Runs>, event: &RunEvent, cx: &mut Context<Self>) {
        if event.changes_state() || matches!(event, RunEvent::Located) {
            self.follow(cx);
        }
    }

    fn trainer_event(&mut self, _: Entity<Trainers>, event: &TrainerEvent, cx: &mut Context<Self>) {
        // A copy shows (`Installed`), or goes with no other yet (`Changed`, as a switch's load).
        if let TrainerEvent::Installed(game) | TrainerEvent::Changed(game) = event
            && self.game.as_ref() == Some(game)
        {
            self.follow_trainer(Some(game), cx);
        }
    }

    fn library_event(&mut self, _: Entity<Library>, event: &LibraryEvent, cx: &mut Context<Self>) {
        // An import's progress changes no game.
        if matches!(event, LibraryEvent::Importing | LibraryEvent::ImportChanged) {
            return;
        }
        let moved = matches!(event, LibraryEvent::Listed) && self.move_own(cx);
        let title = |maps: &Self| maps.asked.as_ref().and_then(|(title, _)| title.clone());
        let (old, left) = (title(self), matches!(event, LibraryEvent::Linked).then(|| self.discovered.clone()));
        self.gather(moved, cx);
        let linked = self.game.as_ref().is_some_and(|game| self.library.read(cx).link(game).is_some());
        if let Some(left) = left.filter(|_| !linked && old != title(self)) {
            self.unlinked(&left, cx);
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

    /// The open map can use a different coordinate system than the minimap.
    pub fn follows_camera(&self, cx: &App) -> Option<bool> {
        let board = self.board.read(cx);
        if board.awaits_camera() {
            return board.tracker()?.read(cx).follows_camera();
        }
        board.fix().map(|fix| fix.camera)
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

    fn ensure_chosen(&mut self, cx: &mut Context<Self>) {
        self._forget = Task::ready(());
        let board = self.board.read(cx);
        if let Some(offer) = self.offers.get(self.chosen)
            && (board.unloaded() || !board.requested(offer, self.game.as_ref(), &self.locale))
        {
            self.choose(self.chosen, cx);
        }
    }

    /// Opens on the open game's maps; the map the board still holds, in the same revision, keeps the view of it.
    pub(super) fn open(&mut self, cx: &mut Context<Self>) {
        self.ensure_chosen(cx);
        self.board.update(cx, |board, cx| board.set_open(true, cx));
        self.follow(cx);
        cx.notify();
    }

    pub(super) fn close(&mut self, cx: &mut Context<Self>) {
        self.importing = None;
        self.store(cx);
        self.board.update(cx, |board, cx| board.set_open(false, cx));
        self.forget_later(cx);
        cx.notify();
    }

    /// The camera of an open map and what is typed on it reach the disk.
    pub(super) fn store(&mut self, cx: &mut Context<Self>) {
        self.keep_view(cx);
        self.board.update(cx, |board, cx| board.save(cx));
    }

    /// The user goes to a tab, here or on a phone: the game's maps open on it from now on.
    pub(super) fn pick(&mut self, index: usize, cx: &mut Context<Self>) {
        let (Some(game), Some(offer)) = (&self.game, self.offers.get(index)) else { return };
        self.trainers.update(cx, |trainers, _| trainers.set_map(game, &offer.id));
        self.owed = None;
        if index != self.chosen {
            self.choose(index, cx);
        }
        self.follow_minimap(false, cx);
    }

    /// The board saves the map it lets go of.
    pub(super) fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.is_open(cx) && self.board.read(cx).id().is_some() {
            self.keep_view(cx);
        }
        self.chosen = index;
        cx.emit(MapChange::Offers);
        cx.notify();
        let Some(offer) = self.offers.get(index).cloned() else { return };
        if self.board.read(cx).id() != Some(&offer.id) {
            self.importing = None;
        }
        let (game, locale) = (self.game.clone(), content_locale(cx));
        let shared = self.live_map.read(cx).board.read(cx).loaded(&offer, game.as_ref(), &locale);
        self.board.update(cx, |board, cx| board.pending(&offer, game, locale, cx));
        // The minimap's copy, when it shows this map; a load of its own unless the minimap's is done.
        if self.board.update(cx, |board, cx| board.take(shared, cx)) {
            self._load = Task::ready(());
            return;
        }
        self.load(&offer, cx);
    }

    fn load(&mut self, offer: &MapOffer, cx: &mut Context<Self>) {
        let snapshots = self.own.load(&self.registry, self.game.as_ref(), offer, &content_locale(cx));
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
        let templates: Vec<String> = sets.iter().filter_map(|set| set.tiles.template.clone()).collect();
        self.registry.refresh(&offer.id);
        let (tiles, board) = (self.tiles.clone(), self.board.downgrade());
        // As `_load`: choosing another map or language drops it.
        self._load = cx.spawn(async move |maps, cx| {
            unblock(move || media::forget_missing(&tiles, &templates.iter().map(String::as_str).collect::<Vec<_>>())).await;
            let Ok(snapshots) = maps.update(cx, |maps, cx| {
                cx.emit(MapsEvent::Retile);
                maps.own.load(&maps.registry, maps.game.as_ref(), &offer, &content_locale(cx))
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
        if self.data_wanted(cx) {
            self.choose(self.chosen, cx);
        } else {
            self._load = Task::ready(());
            self.board.update(cx, |board, _| board.forget());
        }
        self.gather(true, cx);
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

    /// The open map follows the live run of its game, and a closed one that waits for the camera; the minimap the live run,
    /// wherever.
    fn follow_board(&self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let follows = |game: &GameId| {
            let waits = board.awaits_camera() && board.game() == Some(game);
            self.game.as_ref() == Some(game) && (self.is_open(cx) || board.presenting || waits)
        };
        let run = self.runs.read(cx).live_run().filter(|(game, _)| follows(game)).map(|(_, run)| run);
        self.board.update(cx, |board, cx| board.set_run(run, cx));
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        self.follow_board(cx);
        let followed = self.runs.read(cx).live_run().and_then(|(_, run)| Some(Arc::downgrade(&run.trainer?.session)));
        let same = match (&self.followed, &followed) {
            (Some(was), Some(now)) => Weak::ptr_eq(was, now),
            (None, None) => true,
            _ => false,
        };
        if !same {
            // A move on its way was for the session before, and so is the name it would toast.
            self.followed = followed;
            self.epoch = Arc::new(());
            self.teleporting = None;
            self.back = None;
        }
        let live = self.runs.read(cx).live_game().cloned();
        if self.live != live {
            self.live = live;
            self.visits = Visits::default();
            self.forget_later(cx);
        }
        self.follow_minimap(false, cx);
        self.reconcile(cx);
    }

    fn data_wanted(&self, cx: &App) -> bool {
        self.watched || self.is_open(cx)
    }

    fn retain_board(&self, cx: &App) -> bool {
        self.data_wanted(cx) || self.live.is_some() && self.live == self.game
    }

    /// A closed map whose game has no live trainer lets go of its pins after a while.
    fn forget_later(&mut self, cx: &mut Context<Self>) {
        if self.retain_board(cx) || self.board.read(cx).unloaded() {
            self._forget = Task::ready(());
            return;
        }
        self._forget = cx.spawn(async move |maps, cx| {
            cx.background_executor().timer(KEPT_CLOSED).await;
            maps.update(cx, |maps, cx| {
                // Opened or gone live meanwhile (PIN HERE may have chosen the map): kept.
                if maps.retain_board(cx) {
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
