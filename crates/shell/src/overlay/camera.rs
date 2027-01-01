//! Camera discovery and tracking belong to the game, not to any one map or trainer.

use client::{
    camera::{Cameras, Fit, Fitting, Hang, Menu, Orbit, Seen},
    library::GameId,
    storage::Paths,
};
use foreground::Cursor;
use futures::StreamExt;
use gpui_kit::{App, Context, Entity, EventEmitter, Subscription, Task};
use i18n::Key;
use model::{CanvasEvent, Projection, Sight};

use crate::{
    overlay::{
        Layer,
        cards::notes::Notes,
        in_game::{InGame, InGameEvent},
    },
    run::{GameEvent, MapRun, Runs, Tracker, TrainerFix},
    settings::Settings,
    trainer::Trainers,
    ui::key,
};

const OFFSET_TOLERANCE: f32 = 0.25;

/// A new scene needs a fresh atlas.
pub(super) struct WorldOpened;

/// `GameCamera::in_menu` may be another now.
pub(super) struct MenuChanged;

pub(in crate::overlay) struct GameCamera {
    in_game: Entity<InGame>,
    layer: Entity<Layer>,
    runs: Entity<Runs>,
    trainers: Entity<Trainers>,
    settings: Entity<Settings>,
    notes: Entity<Notes>,
    cameras: Cameras,
    session: Option<CameraSession>,
    unavailable: bool,
    hud_open: bool,
}

struct CameraSession {
    game: GameId,
    run: MapRun,
    fit: Option<Fit>,
    fitting: Fitting,
    camera_offset: Option<Hang>,
    orbit: Orbit,
    menu: Menu,
    search: Option<Search>,
    _trackers: Vec<Subscription>,
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Searching,
    Found,
    NotFound,
}

struct Search {
    status: Status,
    look_around: bool,
    missed: u8,
    _events: Task<()>,
    _tracking: Task<()>,
}

impl EventEmitter<WorldOpened> for GameCamera {}
impl EventEmitter<MenuChanged> for GameCamera {}

impl CameraSession {
    fn wanted(&self, cx: &App) -> bool {
        self.run.trackers().any(|tracker| tracker.read(cx).wanted())
    }

    fn awaited(&self, cx: &App) -> bool {
        self.run.trackers().any(|tracker| tracker.read(cx).awaited())
    }

    fn trainer_tracker<'a>(&self, cx: &'a App) -> Option<&'a Tracker> {
        self.run.trainer_tracker().map(|tracker| tracker.read(cx)).filter(|tracker| tracker.wanted())
    }

    // A raw map and a calibrated map can both follow the camera without a trainer fix.
    fn needs_player<'a>(&self, cx: &'a App) -> Option<&'a Tracker> {
        if self.fit.is_some() || self.run.eye.read(cx).wanted() { None } else { self.trainer_tracker(cx) }
    }

    fn playing(&self, cx: &App) -> bool {
        self.needs_player(cx).is_none_or(|tracker| tracker.last().is_some())
    }
}

impl GameCamera {
    pub fn new(
        layer: &Entity<Layer>,
        (runs, trainers): (&Entity<Runs>, &Entity<Trainers>),
        settings: &Entity<Settings>,
        notes: &Entity<Notes>,
        paths: &Paths,
        cx: &mut Context<Self>,
    ) -> Self {
        let in_game = layer.read(cx).in_game.clone();
        cx.subscribe(&in_game, |camera, _, event: &InGameEvent, cx| {
            match event {
                InGameEvent::Canvas(CanvasEvent::Input { .. }) => return,
                InGameEvent::Gone => {
                    camera.stop(cx);
                    camera.session = None;
                }
                _ => {}
            }
            camera.unavailable = false;
            let in_game = camera.in_game.read(cx);
            if in_game.world_over() && in_game.size().is_some() {
                camera.stop(cx);
            }
            camera.sync_activation(cx);
        })
        .detach();
        cx.subscribe(runs, |camera, _, _: &GameEvent, cx| {
            camera.unavailable = false;
            camera.sync_activation(cx);
        })
        .detach();
        cx.observe(runs, |camera, _, cx| camera.sync_activation(cx)).detach();
        cx.observe(settings, |camera, _, cx| camera.sync_activation(cx)).detach();
        // A prompt suppressed by the HUD can show once the player returns.
        cx.observe(layer, |camera, layer, cx| {
            let open = layer.read(cx).is_over();
            if std::mem::replace(&mut camera.hud_open, open) && !open {
                camera.returned(cx);
            }
        })
        .detach();
        Self {
            in_game,
            layer: layer.clone(),
            runs: runs.clone(),
            trainers: trainers.clone(),
            settings: settings.clone(),
            notes: notes.clone(),
            cameras: Cameras::load(paths),
            session: None,
            unavailable: false,
            hud_open: false,
        }
    }

