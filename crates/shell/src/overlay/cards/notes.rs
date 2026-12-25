//! The notes over the game (the kit's `EdgeToasts`), at the TOASTS dock's place and on its side: the overlay is ready,
//! what the map's keys did (TELEPORT, MARK FOUND, PIN HERE), and what a mod is at once a hotkey or the phone changed it,
//! one pill a mod. Each kind as `prefs.toasts` says; none while the overlay is up, and those there go as it comes up or
//! the run ends.

use std::{sync::Arc, time::Duration};

use client::{bindings::Global, map::state::Tally, trainer::Span};
use gpui_kit::{App, AppContext, Context, Entity, RenderImage, SharedString};
use i18n::{Arg, Key};
use model::Cheat;
use tweak_ui::{
    Role,
    widgets::{EdgeToast, EdgeToasts, Side, Trail, edge_toast, edge_value},
};

use crate::{
    cheats::worded,
    hotkeys::key_text,
    map::{Maps, MapsEvent, Went},
    overlay::{
        Layer, Playing,
        docks::{Docks, Spec},
    },
    run::{RunEvent, RunId, Runs},
    settings::{Settings, ToastChoices},
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};

// A pill is read at a glance, and a key pressed again starts its time anew.
const MOD_SHOWS: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
pub(in crate::overlay) enum Kind {
    Ready,
    Mods,
    Teleported,
    Found,
    Pinned,
}

impl Kind {
    pub const ALL: [Kind; 5] = [Kind::Ready, Kind::Teleported, Kind::Found, Kind::Pinned, Kind::Mods];

    /// A note of the same kind takes the place of the one shown; its switch in the dock's settings is named so too.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Ready => "toasts-ready",
            Kind::Mods => "toasts-mods",
            Kind::Teleported => "toasts-teleported",
            Kind::Found => "toasts-found",
            Kind::Pinned => "toasts-pinned",
        }
    }

    pub fn title(self) -> Key {
        match self {
            Kind::Ready => key::OVERLAY_READY,
            Kind::Mods => key::OVERLAY_MOD_CHANGED,
            Kind::Teleported => key::MAP_TELEPORTED,
            Kind::Found => key::MAP_FOUND,
            Kind::Pinned => key::OVERLAY_PIN_SAVED,
        }
    }

    /// Whether it shows.
    pub fn on(self, mut choices: ToastChoices) -> bool {
        *self.choice(&mut choices)
    }

    pub fn set(self, choices: &mut ToastChoices, on: bool) {
        *self.choice(choices) = on;
    }

    fn choice(self, choices: &mut ToastChoices) -> &mut bool {
        match self {
            Kind::Ready => &mut choices.ready,
            Kind::Mods => &mut choices.mods,
            Kind::Teleported => &mut choices.teleported,
            Kind::Found => &mut choices.found,
            Kind::Pinned => &mut choices.pinned,
        }
    }
}

pub(in crate::overlay) struct Notes {
    rail: Entity<EdgeToasts>,
    layer: Entity<Layer>,
    settings: Entity<Settings>,
}

impl Notes {
    /// At `dock`'s place, on its side.
    pub fn new(
        layer: &Entity<Layer>,
        docks: &Entity<Docks>,
        dock: &'static Spec,
        maps: &Entity<Maps>,
        runs: &Entity<Runs>,
        settings: &Entity<Settings>,
        cx: &mut Context<Self>,
    ) -> Self {
        let rail = cx.new(|_| EdgeToasts::default());
        let side = move |docks: &Docks| if docks.on_left(dock) { Side::Left } else { Side::Right };
        let first = side(docks.read(cx));
        rail.update(cx, |rail, cx| rail.set_side(first, cx));
        cx.observe(docks, move |notes, docks, cx| {
            let side = side(docks.read(cx));
            notes.rail.update(cx, |rail, cx| rail.set_side(side, cx));
        })
        .detach();
        cx.subscribe(layer, |notes, _, playing: &Playing, cx| {
            if matches!(playing, Playing::Idle) {
                notes.clear(cx);
            }
        })
        .detach();
        cx.observe(layer, |notes, layer, cx| {
            if layer.read(cx).is_over() {
                notes.clear(cx);
            }
        })
        .detach();
        cx.subscribe(maps, |notes, _, event: &MapsEvent, cx| notes.heard(event, cx)).detach();
        cx.subscribe(runs, |notes, runs, event: &RunEvent, cx| notes.changed(&runs, event, cx)).detach();
        Self { rail, layer: layer.clone(), settings: settings.clone() }
    }

    pub fn rail(&self) -> &Entity<EdgeToasts> {
        &self.rail
    }

    /// The overlay can open now, with its key.
    pub fn ready(&mut self, cx: &mut Context<Self>) {
        let toast = ready(key_text(Some(self.layer.read(cx).hotkey())), cx);
        self.push(Kind::Ready, toast, cx);
    }

    fn heard(&mut self, event: &MapsEvent, cx: &mut Context<Self>) {
        let (kind, toast) = match event {
            MapsEvent::Teleported { went, back } => {
                let back = back.then(|| self.layer.read(cx).key(Global::TeleportBack)).flatten();
                (Kind::Teleported, teleported(went, back.map(|key| key_text(Some(key))), cx))
            }
            MapsEvent::Found(found) => (Kind::Found, self::found(found.name.clone(), found.group.clone(), found.tally, cx)),
            MapsEvent::Pinned { map, shot } => (Kind::Pinned, pinned(map.clone(), shot.clone(), cx)),
            MapsEvent::Retile | MapsEvent::PinWithShot | MapsEvent::Imported(_) | MapsEvent::Edited => return,
        };
        self.push(kind, toast, cx);
    }

