//! The overlay's layout over the game: the game's title at the top left, its run's button at the top right,
//! the docks' toggles between them, the docks with the slices' views in them, the settings' cog at the bottom right.

mod gear;
mod live;
mod minimap;
mod mods;
mod nearby;
mod pins;
mod toasts;
mod track;

use client::{bindings::Global, library::Game, storage::Paths};
use gpui_kit::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, Hsla, IntoElement, KeyBinding, Render, StyleRefinement, Window, actions,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Dialogs, Press, separator, toolbar},
};

use gear::Gear;
use mods::Mods;

use super::{
    Layer, Pressed,
    docks::{self, Docked, Docks, Tweaks},
    glance::Glance,
    in_game::InGame,
    layout::{DOCKS, EDGE, GAP, MAP, MAP_DOCK, MINIMAP, MODS, MODS_DOCK, NEARBY, SESSION, TOASTS, TOASTS_DOCK, TOP, TRACKING},
    notes::Notes,
    toast::NearbyToast,
    track::TrackStrip,
    warning::{Closed, Warning, chip},
};
use crate::{
    cheats::{CheatList, EditorClosed},
    hotkeys::{Hotkeys, hotkeys_scope},
    library::{GamePicker, Library, LibraryEvent, vacant},
    map::{MapView, Maps, MapsEvent, Minimap, Spot},
    run::{Ask, AskClosed, RunEvent, Runs, run_button, session_panel},
    settings::Settings,
    trainer::{Trainers, title},
    ui::{assets::Icon, key, redraw_on, text::t},
};

actions!(hud, [LeaveOverlay, FindMod]);

const CONTEXT: &str = "hud";
// A zoom hotkey's step, in map levels: the span is seven, so a dozen presses cross it.
const ZOOM_STEP: f64 = 0.5;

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
    focus: FocusHandle,
}

impl EventEmitter<Entered> for Hud {}

impl Hud {
    #[expect(clippy::too_many_arguments, reason = "the slices the overlay draws")]
    pub fn new(
        layer: Entity<Layer>,
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        runs: Entity<Runs>,
        ask: Entity<Ask>,
        hotkeys: Entity<Hotkeys>,
        maps: Entity<Maps>,
        map: Entity<MapView>,
        cheat_list: Entity<CheatList>,
        picker: Entity<GamePicker>,
        in_game: Entity<InGame>,
        settings: &Entity<Settings>,
        paths: &Paths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let docks = cx.new(|_| Docks::load(paths, &DOCKS));
        let live_map = maps.read(cx).live_map().clone();
        let notes = cx.new(|cx| Notes::new(&layer, &docks, &TOASTS_DOCK, &maps, settings, cx));
        let glance = cx.new(|cx| Glance::new(&layer, in_game.clone(), docks.clone(), maps.clone(), notes, settings, cx));
        let minimap = cx.new(|cx| Minimap::new(live_map.clone(), cx));
        let nearby = cx.new(|cx| NearbyToast::new(maps.clone(), layer.clone(), true, cx));
        let track = cx.new(|cx| TrackStrip::new(maps.clone(), layer.clone(), true, cx));
        let warning = cx.new(|_| Warning::new(settings.clone()));
        let gear = Gear::new(&hotkeys, cx);
        let tweaks = [
            (MODS, mods::tweaks(settings)),
            (MINIMAP, minimap::tweaks(&hotkeys, live_map.clone(), cx)),
            (NEARBY, nearby::tweaks(&hotkeys, settings, cx)),
            (TRACKING, track::tweaks(&hotkeys, cx)),
            (TOASTS, toasts::tweaks(settings)),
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
            settings: settings.clone(),
            minimap,
            nearby,
            track,
            _glance: glance,
            in_game,
            warning,
            gear,
            tweaks,
            on_map: None,
            over: false,
            focus: cx.focus_handle(),
        };
        hud.watch(&picker, window, cx);
        hud.dock_minimap(cx);
        hud.tell_nearby(cx);
        hud
    }