    fn returned(&mut self, cx: &mut Context<Self>) {
        let awaited = self.session.as_ref().is_some_and(|session| session.awaited(cx));
        if awaited && self.status() == Some(Status::NotFound) {
            self.stop(cx);
            self.sync_activation(cx);
        }
        let Some(search) = self.session.as_mut().and_then(|session| session.search.as_mut()) else { return };
        search.look_around |= awaited && search.status == Status::Searching;
        if search.look_around {
            self.notes.update(cx, |notes, cx| notes.look_around(cx));
        }
    }

    fn status(&self) -> Option<Status> {
        Some(self.session.as_ref()?.search.as_ref()?.status)
    }

    pub fn status_text(&self, cx: &App) -> Key {
        if !self.settings.read(cx).prefs().world.on || self.in_game.read(cx).off() {
            return key::WORLD_CAMERA_INACTIVE;
        }
        match self.status() {
            None if self.session.as_ref().is_some_and(|session| !session.wanted(cx)) => key::OVERLAY_WORLD_NEEDS,
            None if !self.unavailable => key::OVERLAY_WORLD_WAITS,
            Some(Status::Searching) => key::OVERLAY_WORLD_LOOKS,
            Some(Status::Found) => key::OVERLAY_WORLD_SEES,
            None | Some(Status::NotFound) => key::OVERLAY_WORLD_UNFOUND,
        }
    }

    pub fn found(&self) -> bool {
        self.status() == Some(Status::Found)
    }

    /// The game has a menu open: nothing of ours shows in it then, but for the HUD and the notes. Never with `hide_in_menus` off.
    pub fn in_menu(&self, cx: &App) -> bool {
        self.session.as_ref().is_some_and(|session| session.menu.open()) && !self.layer.read(cx).is_over()
    }

    pub fn fit(&self) -> Option<Fit> {
        self.session.as_ref()?.fit
    }

    pub fn learned_player_distance(&self, cx: &App) -> Option<f32> {
        let session = self.session.as_ref()?;
        if self.trainers.read(cx).game_profile(&session.game).behind.is_some() {
            return None;
        }
        Some(session.camera_offset?.behind)
    }

    pub fn can_find(&self, cx: &App) -> bool {
        self.session.as_ref().is_some_and(|session| session.wanted(cx))
    }

    /// The user asked to find the camera again, ignoring the saved paths.
    pub fn find(&mut self, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        if session.trainer_tracker(cx).is_some() {
            (session.fit, session.fitting) = (None, Fitting::default());
        }
        let playing = session.playing(cx);
        self.cameras.edit(&session.game, |camera| {
            camera.paths.clear();
            camera.fit = session.fit;
        });
        self.unavailable = false;
        self.stop(cx);
        if playing {
            self.start(true, cx);
        }
        self.layer.read(cx).leave();
    }

