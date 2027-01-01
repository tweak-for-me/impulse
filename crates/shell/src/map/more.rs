//! The map's `⋯` menu.

use client::map::autofind::{Settings, WITHIN};
use gpui_kit::{
    AnyView, App, Context, Div, ElementId, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, SharedString, Stateful,
    WeakEntity, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, anchor, caption, icon, keycap, menu_control, pressable, rule, setting_row, text, text_field},
};

use super::{
    MapEvent, Maps,
    board::{Board, BoardEvent},
    decimal,
    packs::{PackExport, PackImport},
    pins::{metres, slider},
    screen::MapScreen,
    stage::Stage,
    tie::Tie,
};
use crate::{
    Load,
    ui::{
        anchor,
        assets::Icon,
        key,
        menu::menu_title,
        redraw_on,
        text::{t, text as said, tf},
        tweaks::{titled, toggle},
    },
};

pub(super) const WIDTH: f32 = 345.;
// The height field's box.
const FIELD: f32 = 72.;

pub struct More {
    maps: Entity<Maps>,
    tie: Entity<Tie>,
    board: Entity<Board>,
    // TELEPORT HEIGHT, kept as typed: a teleport may come before the field loses the focus.
    lift: Entity<InputState>,
    // PIN HERE's and WITH A SHOT's hotkey caps, the overlay's.
    caps: [AnyView; 2],
    // The pin rows', given away with the rows.
    pins_focus: FocusHandle,
    // Takes the focus a row held when the row goes.
    fallback: FocusHandle,
    // Whether the pin buttons work; a fix changes it by `Moved`, which notifies no one.
    pins: bool,
    // No tour runs over a game: no MAP TOUR in a dock.
    docked: bool,
    // Whose menu it is.
    stage: WeakEntity<Stage>,
}

impl EventEmitter<MapEvent> for More {}

impl More {
    pub fn new(
        maps: Entity<Maps>,
        tie: Entity<Tie>,
        caps: [AnyView; 2],
        fallback: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let board = maps.read(cx).board().clone();
        let lift = cx.new(|cx| InputState::new(window, cx).default_value(board.read(cx).lift().to_string()));
        cx.subscribe_in(&lift, window, Self::lift_event).detach();
        cx.observe_in(&board, window, Self::board_changed).detach();
        cx.subscribe(&board, Self::board_event).detach();
        // IMPORT FROM waits while an import is on its way.
        redraw_on(&[&maps], cx);
        Self {
            maps,
            tie,
            board,
            lift,
            caps,
            pins_focus: cx.focus_handle(),
            fallback,
            pins: false,
            docked: false,
            stage: WeakEntity::new_invalid(),
        }
    }

