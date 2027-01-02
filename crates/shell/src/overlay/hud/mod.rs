//! The overlay's layout over the game: the game's title at the top left, its run's button at the top right,
//! the docks' toggles between them, the docks with the slices' views in them, the settings' cog at the bottom right.

mod gear;
mod live;
mod map;
mod minimap;
mod mods;
mod nearby;
mod pins;
mod toasts;
mod track;
mod view;

use std::{rc::Rc, time::Duration};

use client::{bindings::Global, library::GameId, storage::Paths};
use gpui_kit::{App, Context, Entity, EventEmitter, FocusHandle, KeyBinding, Window, actions, prelude::*};
use tweak_ui::{
    Role,
    widgets::{Dialogs, toast},
};

use gear::Gear;
use mods::Mods;

use super::{
    Layer, Pressed,
    camera::GameCamera,
    cards::{keys::KeysBar, nearby::NearbyToast, notes::Notes, track::TrackStrip},
    docks::{Docks, Tweaks},
    glance::Glance,
    in_game::InGame,
    layout::{DOCKS, MAP_DOCK, MINIMAP, MODS, MODS_DOCK, NEARBY, TOASTS, TOASTS_DOCK, TRACKING},
    warning::{Closed, Warning},
    world::WorldPins,
};
use crate::{
    cheats::{CheatList, EditorClosed},
    hotkeys::Hotkeys,
    library::{GamePicker, Library, LibraryEvent},
    map::{MapView, Maps, MapsEvent, Minimap, PinSlots, Spot},
    run::{Ask, AskClosed, RunEvent, Runs},
    settings::Settings,
    trainer::Trainers,
    ui::{key, redraw_on, say, text::t},
};

actions!(hud, [LeaveOverlay, FindMod]);

const CONTEXT: &str = "hud";
// A zoom hotkey's step, in map levels: the span is seven, so a dozen presses cross it.
const ZOOM_STEP: f64 = 0.5;
const NOTE_SHOWS: Duration = Duration::from_secs(15);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", LeaveOverlay, Some(CONTEXT)), KeyBinding::new("ctrl-f", FindMod, Some(CONTEXT))]);
}

/// Gives the focus to the open dialog, if any: it is modal, and its Escape needs it. Whether one is open.
fn refocus_dialog(window: &mut Window, cx: &mut App) -> bool {
    let Some(dialogs) = Dialogs::of(window, cx).filter(|dialogs| dialogs.any_open(cx)) else { return false };
    dialogs.refocus(window, cx);
    true
}

/// The window went over a game: what belongs to the window closes.
pub struct Entered;

/// The slices the overlay draws.
pub struct Slices {
    pub layer: Entity<Layer>,
    pub library: Entity<Library>,
    pub trainers: Entity<Trainers>,
    pub runs: Entity<Runs>,
    pub ask: Entity<Ask>,
    pub hotkeys: Entity<Hotkeys>,
    pub maps: Entity<Maps>,
    pub map: Entity<MapView>,
    pub cheat_list: Entity<CheatList>,
    pub in_game: Entity<InGame>,
    pub settings: Entity<Settings>,
}

