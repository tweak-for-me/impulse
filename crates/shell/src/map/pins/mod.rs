//! The right sidebar. Only the aiming point and camera offset belong to one game.

mod density;
mod keys;
mod preview;
mod style;

use std::{mem, rc::Rc};

use client::{
    bindings::Global,
    library::GameId,
    map::world::{self, AIMS, BEHIND, BEHIND_WALLS, SIZES},
};
use gpui_kit::{
    AnyView, App, Context, Div, Entity, FocusHandle, Focusable, IntoElement, Render, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Edge, Press, Size, Variant, anchor, bar, button, eyebrow, icon, scroll_area, setting_row, text, tile},
};

use super::{Board, BoardEvent, markers::Images};
use crate::{
    hotkeys::{GlobalCap, GlobalsChanged, Hotkeys, caption, hint},
    settings::Settings,
    trainer::Trainers,
    ui::{
        anchor,
        art::drop_images,
        assets::Icon,
        key, redraw_on,
        text::{digits, t, tf},
        tweaks::{INSET, stops, titled, toggle},
    },
};

pub struct PinControls<'a> {
    /// Pin here and Pin here with a shot, for the map's menu.
    pub caps: [AnyView; 2],
    pub settings: &'a Entity<Settings>,
    pub trainers: &'a Entity<Trainers>,
    pub hotkeys: &'a Entity<Hotkeys>,
}

/// What shows and works in a game besides flat pins.
#[derive(Clone, Copy, Default)]
pub struct Works {
    pub inside: bool,
    pub bodies: bool,
}

type WorksIn = Rc<dyn Fn(Option<&GameId>, &App) -> Works>;

/// What only the overlay knows.
pub struct PinSlots {
    /// The way to see the pins in the game while they are set.
    pub look: AnyView,
    /// Under the settings, always in view: pins stand by it alone.
    pub camera: AnyView,
    pub works: WorksIn,
}

pub struct Pins {
    board: Entity<Board>,
    settings: Entity<Settings>,
    trainers: Entity<Trainers>,
    hotkeys: Entity<Hotkeys>,
    shows: Entity<GlobalCap>,
    caps: [Entity<GlobalCap>; 2],
    wheel: Entity<GlobalCap>,
    slots: Option<PinSlots>,
    /// As last seen: whether pins stand in the game.
    stand: bool,
    focus: FocusHandle,
    images: Images,
    choosing: bool,
}

impl Focusable for Pins {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Pins {
    pub(super) fn capturing(&self, cx: &App) -> bool {
        self.hotkeys.read(cx).capturing().is_some()
    }

    pub(super) fn new(
        board: &Entity<Board>,
        settings: &Entity<Settings>,
        trainers: &Entity<Trainers>,
        hotkeys: &Entity<Hotkeys>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[board, settings, trainers], cx);
        cx.subscribe_in(board, window, |pins, _, event: &BoardEvent, window, _| {
            if matches!(event, BoardEvent::Installed { .. }) {
                drop_images(pins.images.clear(), window);
            }
        })
        .detach();
        cx.subscribe(hotkeys, |_, _, _: &GlobalsChanged, cx| cx.notify()).detach();
        cx.observe_in(settings, window, |pins, settings, window, cx| {
            let on = settings.read(cx).prefs().world.on;
            // What had the focus goes with the other body: the map's keys must still reach it.
            if mem::replace(&mut pins.stand, on) != on {
                if !on {
                    pins.hide(window);
                }
                if pins.focus.contains_focused(window, cx) {
                    pins.focus.focus(window, cx);
                }
            }
        })
        .detach();
        let caps = [Global::PinThere, Global::PinPut].map(|key| GlobalCap::make(key, true, hotkeys, cx));
        Self {
            board: board.clone(),
            settings: settings.clone(),
            trainers: trainers.clone(),
            hotkeys: hotkeys.clone(),
            shows: GlobalCap::make(Global::Pins, true, hotkeys, cx),
            caps,
            wheel: GlobalCap::make(Global::PinWheel, true, hotkeys, cx),
            slots: None,
            stand: settings.read(cx).prefs().world.on,
            focus: cx.focus_handle(),
            images: Images::default(),
            choosing: false,
        }
    }