    fn watch(&self, picker: &Entity<GamePicker>, window: &mut Window, cx: &mut Context<Self>) {
        redraw_on(&[&self.trainers, &self.runs, &self.hotkeys, &self.cheat_list], cx);
        // The focus must not stay in a gone dialog or editor.
        cx.subscribe_in(&self.warning, window, |hud, _, _: &Closed, window, cx| hud.refocus(window, cx)).detach();
        cx.subscribe_in(&self.ask, window, |hud, _, _: &AskClosed, window, cx| hud.refocus(window, cx)).detach();
        cx.subscribe_in(&self.cheat_list, window, |hud, _, _: &EditorClosed, window, cx| hud.refocus(window, cx)).detach();
        cx.observe(&self.settings, |hud, _, cx| {
            hud.tell_nearby(cx);
            hud.tell_mods(cx);
        })
        .detach();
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
            cx.notify();
        })
        .detach();
        // The map's own: its card opens there.
        cx.subscribe(&self.maps, |hud, _, event: &MapsEvent, cx| {
            if let MapsEvent::PinWithShot = event {
                hud.pin_here(true, cx);
            }
        })
        .detach();
        cx.subscribe_in(&self.layer, window, |hud, _, &Pressed(global), window, cx| match global {
            // The layer runs its own key.
            Global::Overlay => {}
            Global::Minimap => hud.minimap_key(cx),
            Global::ZoomIn => hud.maps.update(cx, |maps, cx| maps.zoom_minimap(ZOOM_STEP, cx)),
            Global::ZoomOut => hud.maps.update(cx, |maps, cx| maps.zoom_minimap(-ZOOM_STEP, cx)),
            Global::PinHere => hud.pin_here(false, cx),
            Global::PinShot => hud.pin_here(true, cx),
            Global::MarkNearby => hud.maps.update(cx, |maps, cx| maps.mark_nearby(cx)),
            Global::ShowNearby => hud.show_nearby(window, cx),
            Global::TeleportNearby => hud.maps.update(cx, |maps, cx| maps.teleport_nearby(cx)),
            Global::TeleportBack => hud.maps.update(cx, |maps, cx| maps.teleport_back(cx)),
            Global::TrackNext => hud.maps.update(cx, |maps, cx| maps.track_next(cx)),
        })
        .detach();
        cx.observe_in(&self.docks, window, |hud, _, window, cx| {
            hud.place_map(window, cx);
            hud.dock_minimap(cx);
            hud.let_go(window, cx);
            cx.notify();
        })
        .detach();
        // Another game's map closes by itself (`MapView`); over a game the dock opens the new game's, whichever
        // of the two hears `Opened` first.
        cx.subscribe_in(&self.library, window, |hud, _, event: &LibraryEvent, window, cx| {
            if matches!(event, LibraryEvent::Opened) && hud.over {
                // The old game's map may have gone with the focus; a dialog open keeps it (`take_focus`, and
                // `place_map` ends with the same), or the map's Escape would leave the overlay with it still up.
                if !hud.docked(cx) {
                    hud.take_focus(window, cx);
                }
                hud.place_map(window, cx);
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

    fn switched(&mut self, over: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.over = over;
        self.map.update(cx, |map, cx| map.set_docked(over, cx));
        self.tell_mods(cx);
        self.let_go(window, cx);
        if !over {
            self.on_map = None;
            self.docks.update(cx, |docks, cx| docks.close_tweaks(cx));
            self.warning.update(cx, |warning, cx| warning.hide(window, cx));
            return self.map.update(cx, |map, cx| map.hide(window, cx));
        }
        // What belongs to the window closes, and the docks show the running game.
        self.cheat_list.update(cx, |list, cx| list.close(window, cx));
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
        } else if !self.cheat_list.update(cx, |list, cx| list.close_top(window, cx)) {
            self.layer.read(cx).leave();
        }
    }

    /// Ctrl+F: the mods' filter, while their dock shows; the MAP dock's own takes it first.
    fn find_mod(&mut self, _: &FindMod, window: &mut Window, cx: &mut Context<Self>) {
        if self.docks.read(cx).is_shown(&MODS_DOCK) {
            self.cheat_list.update(cx, |list, cx| list.find(window, cx));
        }
    }

    fn session(&self, game: &Game, cx: &App) -> Div {
        session_panel(self.runs.read(cx), self.trainers.read(cx), game, false, hotkeys_scope(&self.hotkeys, &game.id, cx), cx)
    }
}

impl Render for Hud {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let game = self.library.read(cx).opened().cloned();
        let game = game.as_deref();
        let (mapped, minimapped) = (self.maps.read(cx).mapped(), self.minimapped(cx));
        let frames = docks::frame(&self.docks, self.contents(game, mapped, minimapped, cx), window, cx);
        div()
            .id("hud")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::leave_overlay))
            .on_action(cx.listener(Self::find_mod))
            .relative()
            .size_full()
            .bg(Hsla { a: 0.4, ..tk.stage.base })
            .child(self.bar(game, mapped, minimapped, cx))
            .children(frames)
            .child(self.gear.view(cx))
            .child(docks::input(&self.docks))
    }
}

