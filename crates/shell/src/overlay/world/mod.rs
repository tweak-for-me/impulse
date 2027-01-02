//! The live map selects pins. The app projects them for interaction; the game anchors them every frame.

mod coordinates;
mod drawing;
mod interaction;

use std::time::Duration;

use client::{
    bindings::Global,
    camera::{Menu, Seen},
    map::{Place, world::Help},
};
use foreground::Cursor;
use gpui_kit::{App, Context, Entity, Task};
use model::{CanvasEvent, Frame, Map, Projection};

use super::{
    Layer, LetGo, Playing,
    camera::{GameCamera, WorldOpened},
    cards::notes::Notes,
    in_game::{InGame, InGameEvent, WHEEL_LAYER},
};
use crate::{
    map::{LiveMap, Maps},
    run::{GameEvent, Lease, Runs, Tracker},
    settings::Settings,
    trainer::Trainers,
    ui::key,
};
use coordinates::Coordinates;
use drawing::Painter;
pub(super) use interaction::Hints;
use interaction::{Display, Interaction, Wheel, aim};

const WM_MOUSEMOVE: u32 = 0x200;
const DRAW_EVERY: u32 = 5;
const DRAW_INTERVAL: Duration = Menu::INTERVAL.saturating_mul(DRAW_EVERY);

pub(super) struct WorldPins {
    game: WorldContext,
    drawing: Option<Drawing>,
    interaction: Interaction,
    menu: Menu,
    redraw: bool,
}

struct WorldContext {
    in_game: Entity<InGame>,
    layer: Entity<Layer>,
    maps: Entity<Maps>,
    live: Entity<LiveMap>,
    runs: Entity<Runs>,
    trainers: Entity<Trainers>,
    settings: Entity<Settings>,
    camera: Entity<GameCamera>,
    notes: Entity<Notes>,
}

struct Drawing {
    // An own map starts without a frame until the camera finds the player.
    frame: Option<Frame>,
    tracker: Entity<Tracker>,
    painter: Option<Painter>,
    expanded_pin: Option<Place>,
    _leases: [Lease; 2],
    _ticks: Task<()>,
}

fn crosshair((width, height): (u32, u32)) -> [u32; 2] {
    [width / 2, height / 2]
}

impl WorldContext {
    fn coordinates<'a>(&self, map: &'a Map, cx: &App) -> Option<Coordinates<'a>> {
        Coordinates::resolve(map.frame.as_ref()?, map.places, self.camera.read(cx).fit())
    }

    /// Where PIN THERE aims: a character may cover the crosshair.
    fn ring(&self, frame: (u32, u32), cx: &App) -> Option<[u32; 2]> {
        let above = u32::from(self.trainers.read(cx).game_profile(self.runs.read(cx).live_game()?).aim.unwrap_or(0));
        let [x, y] = crosshair(frame);
        Some([x, y.saturating_sub(frame.1 * above / 100)])
    }

    fn uses_wheel(&self, cx: &App) -> bool {
        let in_game = self.in_game.read(cx);
        self.settings.read(cx).prefs().world.help == Help::Wheel
            && self.layer.read(cx).key(Global::PinWheel).is_some()
            && in_game.size().is_some()
            && !in_game.world_over()
    }
}