    fn lift_event(&mut self, _: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            InputEvent::Change => self.keep_lift(cx),
            InputEvent::PressEnter { .. } | InputEvent::Blur => self.show_lift(window, cx),
            _ => {}
        }
    }

    fn board_changed(&mut self, _: Entity<Board>, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_focus(window, cx);
        if !self.lift.focus_handle(cx).is_focused(window) {
            self.show_lift(window, cx);
        }
        cx.notify();
    }

    fn board_event(&mut self, board: Entity<Board>, event: &BoardEvent, cx: &mut Context<Self>) {
        // A disabled button keeps its focus: it stays focusable.
        if matches!(event, BoardEvent::Moved { .. }) && pinnable(board.read(cx)) != self.pins {
            cx.notify();
        }
    }

    pub fn set_stage(&mut self, stage: WeakEntity<Stage>) {
        self.stage = stage;
    }

    /// Before a row opens what takes the focus: it goes back to the map from there.
    fn close(&self, window: &mut Window, cx: &mut App) {
        _ = self.stage.update(cx, |stage, cx| stage.close_top(window, cx));
    }

    pub fn set_docked(&mut self, docked: bool, cx: &mut Context<Self>) {
        self.docked = docked;
        cx.notify();
    }

    /// A row about to go with the focus in it gives the focus to the map.
    fn drop_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let (tracks, _, lifts) = abilities(board);
        let pins_go = !tracks && self.pins_focus.contains_focused(window, cx);
        let lift_goes = !lifts && self.lift.focus_handle(cx).is_focused(window);
        if pins_go || lift_goes {
            window.focus(&self.fallback, cx);
        }
    }

    /// What is not a number, a blank field too, is 0: a teleport never adds a lift the field does not show.
    fn keep_lift(&mut self, cx: &mut Context<Self>) {
        let lift = decimal(&self.lift.read(cx).value()).unwrap_or(0.);
        if lift != self.board.read(cx).lift() {
            self.maps.update(cx, |maps, cx| maps.set_lift(lift, cx));
        }
    }

    /// The board's lift in the field, unless it shows that already.
    fn show_lift(&self, window: &mut Window, cx: &mut Context<Self>) {
        let lift = self.board.read(cx).lift().to_string();
        if *self.lift.read(cx).value() != lift {
            self.lift.update(cx, |field, cx| field.set_value(lift, window, cx));
        }
    }

    fn item(&self, id: &'static str, label: SharedString, cx: &App) -> Stateful<Div> {
        let words = caption((ElementId::from(id), "label"), label.clone(), Size::Sm, cx).min_w_0();
        pressable(id, label, Variant::Ghost, Role::Neutral, Size::Sm, cx).w_full().justify_start().child(words)
    }

    /// An action that works only while the player's place is known, beside its hotkey's cap.
    fn pin_row(&self, pin: Pin, cap: &AnyView, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (id, label, glyph) = match pin {
            Pin::Here => ("map-pin-here", key::MAP_PIN_HERE, Icon::Place),
            Pin::Shot => ("map-pin-shot", key::MAP_PIN_SHOT, Icon::Camera),
        };
        let name = t(cx, label);
        // Off, it stays focusable and does nothing: a focus that goes with a row would leave the map's keys.
        let action = pressable(id, name.clone(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .flex_1()
            .min_w_0()
            .justify_start()
            .px(tk.u(1.5))
            .gap(tk.u(2.))
            .child(icon(glyph.path(), 14., tk.color.text_3))
            .child(caption((ElementId::from(id), "label"), name, Size::Sm, cx).min_w_0().text_color(tk.color.text_2))
            .on_press(cx.listener(move |more, _, _, cx| match pin {
                _ if !more.pins => {}
                Pin::Here => more.maps.update(cx, |maps, cx| maps.pin_here(|_| std::future::ready(None), cx)),
                Pin::Shot => more.maps.update(cx, |maps, cx| maps.ask_shot_pin(cx)),
            }));
        // The cap lines up with the map keys' below.
        h_flex()
            .h(px(32.))
            .pl(tk.u(1.))
            .pr(tk.u(2.5))
            .gap(tk.u(2.5))
            .child(action.when(!self.pins, |action| action.unavailable()))
            .child(cap.clone())
    }

    fn pins(&self, board: &Board, cx: &Context<Self>) -> impl IntoElement + use<> {
        let tk = tokens(cx);
        let [here, shot] = &self.caps;
        let rows = v_flex()
            .track_focus(&self.pins_focus)
            .child(menu_title(key::MAP_KEYS_GAME, cx))
            .child(self.pin_row(Pin::Here, here, cx))
            .child(self.pin_row(Pin::Shot, shot, cx))
            .when(!board.running(), |pins| {
                pins.child(text(Text::Hint, t(cx, key::MAP_PIN_OFF), cx).px(tk.u(2.5)).pb(tk.u(1.)).text_color(tk.color.text_4))
            });
        anchor(anchor::MAP_PIN_HERE, rows)
    }

    fn lift_row(&self, cx: &App) -> Div {
        let tk = tokens(cx);
        let title = t(cx, key::MAP_TELEPORT_HEIGHT);
        let field = text_field(&self.lift, title.clone()).w(px(FIELD)).editor(|editor| editor.text_center());
        v_flex()
            .gap(tk.u(1.))
            .px(tk.u(2.5))
            .py(tk.u(1.5))
            .child(h_flex().justify_between().child(text(Text::Label, title, cx).text_color(tk.color.text_2)).child(field))
            .child(text(Text::Hint, t(cx, key::MAP_TELEPORT_HEIGHT_HINT), cx).text_color(tk.color.text_4))
    }

    fn autofind(&self, cx: &App) -> Div {
        let tk = tokens(cx);
        let Settings { on, within } = MapScreen::get(cx).autofind;
        let set = |on, cx: &mut App| MapScreen::edit(|screen| screen.autofind.on = on, cx);
        let switch = toggle(key::MAP_AUTOFIND.0, t(cx, key::MAP_AUTOFIND), on, set, cx);
        let distance = on.then(|| {
            let set = |within, cx: &mut App| MapScreen::edit(|screen| screen.autofind.within = within, cx);
            slider(key::MAP_AUTOFIND_WITHIN, None, &WITHIN, within, metres(within, cx), set, cx)
        });
        v_flex()
            .gap(tk.u(1.))
            .px(tk.u(2.5))
            .py(tk.u(1.5))
            .child(setting_row(titled(key::MAP_AUTOFIND, Some(key::MAP_AUTOFIND_HELP), cx), switch, cx))
            .children(distance)
    }

    /// What goes out of the map and comes into it. `up`: a map shows; off, `unavailable` alone would leave a click's
    /// handler on.
    fn data(&self, up: bool, cx: &Context<Self>) -> impl IntoElement + use<> {
        let maps = self.maps.read(cx);
        let download = self.item("map-pin-media", t(cx, key::MAP_DOWNLOAD_MEDIA), cx).on_press_unless(
            !up,
            cx.listener(|more, _, window, cx| {
                more.close(window, cx);
                cx.emit(MapEvent::Download(None));
            }),
        );
        let export = self.item("map-pack-export", t(cx, key::MAP_PACK_EXPORT), cx).on_press_unless(
            !up,
            cx.listener(|more, _, window, cx| {
                more.close(window, cx);
                let maps = more.maps.read(cx);
                let title = maps.offers().get(maps.chosen()).map(|offer| offer.name.clone()).unwrap_or_default();
                PackExport::open(more.board.clone(), title, window, cx);
            }),
        );
        let import = self.item("map-pack-import", t(cx, key::MAP_PACK_IMPORT), cx).on_press_unless(
            !up,
            cx.listener(|more, _, window, cx| {
                more.close(window, cx);
                PackImport::pick(more.board.clone(), window, cx);
            }),
        );
        let account = maps.account_source(cx).map(|source| {
            let label = tf(cx, key::MAP_IMPORT_FROM, &[("source", Arg::Str(&said(cx, &source)))]);
            self.item("map-import", label, cx)
                .on_press_unless(!maps.importable(cx), cx.listener(|more, _, _, cx| more.maps.update(cx, |maps, cx| maps.import(cx))))
        });
        anchor(
            anchor::MAP_DATA,
            v_flex().child(menu_title(key::MAP_DATA, cx)).child(download).child(export).child(import).children(account),
        )
    }

    fn tour(&self, up: bool, cx: &Context<Self>) -> impl IntoElement + use<> {
        let row = self.item("map-tour", t(cx, key::MAP_TOUR), cx);
        anchor(anchor::MAP_TOUR, row.on_press_unless(!up, cx.listener(|_, _, _, cx| cx.emit(MapEvent::Tour))))
    }
}

impl Render for More {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let board = self.board.read(cx);
        let (tracks, teleports, lifts) = abilities(board);
        self.pins = pinnable(board);
        let up = matches!(board.map, Load::Ready(_));
        let keys = MAP_KEYS
            .into_iter()
            .filter(|&(label, _)| (label != key::MAP_FOLLOW || tracks) && (label != key::MAP_TELEPORT || teleports))
            .map(|(label, keys)| menu_control((ElementId::from(label.0), "name"), t(cx, label), keycap(label.0, t(cx, keys), cx), cx));
        let refresh = self
            .item("map-refresh", t(cx, key::MAP_REFRESH), cx)
            .on_press(cx.listener(|more, _, _, cx| more.maps.update(cx, |maps, cx| maps.refresh(cx))));
        let own = self.maps.read(cx).chosen_own();
        let tied = board.map.ready().is_some_and(|map| map.tied_to.is_some());
        let mend = (board.ties(cx).is_some() && !board.asks_place()).then(|| {
            self.item("map-tie-mend", t(cx, key::MAP_TIE_MEND), cx).on_press(cx.listener(|more, _, window, cx| {
                more.close(window, cx);
                more.tie.update(cx, |tie, cx| tie.check(cx));
                more.board.update(cx, |board, cx| board.bring_player(cx));
            }))
        });
        let untie = tied.then(|| {
            self.item("map-untie", t(cx, key::MAP_UNTIE), cx).on_press(cx.listener(|more, _, window, cx| {
                more.close(window, cx);
                more.maps.update(cx, |maps, cx| maps.untie(cx));
            }))
        });
        v_flex()
            .when(tracks, |menu| menu.child(self.pins(board, cx)).child(rule(cx)))
            .when(lifts, |menu| menu.child(self.lift_row(cx)))
            // An own map has pins of the user's alone.
            .when(tracks && !own, |menu| menu.child(self.autofind(cx)))
            .child(menu_title(key::MAP_KEYS_MAP, cx))
            .children(keys)
            .child(rule(cx))
            .child(self.data(up, cx))
            .child(rule(cx))
            .when(!own, |menu| menu.child(refresh))
            .children(mend)
            .children(untie)
            .when(!self.docked, |menu| menu.child(self.tour(up, cx)))
    }
}