    fn sync_activation(&mut self, cx: &mut Context<Self>) {
        let available = self.settings.read(cx).prefs().world.on && self.in_game.read(cx).opens_world(cx);
        let Some((game, run)) = self.runs.read(cx).live_run().filter(|_| available) else {
            self.stop(cx);
            self.session = None;
            return self.runs.update(cx, |runs, cx| runs.set_fitted(false, cx));
        };
        // Changing trainers rewires the trackers, not the camera search or the orbit samples.
        if let Some(session) = self.session.as_mut().filter(|session| session.run.eye == run.eye) {
            if session.run != run {
                if session.run.trainer_tracker() != run.trainer_tracker() {
                    session.fitting = Fitting::default();
                }
                session._trackers = Self::subscribe(&run, cx);
                session.run = run;
            }
        } else {
            let game = game.clone();
            self.stop(cx);
            let client::camera::Camera { fit, camera_offset, .. } = self.cameras.of(&game);
            self.session = Some(CameraSession {
                game,
                _trackers: Self::subscribe(&run, cx),
                run,
                fit,
                fitting: Fitting::default(),
                camera_offset,
                orbit: Orbit::new(camera_offset.is_some()),
                menu: Menu::default(),
                search: None,
            });
        }
        let Some(session) = &self.session else { return };
        let fitted = session.fit.is_some() && session.run.trainer_tracker().is_none();
        if fitted != session.run.fitted.is_some() {
            return self.runs.update(cx, |runs, cx| runs.set_fitted(fitted, cx));
        }
        let wanted = session.wanted(cx);
        match self.status() {
            None if wanted && !self.unavailable && session.playing(cx) => self.start(false, cx),
            // A found camera is cheap to follow and a later map needs it at once.
            Some(Status::Found) => {}
            Some(_) if !wanted || session.needs_player(cx).is_some_and(Tracker::lost) => self.stop(cx),
            _ => {}
        }
    }

    fn subscribe(run: &MapRun, cx: &mut Context<Self>) -> Vec<Subscription> {
        let mut trackers: Vec<_> = run
            .trackers()
            .map(|tracker| {
                cx.observe(tracker, |camera, _, cx| {
                    camera.sync_activation(cx);
                    cx.notify();
                })
            })
            .collect();
        if let Some(tracker) = run.trainer_tracker() {
            trackers.push(cx.subscribe(tracker, |camera, _, &TrainerFix(place), cx| camera.fit_position(place, cx)));
        }
        trackers
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        let Some(search) = session.search.take() else { return };
        session.menu.add(None);
        cx.emit(MenuChanged);
        if search.look_around {
            self.notes.update(cx, |notes, cx| notes.world_left(cx));
        }
        self.in_game.update(cx, |in_game, _| in_game.close_world());
        self.clear_trackers(cx);
        cx.notify();
    }

    fn start(&mut self, now: bool, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        let paths = self.cameras.of(&session.game).paths;
        let mut sights = match self.in_game.update(cx, |in_game, cx| in_game.open_world(&paths, now, cx)) {
            Ok(sights) => sights,
            Err(failure) => {
                self.unavailable = true;
                log::warn!("the game's camera is not looked for: {failure}");
                return cx.notify();
            }
        };
        log::debug!("the game's camera is looked for, by {} ways known", paths.len());
        let events = cx.spawn(async move |camera, cx| {
            while let Some(sight) = sights.next().await {
                if camera.update(cx, |camera, cx| camera.on_sight(sight, cx)).is_err() {
                    return;
                }
            }
            camera
                .update(cx, |camera, cx| {
                    camera.unavailable = true;
                    camera.stop(cx);
                })
                .ok();
        });
        let tracking = cx.spawn(async move |camera, cx| {
            while camera.update(cx, |camera, cx| camera.track(cx)).is_ok() {
                cx.background_executor().timer(Menu::INTERVAL).await;
            }
        });
        session.search = Some(Search { status: Status::Searching, look_around: false, missed: 0, _events: events, _tracking: tracking });
        cx.emit(WorldOpened);
        cx.notify();
    }