impl WorldPins {
    pub fn new(
        layer: &Entity<Layer>,
        maps: &Entity<Maps>,
        (runs, trainers): (&Entity<Runs>, &Entity<Trainers>),
        settings: &Entity<Settings>,
        camera: &Entity<GameCamera>,
        notes: &Entity<Notes>,
        cx: &mut Context<Self>,
    ) -> Self {
        let in_game = layer.read(cx).in_game.clone();
        let live = maps.read(cx).live_map().clone();
        cx.subscribe(&in_game, |pins, _, event: &InGameEvent, cx| match event {
            InGameEvent::Canvas(CanvasEvent::Input { layer: WHEEL_LAYER, message: WM_MOUSEMOVE, lparam, .. }) => {
                if pins.interaction.turn_wheel([*lparam as i16, (*lparam >> 16) as i16]) {
                    cx.notify();
                }
            }
            InGameEvent::Canvas(CanvasEvent::Input { .. }) => (),
            _ => pins.sync_activation(cx),
        })
        .detach();
        cx.subscribe(camera, |pins, _, _: &WorldOpened, cx| {
            if let Some(drawing) = &mut pins.drawing {
                drawing.painter = None;
            }
            pins.reset(cx);
        })
        .detach();
        cx.subscribe(runs, |pins, _, _: &GameEvent, cx| pins.sync_activation(cx)).detach();
        cx.observe(&live, |pins, _, cx| pins.sync_activation(cx)).detach();
        cx.observe(settings, |pins, _, cx| {
            pins.sync_activation(cx);
            if pins.drawing.is_some() {
                pins.tick(true, cx);
            }
        })
        .detach();
        cx.subscribe(layer, |pins, _, playing: &Playing, cx| {
            if !matches!(playing, Playing::Front(_)) {
                pins.cancel(cx);
                pins.show(false, cx);
            }
        })
        .detach();
        cx.subscribe(layer, |pins, _, &LetGo { acts }, cx| pins.release_wheel(acts, cx)).detach();
        cx.observe(layer, |pins, _, cx| pins.show(false, cx)).detach();
        cx.subscribe(layer, |pins, _, _: &model::Modifiers, cx| {
            if pins.hints().is_some() {
                pins.show(false, cx);
            }
        })
        .detach();
        let game = WorldContext {
            in_game,
            layer: layer.clone(),
            maps: maps.clone(),
            live,
            runs: runs.clone(),
            trainers: trainers.clone(),
            settings: settings.clone(),
            camera: camera.clone(),
            notes: notes.clone(),
        };
        Self { game, drawing: None, interaction: Interaction::default(), menu: Menu::default(), redraw: false }
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.cancel(cx);
        self.publish(Display::Unavailable, cx);
        if let Some(scene) = self.game.in_game.read(cx).scene() {
            scene.clear();
        }
        cx.notify();
    }

    fn sync_activation(&mut self, cx: &mut Context<Self>) {
        let game = &self.game;
        if game.runs.read(cx).live_game().is_none() {
            self.menu = Menu::default();
        }
        let on = game.settings.read(cx).prefs().world.on && game.in_game.read(cx).opens_world(cx);
        game.maps.update(cx, |maps, cx| maps.set_standing(on, cx));
        let wanted = game.live.read(cx).placing(cx).filter(|_| on);
        if self.drawing.as_ref().map(|d| (d.frame.as_ref(), &d.tracker)) == wanted {
            return;
        }
        let wanted = wanted.map(|(frame, tracker)| (frame.cloned(), tracker.clone()));
        self.reset(cx);
        self.menu.add(None);
        self.drawing = wanted.and_then(|(frame, tracker)| self.open(frame, tracker, cx));
    }