#[derive(Clone, Copy)]
enum Pin {
    Here,
    Shot,
}

/// The map's keys, fixed (`keys.rs`), and their caps: FOLLOW only where the trainer places the player, TELEPORT where it
/// teleports.
const MAP_KEYS: [(Key, Key); 9] = [
    (key::MAP_SIDEBAR, key::MAP_SIDEBAR_KEY),
    (key::WORLD_TITLE, key::WORLD_SIDEBAR_KEY),
    (key::MAP_FIND, key::MAP_SEARCH_KEY),
    (key::MAP_FOLLOW, key::MAP_FOLLOW_KEY),
    (key::MAP_MARK_FOUND, key::MAP_FOUND_KEY),
    (key::MAP_TELEPORT, key::MAP_TELEPORT_KEY),
    (key::MAP_TURN, key::MAP_TURN_KEY),
    (key::MAP_NORTH, key::MAP_NORTH_KEY),
    (key::MAP_MEDIA_TURN, key::MAP_MEDIA_TURN_KEY),
];

/// The player's place on a shown map that places them.
fn pinnable(board: &Board) -> bool {
    board.standing().is_some() && abilities(board).0
}

/// Whether the trainer places the player, teleports, and takes TELEPORT HEIGHT on the shown map.
pub(super) fn abilities(board: &Board) -> (bool, bool, bool) {
    match &board.map {
        Load::Ready(map) => (board.tracks(map), board.teleports(map), board.lifts(map)),
        _ => (false, false, false),
    }
}