    pub(super) fn set_slots(&mut self, slots: PinSlots, cx: &mut Context<Self>) {
        self.slots = Some(slots);
        cx.notify();
    }

    pub(super) fn hide(&mut self, window: &mut Window) {
        self.choosing = false;
        drop_images(self.images.clear(), window);
    }

    fn change<T, S: Fn(&mut world::Settings, T) + 'static>(&self, set: S) -> impl Fn(T, &mut App) + use<T, S> {
        let settings = self.settings.clone();
        move |value, cx| settings.update(cx, |settings, cx| settings.edit(|prefs| set(&mut prefs.world, value), cx))
    }

    fn switch(&self, title: Key, help: Option<Key>, on: bool, set: impl Fn(&mut world::Settings, bool) + 'static, cx: &App) -> Div {
        row(title, help, toggle(title.0, t(cx, title), on, self.change(set), cx), cx)
    }

    fn size(&self, now: world::Settings, cx: &App) -> Div {
        let set = self.change(|world, size| world.size = size);
        slider(key::WORLD_SIZE, None, &SIZES, now.size, percent(now.size, cx), set, cx)
    }

    fn walls(&self, now: u8, cx: &App) -> Div {
        let set = self.change(|world, share| world.behind_walls = share);
        slider(key::WORLD_WALLS, Some(key::WORLD_WALLS_HELP), &BEHIND_WALLS, now, percent(now, cx), set, cx)
    }

    /// The way back from the game: it stays with the pins off too.
    fn look(&self) -> Option<AnyView> {
        self.slots.as_ref().map(|slots| slots.look.clone())
    }

    fn off(&self, cx: &App) -> Stateful<Div> {
        let tk = tokens(cx);
        let turn = self.change(|world, on| world.on = on);
        let on = button("world-turn-on", t(cx, key::WORLD_TURN_ON), Variant::Solid, Role::Accent, Size::Md, cx)
            .on_press(move |_, _, cx| turn(true, cx));
        let empty = v_flex()
            .flex_grow(1.)
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(tk.u(3.5))
            .p(tk.u(6.))
            .child(tile(Role::Accent, 48., cx).child(icon(Icon::Standing.path(), 24., tk.color.accent.ink)))
            .child(text(Text::Title, t(cx, key::OVERLAY_WORLD), cx).text_center().text_color(tk.color.text_1))
            .child(text(Text::Body, t(cx, key::WORLD_OFF), cx).text_center().text_color(tk.color.text_3))
            .child(anchor(anchor::MAP_PINS_ON, on))
            .children(self.look());
        // The player's marker hangs on the camera there, pins or not.
        let game = self.board.read(cx).by_camera().then(|| self.game(false, false, cx).flex_none());
        // Not the kit's `scroll_area`: its content does not grow to the middle of a tall panel.
        v_flex().id("pins-off").flex_1().min_h_0().overflow_y_scroll().child(empty).children(game)
    }

    fn on(&mut self, window: &mut Window, cx: &Context<Self>) -> Div {
        let owner = self.settings.read(cx);
        drop_images(self.images.pin_art(owner.pin_pack().and_then(|p| p.art()), true), window);
        let now = owner.world();
        let game = self.board.read(cx).game();
        let Works { inside, bodies } = self.slots.as_ref().map_or_else(Works::default, |slots| (slots.works)(game, cx));
        let on = toggle(key::OVERLAY_WORLD.0, t(cx, key::OVERLAY_WORLD), true, self.change(|world, on| world.on = on), cx);
        let on = h_flex().flex_none().gap(tokens(cx).u(2.)).child(self.shows.clone()).child(on);
        let (behind_walls, solid) = (if inside { now.behind_walls } else { 100 }, now.solid.filter(|_| bodies));
        let shown = world::Settings { behind_walls, solid, ..now };
        // The looks first: a higher one moves nothing under the mouse.
        let smaller = |world: &mut world::Settings, on| world.dynamic = on;
        let groups = |world: &mut world::Settings, on| world.grouping = on;
        let menus = |world: &mut world::Settings, on| world.hide_in_menus = on;
        let top = group(cx)
            .border_t_0()
            .child(anchor(anchor::MAP_PINS_ON, row(key::OVERLAY_WORLD, None, on, cx)))
            .children(self.packs(cx))
            .when(now.design.is_none(), |top| top.child(self.styles(now, window, cx)))
            .when(bodies && now.design.is_none(), |top| top.child(self.solids(now, window, cx)))
            .child(self.size(now, cx))
            .child(self.switch(key::WORLD_DYNAMIC, None, now.dynamic, smaller, cx))
            .child(self.switch(key::WORLD_GROUPING, None, now.grouping, groups, cx))
            .when(inside, |top| top.child(self.walls(now.behind_walls, cx)))
            .child(self.switch(key::WORLD_MENUS, None, now.hide_in_menus, menus, cx))
            .child(self.preview(shown, window, cx))
            .children(self.look());
        v_flex().child(top).child(self.density(now, cx)).child(self.keys(now, inside, cx)).child(self.game(true, inside, cx))
    }

    fn game(&self, on: bool, inside: bool, cx: &App) -> Div {
        let mut rows = group(cx).child(setting_row(eyebrow(t(cx, key::WORLD_GAME), cx), div(), cx));
        if let Some(game) = self.board.read(cx).game() {
            let trainers = self.trainers.clone();
            let profile = trainers.read(cx).game_profile(game);
            if on {
                let (trainers, game) = (trainers.clone(), game.clone());
                let aim = profile.aim.unwrap_or(0);
                let raise = move |aim, cx: &mut App| trainers.update(cx, |trainers, cx| trainers.set_aim(&game, aim, cx));
                let shown = percent(aim, cx);
                rows = rows.child(slider(key::OVERLAY_WORLD_AIM, Some(key::WORLD_AIM_HELP), &AIMS, aim, shown, raise, cx));
            }
            let game = game.clone();
            let behind = profile.behind.unwrap_or(0);
            let shown = if behind == 0 { t(cx, key::OVERLAY_WORLD_BEHIND_AUTO) } else { metres(behind, cx) };
            let hang = move |behind, cx: &mut App| trainers.update(cx, |trainers, cx| trainers.set_behind(&game, behind, cx));
            rows = rows.child(slider(key::OVERLAY_WORLD_BEHIND, Some(key::WORLD_BEHIND_HELP), &BEHIND, behind, shown, hang, cx));
        }
        if on && inside {
            for cap in &self.caps {
                let action = cap.read(cx).global();
                rows = rows.child(row(caption(action), Some(hint(action)), cap.clone(), cx));
            }
        }
        rows
    }
}