impl Hud {
    /// The docks shown that have something to hold now, each with its settings.
    fn contents(&self, game: Option<&Game>, mapped: bool, minimapped: bool, cx: &App) -> Vec<Docked> {
        let tk = tokens(cx);
        let shown = self.docks.read(cx).shown();
        let full = || StyleRefinement::default().size_full();
        shown
            .into_iter()
            .filter_map(|spec| {
                let content = match (spec.id, game) {
                    // Each on its own: a pan of the map or a step of the player redraws one dock, the others replay.
                    (MODS, Some(_)) => self.mods.clone().cached(full()).into_any_element(),
                    (MODS, None) => div().p(tk.u(4.)).child(vacant(self.library.read(cx), cx)).into_any_element(),
                    (MAP, Some(_)) if mapped => self.map.clone().cached(full()).into_any_element(),
                    (MINIMAP, Some(_)) if minimapped && self.maps.read(cx).live_map().read(cx).ready(cx) => {
                        self.minimap.clone().cached(full()).into_any_element()
                    }
                    (MINIMAP, Some(_)) if minimapped => minimap::no_live_map(cx).into_any_element(),
                    (NEARBY, Some(_)) if minimapped => self.nearby.clone().into_any_element(),
                    (TRACKING, Some(_)) if minimapped => self.track.clone().into_any_element(),
                    (SESSION, Some(game)) if game.installed() => div().p(tk.u(4.)).child(self.session(game, cx)).into_any_element(),
                    (TOASTS, _) => {
                        let (choices, left) = (self.settings.read(cx).prefs().toasts, self.docks.read(cx).on_left(spec));
                        toasts::sample(choices, left, self.layer.read(cx), cx).into_any_element()
                    }
                    _ => return None,
                };
                let tweaks = self.tweaks.iter().find(|(id, _)| *id == spec.id).map(|(_, tweaks)| tweaks.clone());
                Some(Docked { spec, content, tweaks })
            })
            .collect()
    }

    /// The bar over the docks: the game's title (with the fullscreen warning's chip), the docks' toggles and CLOSE, the
    /// run's button.
    fn bar(&self, game: Option<&Game>, mapped: bool, minimapped: bool, cx: &App) -> Div {
        let tk = tokens(cx);
        let exclusive = self.layer.read(cx).exclusive();
        let layer = self.layer.clone();
        let close = docks::bar_slot(false, cx)
            .child(docks::bar_button("hud-close", t(cx, key::CLOSE), Icon::Close, cx).on_press(move |_, _, cx| layer.read(cx).leave()));
        let title = game.map(|game| {
            title(self.trainers.read(cx), game, Text::Headline, None, cx)
                .max_w_full()
                .px(tk.u(3.5))
                .py(tk.u(2.))
                .rounded(tk.radius(Radius::Base))
                .bg(tk.color.scrim)
                .border_1()
                .border_color(tk.color.stroke_1)
        });
        let toggles = docks::toggles(&self.docks, cx, |spec| match spec.id {
            MAP => mapped,
            MINIMAP | NEARBY | TRACKING => minimapped,
            _ => true,
        });
        h_flex()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(TOP - GAP))
            .px(px(EDGE))
            .gap(px(GAP))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .gap(tk.u(1.))
                    // With the warning the group is taller than the bar: from the top it still ends above the docks.
                    .when(exclusive, |left| left.self_start())
                    .children(title)
                    .when(exclusive, |left| left.child(chip(cx))),
            )
            .child(toolbar("hud-toolbar", t(cx, key::PAGE_OVERLAY), cx).children(toggles).child(separator(cx)).child(close))
            .child(
                h_flex()
                    .flex_1()
                    .justify_end()
                    .when_some(game, |right, game| right.child(run_button(&self.runs, &self.ask, game, true, cx))),
            )
    }
}