    /// What a mod is at, or came to: a change made in Impulse itself, the game behind it, needs no note.
    fn changed(&mut self, runs: &Entity<Runs>, event: &RunEvent, cx: &mut Context<Self>) {
        if !self.layer.read(cx).in_front() {
            return;
        }
        match event {
            RunEvent::Set(run, index, value) => self.tell(runs, (*run, *index), |cheat, cx| at(cheat, *value, cx), cx),
            RunEvent::Written(run, index, text) => {
                self.tell(runs, (*run, *index), |cheat, _| edge_value(&cheat.name, text.clone()), cx);
            }
            RunEvent::Pressed(run, index) => {
                let done = |cheat: &Cheat, cx: &App| edge_value(&cheat.name, t(cx, key::CHEATS_EXECUTE_DONE)).sweep();
                self.tell(runs, (*run, *index), done, cx);
            }
            RunEvent::Refused(run, index) => {
                let refused = |cheat: &Cheat, cx: &App| edge_value(&cheat.name, t(cx, key::OVERLAY_MOD_REFUSED)).role(Role::Danger);
                self.tell(runs, (*run, *index), refused, cx);
            }
            RunEvent::Collection { name, on } => self.show(Kind::Mods, "collection", collection(name.clone(), *on, cx), MOD_SHOWS, cx),
            _ => {}
        }
    }

    fn tell(
        &mut self,
        runs: &Entity<Runs>,
        (run, index): (RunId, usize),
        said: impl FnOnce(&Cheat, &App) -> EdgeToast,
        cx: &mut Context<Self>,
    ) {
        let sheet = runs.read(cx).live_sheets(cx).find(|(id, _)| *id == run);
        let Some(cheat) = sheet.and_then(|(_, sheet)| sheet.cheats().get(index)) else { return };
        let toast = said(cheat, cx);
        self.show(Kind::Mods, format!("{run:?}-{index}"), toast, MOD_SHOWS, cx);
    }

    fn push(&mut self, kind: Kind, toast: EdgeToast, cx: &mut Context<Self>) {
        let time = self.settings.read(cx).prefs().toasts.shows_for();
        self.show(kind, kind.id(), toast, time, cx);
    }

    fn show(&mut self, kind: Kind, key: impl Into<SharedString>, toast: EdgeToast, time: Duration, cx: &mut Context<Self>) {
        if kind.on(self.settings.read(cx).prefs().toasts) && !self.layer.read(cx).is_over() {
            self.rail.update(cx, |rail, cx| rail.push(key, toast.timeout(time), cx));
        }
    }

    fn clear(&self, cx: &mut App) {
        self.rail.update(cx, |rail, cx| rail.clear(cx));
    }
}

/// What each note says; the dock's sample too.
pub(in crate::overlay) fn ready(hotkey: SharedString, cx: &App) -> EdgeToast {
    let toast = edge_toast(t(cx, Kind::Ready.title())).detail(t(cx, key::OVERLAY_READY_OPEN));
    toast.icon(Icon::Layers.path()).trail(Trail::Key(hotkey))
}

fn at(cheat: &Cheat, value: f64, cx: &App) -> EdgeToast {
    if cheat.kind == model::Kind::Toggle {
        return switched((&cheat.name).into(), value != 0., cx);
    }
    let toast = edge_value(&cheat.name, worded(cheat, value, |at| (&cheat.args.options[at]).into(), cx));
    if cheat.kind == model::Kind::Slider { toast.level(Span::of(&cheat.args).share(value) as f32) } else { toast }
}

pub(in crate::overlay) fn switched(name: SharedString, on: bool, cx: &App) -> EdgeToast {
    let (word, role) = if on { (key::ON, Role::Accent) } else { (key::OFF, Role::Neutral) };
    edge_value(name, t(cx, word)).role(role).level(f32::from(on))
}

fn collection(name: Arc<str>, on: Option<usize>, cx: &App) -> EdgeToast {
    match on {
        Some(mods) => edge_value(name, tf(cx, key::OVERLAY_COLLECTION_ON, &[("count", Arg::Num(mods as f64))])).level(1.),
        None => switched(name.into(), false, cx),
    }
}

/// With TELEPORT BACK's key while it can go back.
pub(in crate::overlay) fn teleported(went: &Went, back: Option<SharedString>, cx: &App) -> EdgeToast {
    let detail = match went {
        Went::Pin(name) => name.clone(),
        Went::Back => t(cx, key::OVERLAY_TELEPORTED_BACK),
    };
    let toast = edge_toast(t(cx, Kind::Teleported.title())).detail(detail).icon(Icon::Navigation.path());
    match back {
        Some(key) => toast.trail(Trail::Labeled(t(cx, key::OVERLAY_BACK), key)),
        None => toast,
    }
}

pub(in crate::overlay) fn found(name: SharedString, group: Option<SharedString>, tally: Option<Tally>, cx: &App) -> EdgeToast {
    let detail = match group {
        Some(group) => tf(cx, key::OVERLAY_FOUND_DETAIL, &[("group", Arg::Str(&group)), ("name", Arg::Str(&name))]),
        None => name,
    };
    let toast = edge_toast(t(cx, Kind::Found.title())).detail(detail).icon(Icon::Flag.path());
    match tally {
        Some(Tally { found, total }) => toast.trail(Trail::Count(format!("{found} / {total}").into())),
        None => toast,
    }
}

pub(in crate::overlay) fn pinned(map: SharedString, shot: Option<Arc<RenderImage>>, cx: &App) -> EdgeToast {
    let toast = edge_toast(t(cx, Kind::Pinned.title())).detail(map);
    match shot {
        Some(shot) => toast.picture(shot),
        None => toast.icon(Icon::Pin.path()),
    }
}