    fn open(&self, frame: Option<Frame>, tracker: Entity<Tracker>, cx: &mut Context<Self>) -> Option<Drawing> {
        let eye = self.game.runs.read(cx).live_run()?.1.eye;
        let leases = [
            tracker.update(cx, |tracker, cx| tracker.lease(DRAW_INTERVAL, frame.as_ref(), true, cx)),
            eye.update(cx, |eye, cx| eye.lease(DRAW_INTERVAL, None, true, cx)),
        ];
        let ticks = cx.spawn(async move |pins, cx| {
            for time in (0..DRAW_EVERY).cycle() {
                if pins.update(cx, |pins, cx| pins.tick(time == 0, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(Menu::INTERVAL).await;
            }
        });
        Some(Drawing { frame, tracker, painter: None, expanded_pin: None, _leases: leases, _ticks: ticks })
    }

    fn tick(&mut self, due: bool, cx: &mut Context<Self>) {
        let layer = self.game.layer.read(cx);
        let watch =
            self.game.settings.read(cx).prefs().world.hide_in_menus && self.interaction.idle() && layer.in_front() && !layer.is_over();
        let hidden = self.menu.open();
        if !watch {
            self.menu.add(None);
        }
        if (due || self.redraw || hidden) && !self.menu.open() {
            self.show(watch, cx);
        } else if watch && self.sample_menu(cx) != hidden {
            if let Some(scene) = self.game.in_game.read(cx).scene().filter(|_| !hidden) {
                scene.clear();
            }
            // A menu-only sample has no projected pins. Draw on the next tick, not a second sample.
            self.redraw = hidden;
            self.publish(Display::Hidden, cx);
        }
    }

    fn sample_menu(&mut self, cx: &App) -> bool {
        let projection = self.game.in_game.read(cx).scene().and_then(|scene| scene.project(&[], None));
        watch_menu(&mut self.menu, projection.as_ref())
    }

    fn show(&mut self, watch: bool, cx: &mut Context<Self>) {
        if !self.game.camera.read(cx).found() || self.game.layer.read(cx).is_over() {
            self.cancel(cx);
        }
        let game = &self.game;
        let mut sampled = false;
        let display = match &mut self.drawing {
            None => Display::Unavailable,
            Some(_) if self.menu.open() => Display::Hidden,
            Some(drawing) => {
                let hide = |projection: Option<&Projection>| {
                    sampled = true;
                    watch && watch_menu(&mut self.menu, projection)
                };
                drawing.show(game, &self.interaction, hide, cx)
            }
        };
        if matches!(display, Display::Unavailable)
            && let Some(scene) = game.in_game.read(cx).scene()
        {
            scene.clear();
        }
        // The menu clock also ticks through a veil, a fresh atlas or a missing player.
        if watch && !sampled {
            self.sample_menu(cx);
        }
        let held = self.wheel().is_some();
        self.publish(display, cx);
        self.redraw = held && self.wheel().is_none();
    }

    pub(super) fn press(&mut self, action: Global, cx: &mut Context<Self>) {
        let game = &self.game;
        match action {
            Global::PinThere if self.interaction.aiming() => self.interaction.end_aim(),
            Global::PinThere => {
                if game.layer.read(cx).is_over() || self.wheel().is_some() {
                    return;
                }
                if !game.settings.read(cx).prefs().world.on {
                    return game.notes.update(cx, |notes, cx| notes.world_off(cx));
                }
                if game.in_game.read(cx).world_over() {
                    return game.notes.update(cx, |notes, cx| notes.world_nowhere(Some(key::OVERLAY_WORLD_INSIDE), cx));
                }
                let placeable = game.live.read(cx).copy(cx).is_some_and(|map| game.coordinates(map, cx).is_some());
                if self.drawing.is_none() || !game.camera.read(cx).found() || !placeable {
                    return game.notes.update(cx, |notes, cx| notes.world_unfound(cx));
                }
                aim::request(self, false, cx);
            }
            Global::PinPut if self.interaction.aiming() => aim::request(self, true, cx),
            _ if !game.layer.read(cx).in_front() => return,
            _ if self.interaction.draft().is_some() && Global::EDIT.contains(&action) => self.adjust(action, cx),
            _ if self.interaction.draft().is_some() || self.interaction.aiming() => return,
            _ if action == Global::PinWheel || Global::FOCUS.contains(&action) => {
                // The wheel and direct shortcuts must not follow a neighbour between ticks.
                let Some(place) = self.interaction.focused().cloned() else { return };
                self.show(false, cx);
                if self.interaction.focused() != Some(&place) {
                    return;
                }
                return self.act(action, cx);
            }
            _ => return,
        }
        self.show(false, cx);
    }

    fn release_wheel(&mut self, acts: bool, cx: &mut Context<Self>) {
        if self.wheel().is_none() {
            return;
        }
        let pick = if acts && self.game.layer.read(cx).in_front() {
            // Revalidate the held pin and its sectors before releasing the mouse.
            self.show(false, cx);
            self.wheel().and_then(|wheel| wheel.pick)
        } else {
            None
        };
        self.close_wheel(cx);
        if let Some(action) = pick {
            self.act(action, cx);
        } else {
            self.redraw = true;
        }
    }

    fn act(&mut self, action: Global, cx: &mut Context<Self>) {
        self.apply_action(action, cx);
        // Editing needs its keys now. Other changes can use the next camera sample.
        if self.interaction.draft().is_some() {
            self.show(false, cx);
        } else {
            self.redraw = true;
        }
    }

    pub fn aimed(&self, cx: &App) -> Option<[u32; 2]> {
        Some(crosshair(self.game.in_game.read(cx).scene()?.frame()?))
    }

    pub fn wheel(&self) -> Option<&Wheel> {
        self.interaction.wheel()
    }

    pub fn hints(&self) -> Option<&Hints> {
        self.interaction.hints()
    }

    pub fn tells_keys(&self, cx: &App) -> bool {
        let hold = self.game.settings.read(cx).prefs().world.hold;
        self.hints().is_some_and(|hints| {
            let shows = !hints.keys.each.is_empty() && !(hold && hints.keys.wait());
            shows && (hints.moved.is_some() || !self.game.uses_wheel(cx))
        })
    }

    pub fn may_tell_keys(&self, cx: &App) -> bool {
        self.drawing.is_some() && self.game.settings.read(cx).prefs().world.help != Help::Off
    }

    pub fn sample(&self, cx: &App) -> Hints {
        Hints::sample(&self.game, cx)
    }
}

fn watch_menu(menu: &mut Menu, projection: Option<&Projection>) -> bool {
    let Some(Cursor { x, shown }) = foreground::cursor() else { return menu.add(None) };
    let Some(sample) = projection else { return menu.without_camera(shown) };
    menu.add(Some(Seen { camera: sample.camera, focal: sample.focal, cursor: x, shown }))
}