impl Render for Pins {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = if self.settings.read(cx).prefs().world.on {
            scroll_area("pins-scroll").flex_1().min_h_0().child(self.on(window, cx)).into_any_element()
        } else {
            self.off(cx).into_any_element()
        };
        bar(Edge::Left, cx)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .occlude()
            .child(body)
            .children(self.slots.as_ref().map(|slots| slots.camera.clone()))
    }
}

fn percent(value: u8, cx: &App) -> SharedString {
    format!("{}%", digits(cx, &value.to_string())).into()
}

pub(super) fn metres(value: impl Into<f64>, cx: &App) -> SharedString {
    tf(cx, key::OVERLAY_NEARBY_METRES, &[("n", Arg::Num(value.into()))])
}

/// Settings that go together, under a line.
fn group(cx: &App) -> Div {
    let tk = tokens(cx);
    v_flex().gap(tk.u(1.)).px(tk.u(INSET)).py(tk.u(3.)).border_t_1().border_color(tk.color.stroke_1)
}

fn section(title: Key, choices: impl IntoElement, cx: &App) -> Div {
    group(cx).child(setting_row(eyebrow(t(cx, title), cx), choices, cx))
}

/// `help` only where the title does not say it all.
fn row(title: Key, help: Option<Key>, control: impl IntoElement, cx: &App) -> Div {
    setting_row(titled(title, help, cx), control, cx)
}

pub(super) fn slider<T: Copy + Into<u32> + 'static>(
    title: Key,
    help: Option<Key>,
    options: &'static [T],
    now: T,
    shown: SharedString,
    set: impl Fn(T, &mut App) + 'static,
    cx: &App,
) -> Div {
    let track = stops(title.0, t(cx, title), options, now, shown, set, cx);
    row(title, help, track, cx)
}