    fn on_sight(&mut self, sight: Sight, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        let awaited = session.awaited(cx);
        let Some(search) = &mut session.search else { return };
        log::debug!("the game's camera: {sight:?}");
        match sight {
            Sight::Turn => {
                search.look_around = true;
                self.notes.update(cx, |notes, cx| notes.look_around(cx));
            }
            Sight::Found => {
                search.status = Status::Found;
                if std::mem::take(&mut search.look_around) || awaited {
                    self.notes.update(cx, |notes, cx| notes.world_found(cx));
                }
            }
            Sight::Lost => {
                search.status = Status::Searching;
                self.clear_trackers(cx);
                self.sync_activation(cx);
            }
            Sight::Unfound => {
                (search.status, search.look_around) = (Status::NotFound, false);
                self.notes.update(cx, |notes, cx| notes.world_unfound(cx));
            }
            Sight::Paths(paths) => self.cameras.edit(&session.game, |camera| camera.paths = paths),
        }
        cx.notify();
    }

    fn watch_menu(&mut self, seen: Option<&Projection>, cx: &mut Context<Self>) {
        let hides = self.settings.read(cx).prefs().world.hide_in_menus;
        let ours = !self.layer.read(cx).game_has_mouse();
        let Some(CameraSession { menu, .. }) = &mut self.session else { return };
        let was = menu.open();
        let now = match (foreground::cursor().filter(|_| hides && !ours), seen) {
            (None, _) if hides && ours => menu.pause(),
            (None, _) => menu.add(None),
            (Some(Cursor { shown, .. }), None) => menu.without_camera(shown),
            (Some(Cursor { x, shown }), Some(&Projection { camera, focal, .. })) => {
                menu.add(Some(Seen { camera, focal, cursor: x, shown }))
            }
        };
        if now != was {
            cx.emit(MenuChanged);
        }
    }

    fn track(&mut self, cx: &mut Context<Self>) {
        let seen = self.in_game.read(cx).scene().and_then(|scene| scene.project(&[], None));
        self.watch_menu(seen.as_ref(), cx);
        let Some(session) = &mut self.session else { return };
        let Some(search) = &mut session.search else { return };
        let Some(Projection { camera, .. }) = seen else {
            // Bridge torn frames, but don't keep showing a frozen position until the SDK starts a new search.
            search.missed = search.missed.saturating_add(1);
            if search.missed == 5 {
                self.clear_trackers(cx);
            }
            return;
        };
        search.missed = 0;
        if let Some(offset) =
            session.orbit.add(camera).filter(|offset| session.camera_offset.is_none_or(|old| !old.near(*offset, OFFSET_TOLERANCE)))
        {
            log::info!("the player is from the camera, in metres: {offset:?}");
            session.camera_offset = Some(offset);
            self.cameras.edit(&session.game, |camera| camera.camera_offset = Some(offset));
        }
        let profile = self.trainers.read(cx).game_profile(&session.game);
        let prefer = profile.prefer_trainer;
        let picked = profile.behind.map(|behind| Hang { behind: behind.into(), aside: 0. });
        let Hang { behind, aside } = picked.or(session.camera_offset).unwrap_or_default();
        let camera = camera.ahead(behind, aside);
        session.run.eye.update(cx, |eye, cx| eye.saw(Some(camera), false, cx));
        if let Some(tracker) = session.run.location_tracker() {
            let view = session.fit.map(|fit| fit.view(camera));
            tracker.update(cx, |tracker, cx| tracker.saw(view, prefer, cx));
        }
    }

    fn clear_trackers(&self, cx: &mut App) {
        let Some(session) = &self.session else { return };
        for tracker in session.run.trackers() {
            tracker.update(cx, |tracker, cx| tracker.saw(None, false, cx));
        }
    }

    fn fit_position(&mut self, place: [f64; 3], cx: &mut Context<Self>) {
        let Some(session) = self.session.as_mut().filter(|session| session.fit.is_none()) else { return };
        let Some(camera) = self.in_game.read(cx).scene().and_then(|scene| scene.camera()) else { return };
        let Some(fit) = session.fitting.learn(place, camera) else { return };
        log::info!("the camera at {:?}, the player at {place:?}: {fit:?}", camera.at);
        session.fit = Some(fit);
        self.cameras.edit(&session.game, |camera| camera.fit = Some(fit));
    }
}