/// The overlay's view, drawn in place of the page while over a game.
pub struct Hud {
    layer: Entity<Layer>,
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    ask: Entity<Ask>,
    hotkeys: Entity<Hotkeys>,
    maps: Entity<Maps>,
    map: Entity<MapView>,
    cheat_list: Entity<CheatList>,
    mods: Entity<Mods>,
    docks: Entity<Docks>,
    settings: Entity<Settings>,
    minimap: Entity<Minimap>,
    nearby: Entity<NearbyToast>,
    track: Entity<TrackStrip>,
    keys: Entity<KeysBar>,
    world: Entity<WorldPins>,
    // The HUD window over the game while Impulse is behind it.
    _glance: Entity<Glance>,
    // PIN HERE's shots hide its layers.
    in_game: Entity<InGame>,
    warning: Entity<Warning>,
    gear: Gear,
    // The docks' settings, by dock id.
    tweaks: [(&'static str, Tweaks); 5],
    // SHOW ON MAP's pin, until the map shows it in its dock.
    on_map: Option<Spot>,
    over: bool,
    peeking: bool,
    focus: FocusHandle,
}

impl EventEmitter<Entered> for Hud {}

impl Hud {
    pub fn new(slices: Slices, picker: &Entity<GamePicker>, paths: &Paths, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Slices { layer, library, trainers, runs, ask, hotkeys, maps, map, cheat_list, in_game, settings } = slices;
        let docks = cx.new(|_| Docks::load(paths, &DOCKS));
        let live_map = maps.read(cx).live_map().clone();
        let notes = cx.new(|cx| Notes::new(&layer, &docks, &TOASTS_DOCK, &maps, &runs, &settings, cx));
        let game_camera = cx.new(|cx| GameCamera::new(&layer, (&runs, &trainers), &notes, paths, cx));
        let world = cx.new(|cx| WorldPins::new(&layer, &maps, (&runs, &trainers), &settings, &game_camera, &notes, cx));
        let glance = cx.new(|cx| Glance::new(&layer, docks.clone(), maps.clone(), notes, &world, &settings, cx));
        let minimap = cx.new(|cx| Minimap::new(live_map.clone(), cx));
        let nearby = cx.new(|cx| NearbyToast::new(maps.clone(), layer.clone(), true, cx));
        let track = cx.new(|cx| TrackStrip::new(maps.clone(), layer.clone(), true, cx));
        let keys = cx.new(|cx| KeysBar::new(world.clone(), true, cx));
        let warning = cx.new(|_| Warning::new(settings.clone()));
        let gear = Gear::new(&hotkeys, cx);
        let look = cx.new(|cx| map::Look::new(layer.clone(), &game_camera, &settings, cx)).into();
        let camera = cx.new(|cx| map::Camera::new(game_camera, &library, &runs, &trainers, &settings, cx));
        let sign = cx.new(|cx| map::Sign::new(camera.clone(), cx)).into();
        let works = in_game.clone();
        let works = Rc::new(move |game: Option<&GameId>, cx: &App| works.read(cx).works(game, cx));
        map.update(cx, |map, cx| map.set_slots(PinSlots { look, camera: camera.into(), works }, sign, cx));
        let tweaks = [
            (MODS, mods::tweaks(&settings)),
            (MINIMAP, minimap::tweaks(&hotkeys, live_map.clone(), cx)),
            (NEARBY, nearby::tweaks(&hotkeys, &settings, cx)),
            (TRACKING, track::tweaks(&hotkeys, cx)),
            (TOASTS, toasts::tweaks(&settings)),
        ];
        let mods = cx.new(|_| Mods { list: cheat_list.clone(), library: library.clone(), runs: runs.clone() });
        let hud = Self {
            layer,
            library,
            trainers,
            runs,
            ask,
            hotkeys,
            maps,
            map,
            mods,
            cheat_list,
            docks,
            settings,
            minimap,
            nearby,
            track,
            keys,
            world,
            _glance: glance,
            in_game,
            warning,
            gear,
            tweaks,
            on_map: None,
            over: false,
            peeking: false,
            focus: cx.focus_handle(),
        };
        hud.watch(picker, window, cx);
        hud.dock_minimap(cx);
        hud.tell_nearby(cx);
        hud
    }

    fn watch(&self, picker: &Entity<GamePicker>, window: &mut Window, cx: &mut Context<Self>) {
        redraw_on(&[&self.trainers, &self.runs, &self.hotkeys, &self.cheat_list, &self.map], cx);
        // A dock can disappear with focus. Let the root handle the loss first.
        cx.on_focus_lost(window, |_, window, cx| cx.defer_in(window, |hud, window, cx| hud.refocus(window, cx))).detach();
        cx.subscribe_in(&self.warning, window, |hud, _, _: &Closed, window, cx| hud.refocus(window, cx)).detach();
        cx.subscribe_in(&self.ask, window, |hud, _, _: &AskClosed, window, cx| hud.refocus(window, cx)).detach();
        cx.subscribe_in(&self.cheat_list, window, |hud, _, _: &EditorClosed, window, cx| hud.refocus(window, cx)).detach();
        cx.observe(&self.settings, |hud, _, cx| hud.tell_nearby(cx)).detach();
        cx.observe_in(&self.library, window, |hud, _, window, cx| {
            hud.let_go(window, cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&self.runs, |hud, _, event: &RunEvent, cx| {
            if hud.over && matches!(event, RunEvent::Stopping | RunEvent::Ended) {
                hud.show_live_mods(cx);
            }
        })
        .detach();
        cx.observe_in(&self.layer, window, |hud, layer, window, cx| {
            let over = layer.read(cx).is_over();
            if over != hud.over {
                hud.switched(over, window, cx);
            }
            let peeking = layer.read(cx).peeking();
            if peeking != hud.peeking {
                hud.peeking = peeking;
                // What had it is gone, either way.
                hud.refocus(window, cx);
                if hud.over && hud.docked(cx) && !peeking {
                    hud.map.update(cx, |map, cx| map.take_focus(window, cx));
                    refocus_dialog(window, cx);
                }
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&self.maps, window, |hud, _, event: &MapsEvent, window, cx| match event {
            // The map's own: its card opens there.
            MapsEvent::PinWithShot => hud.pin_here(true, cx),
            MapsEvent::ShowOnMap(spot) => hud.show_on_map(spot.clone(), window, cx),
            _ => {}
        })
        .detach();
        cx.subscribe_in(&self.layer, window, |hud, _, &Pressed(global), window, cx| hud.pressed(global, window, cx)).detach();
        cx.observe_in(&self.docks, window, |hud, _, window, cx| {
            hud.place_map(window, cx);
            hud.dock_minimap(cx);
            hud.let_go(window, cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&self.library, window, |hud, _, event: &LibraryEvent, window, cx| {
            if matches!(event, LibraryEvent::Opened) && hud.over {
                hud.game_opened(window, cx);
            }
        })
        .detach();
        cx.observe_in(&self.maps, window, |hud, _, window, cx| hud.place_map(window, cx)).detach();
        let live_map = self.maps.read(cx).live_map().clone();
        cx.observe_in(&live_map, window, |hud, _, window, cx| hud.let_go(window, cx)).detach();
        // Nor in the gone picker; open, its filter keeps the focus it was given.
        cx.observe_in(picker, window, |hud, picker, window, cx| {
            if hud.over && !picker.read(cx).is_open(cx) {
                hud.take_focus(window, cx);
            }
        })
        .detach();
    }

    fn pressed(&mut self, global: Global, window: &mut Window, cx: &mut Context<Self>) {
        match global {
            Global::Minimap => self.minimap_key(cx),
            Global::ZoomIn => self.maps.update(cx, |maps, cx| maps.zoom_minimap(ZOOM_STEP, cx)),
            Global::ZoomOut => self.maps.update(cx, |maps, cx| maps.zoom_minimap(-ZOOM_STEP, cx)),
            Global::Pins => self.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.world.on = !prefs.world.on, cx)),
            Global::PinHere | Global::PinShot => self.pin_here(global == Global::PinShot, cx),
            Global::MarkNearby => self.maps.update(cx, |maps, cx| maps.mark_nearby(cx)),
            // Taken now, as the toast may go before the map opens.
            Global::ShowNearby => {
                if let Some(spot) = self.maps.read(cx).nearby_spot(cx) {
                    self.show_on_map(spot, window, cx);
                }
            }
            Global::TeleportNearby => self.maps.update(cx, |maps, cx| maps.teleport_nearby(cx)),
            Global::TeleportBack => self.maps.update(cx, |maps, cx| maps.teleport_back(cx)),
            Global::TrackNext => self.maps.update(cx, |maps, cx| maps.track_next(cx)),
            _ => self.world.update(cx, |pins, cx| pins.press(global, cx)),
        }
    }

    /// Another game's map closes by itself (`MapView`); over a game the dock opens the new game's, whichever of the two
    /// hears `Opened` first.
    fn game_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The old game's map may have gone with the focus; a dialog open keeps it (`take_focus`, and `place_map` ends with
        // the same), or the map's Escape would leave the overlay with it still up.
        if !self.docked(cx) {
            self.take_focus(window, cx);
        }
        self.place_map(window, cx);
    }

    fn switched(&mut self, over: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.over = over;
        self.map.update(cx, |map, cx| map.set_docked(over, window, cx));
        self.tell_mods(cx);
        self.let_go(window, cx);
        if !over {
            self.on_map = None;
            self.docks.update(cx, |docks, cx| docks.close_tweaks(cx));
            self.warning.update(cx, |warning, cx| warning.hide(window, cx));
            return self.map.update(cx, |map, cx| map.hide(window, cx));
        }
        // What belongs to the window closes, and the docks show the running game.
        self.cheat_list.update(cx, |list, cx| list.close(cx));
        self.hotkeys.update(cx, |hotkeys, cx| hotkeys.cancel(cx));
        cx.emit(Entered);
        let live = self.runs.read(cx).live_game().filter(|&live| self.library.read(cx).open_id() != Some(live)).cloned();
        match live {
            // Its `Opened` places the map.
            Some(live) => self.library.update(cx, |library, cx| library.open(live, cx)),
            None => self.place_map(window, cx),
        }
        self.show_live_mods(cx);
        // An open map keeps the focus: its Escape closes its own things first, then leaves.
        if !self.maps.read(cx).is_open(cx) {
            self.take_focus(window, cx);
        }
        if self.in_game.update(cx, |in_game, _| in_game.take_other_gpu()) {
            let note = toast(t(cx, key::OVERLAY_UNAVAILABLE)).description(t(cx, key::OVERLAY_OTHER_GPU));
            say(note.role(Role::Warning).timeout(NOTE_SHOWS), window, cx);
        }
        // Last: the question takes the focus from the above.
        if self.layer.read(cx).exclusive() {
            self.warning.update(cx, |warning, cx| warning.entered(window, cx));
        }
    }

    /// Over a game, the map is open while its dock shows and the game has one. Out of the overlay the open map
    /// is the page's modal.
    fn place_map(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.over {
            return;
        }
        match (self.docked(cx), self.maps.read(cx).is_open(cx)) {
            (true, false) => self.map.update(cx, |map, cx| map.show(window, cx)),
            (false, true) => {
                self.map.update(cx, |map, cx| map.hide(window, cx));
                // The focus must not stay in the gone map, or Escape would reach nothing.
                self.take_focus(window, cx);
            }
            _ => {}
        }
        self.open_on_map(cx);
        refocus_dialog(window, cx);
    }

    /// Over the game, the focus back from what closed: left in it, Escape would reach nothing.
    fn refocus(&self, window: &mut Window, cx: &mut App) {
        if self.over {
            self.take_focus(window, cx);
        }
    }

    /// The overlay's keys need the focus, unless a dialog is open: it keeps it, or its Escape would reach nothing.
    fn take_focus(&self, window: &mut Window, cx: &mut App) {
        if !refocus_dialog(window, cx) {
            self.focus.focus(window, cx);
        }
    }

    fn docked(&self, cx: &App) -> bool {
        self.docks.read(cx).is_shown(&MAP_DOCK) && self.maps.read(cx).mapped()
    }

    fn leave_overlay(&mut self, _: &LeaveOverlay, window: &mut Window, cx: &mut Context<Self>) {
        // An open dialog or menu closes first; the warning even when a late `Opened` took the focus from it.
        if self.warning.update(cx, |warning, cx| warning.hide(window, cx)) {
            self.take_focus(window, cx);
        } else if self.peeking {
            self.layer.update(cx, |layer, cx| layer.peek(false, cx));
        } else if !self.cheat_list.update(cx, |list, cx| list.close_top(cx)) {
            self.layer.read(cx).leave();
        }
    }

    /// Ctrl+F: the mods' filter, while their dock shows; the MAP dock's own takes it first.
    fn find_mod(&mut self, _: &FindMod, window: &mut Window, cx: &mut Context<Self>) {
        if self.docks.read(cx).is_shown(&MODS_DOCK) && !self.peeking {
            self.cheat_list.update(cx, |list, cx| list.find(window, cx));
        }
    }
}
