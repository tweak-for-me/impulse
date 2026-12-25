//! The pin the player came near on the live map: what the overlay's NEARBY toast draws. Only while the toast is wanted;
//! how near, how long and what it shows are `Settings`.

use std::rc::Rc;

use client::map::{
    media,
    nearby::{Settings, nearest, within},
    state::Saved,
};
use gpui_kit::{Context, Entity, EntityId, Hsla, SharedString, Task, rgb};
use model::{Map, Point, Ref};

use crate::{
    Load,
    map::{
        board::{Board, BoardEvent, Pinned, Place, Spot, plane},
        plain,
    },
};

/// What a toast says of its pin.
#[derive(Clone)]
pub struct Face {
    pub name: SharedString,
    pub group: Option<SharedString>,
    /// Its marker's.
    pub color: Hsla,
    pub picture: Option<Picture>,
    /// The first paragraph, as plain text.
    pub description: Option<SharedString>,
}

/// A pin's picture: the map's at its URL, or one the user kept, by name.
#[derive(Clone)]
pub enum Picture {
    Url(SharedString),
    Kept(Rc<str>),
}

pub struct Toast {
    pub face: Face,
    pub(in crate::map) spot: Spot,
    at: Point,
}

/// A pin told: not told again while the player stays around it.
struct Told {
    spot: Spot,
    at: Point,
}

pub struct Nearby {
    board: Entity<Board>,
    on: bool,
    settings: Settings,
    // The run whose pins were told: its tracker.
    run: Option<EntityId>,
    told: Vec<Told>,
    // The pin near now: the dock's card, the minimap's mark, the keys' target.
    toast: Option<Toast>,
    // Its popup over the game, until `hide_after` runs out.
    popup: bool,
    _hide: Task<()>,
}

impl Nearby {
    pub(super) fn new(board: Entity<Board>, cx: &mut Context<Self>) -> Self {
        // A lost player keeps the last position: no toast comes from it.
        cx.subscribe(&board, |nearby, _, event: &BoardEvent, cx| match event {
            BoardEvent::Moved { fix: true } => nearby.moved(cx),
            BoardEvent::Filtered | BoardEvent::Installed { .. } => nearby.refiltered(cx),
            _ => {}
        })
        .detach();
        Self {
            board,
            on: false,
            settings: Settings::default(),
            run: None,
            told: Vec::new(),
            toast: None,
            popup: false,
            _hide: Task::ready(()),
        }
    }

    /// A pin found goes, and is told again once it is not; the shown one is read again, from a new copy of the map too
    /// (moved, edited, hidden, found or gone), and goes out of reach of the last position; what shows now may be near.
    fn refiltered(&mut self, cx: &mut Context<Self>) {
        let reach = self.settings.reach();
        let board = self.board.read(cx);
        let shown = board.id();
        self.told.retain(|told| Some(&told.spot.map) != shown || !found(&board.saved, &told.spot.pin));
        if let (Load::Ready(map), Some(id), Some(toast)) = (&board.map, shown, &self.toast)
            && toast.spot.map == *id
        {
            let listing = board.listing(map);
            let here = map.frame.as_ref().zip(board.player()).map(|(frame, player)| frame.to_map(player));
            let place = toast.spot.pin.place(map).filter(listing.unfound());
            let near = place.and_then(|place| toast_of(board, map, id, place));
            match near.filter(|toast| here.is_none_or(|here| within(toast.at, here, reach))) {
                Some(toast) => {
                    if let Some(told) = self.told.iter_mut().find(|told| told.spot == toast.spot) {
                        told.at = toast.at;
                    }
                    self.toast = Some(toast);
                    cx.notify();
                }
                None => self.dismiss(cx),
            }
        }
        self.look(cx);
    }

    /// Looks around the player at once, not at the next move, while the tracker places them.
    fn look(&mut self, cx: &mut Context<Self>) {
        if self.board.read(cx).fix().is_some() {
            self.moved(cx);
        }
    }

    pub fn toast(&self) -> Option<&Toast> {
        self.toast.as_ref()
    }

    /// The toast while its popup shows over the game.
    pub fn popup(&self) -> Option<&Toast> {
        self.toast.as_ref().filter(|_| self.popup)
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// A new `hide_after` counts from now.
    pub fn set_settings(&mut self, settings: Settings, cx: &mut Context<Self>) {
        if settings == self.settings {
            return;
        }
        let rearm = settings.hide_after != self.settings.hide_after;
        self.settings = settings;
        if rearm && self.popup().is_some() {
            self.arm(cx);
        }
        cx.notify();
        self.look(cx);
    }

    pub(super) fn set_on(&mut self, on: bool, cx: &mut Context<Self>) {
        let was = std::mem::replace(&mut self.on, on);
        match on {
            false => self.dismiss(cx),
            true if !was => self.look(cx),
            true => {}
        }
    }

    /// Another run tells every pin again; the same one taken up again does not.
    pub(super) fn follow(&mut self, run: EntityId, cx: &mut Context<Self>) {
        if self.run.replace(run) != Some(run) {
            self.told.clear();
            self.dismiss(cx);
        }
    }

    pub(in crate::map) fn dismiss(&mut self, cx: &mut Context<Self>) {
        (self._hide, self.popup) = (Task::ready(()), false);
        if self.toast.take().is_some() {
            cx.notify();
        }
    }

    /// While the shown pin is in reach it stays; out of it, it goes, and the closest pin in reach that shows, is not found
    /// and was not told yet takes its place. A pin is told again once the player went twice the reach away.
    fn moved(&mut self, cx: &mut Context<Self>) {
        if !self.on {
            return;
        }
        let reach = self.settings.reach();
        let next = {
            let board = self.board.read(cx);
            let (Load::Ready(map), Some(player), Some(id)) = (&board.map, board.player(), board.id()) else { return };
            let Some(frame) = &map.frame else { return };
            let here = frame.to_map(player);
            let saved = &board.saved;
            self.told.retain(|told| within(told.at, here, 2. * reach));
            // A toast of the map the board showed before is gone with it.
            if self.toast.as_ref().is_some_and(|toast| toast.spot.map == *id && within(toast.at, here, reach)) {
                return;
            }
            let listing = board.listing(map);
            let (told, unfound) = (&self.told, listing.unfound());
            let fresh = |place: &Place| !told.iter().any(|told| told.spot.map == *id && told.spot.pin.is(map, place));
            let pins = map.pins.iter().enumerate().map(|(index, pin)| (pin.at, Place::Map(index)));
            let mine = saved.pins().map(|pin| (plane(pin.at), Place::Mine(pin.id.clone())));
            let near = nearest(here, reach, pins.chain(mine), |place| fresh(place) && unfound(place));
            near.and_then(|place| toast_of(board, map, id, place))
        };
        let Some(toast) = next else { return self.dismiss(cx) };
        self.told.push(Told { spot: toast.spot.clone(), at: toast.at });
        (self.toast, self.popup) = (Some(toast), true);
        self.arm(cx);
        cx.notify();
    }

    /// Starts the countdown to the popup's end, if it has one: the pin stays near.
    fn arm(&mut self, cx: &mut Context<Self>) {
        self._hide = match self.settings.hide_after() {
            None => Task::ready(()),
            Some(after) => cx.spawn(async move |nearby, cx| {
                cx.background_executor().timer(after).await;
                nearby
                    .update(cx, |nearby, cx| {
                        nearby.popup = false;
                        cx.notify();
                    })
                    .ok();
            }),
        };
    }
}

/// What the toast says of `place`, as the board has it now; none for the user's pin gone.
fn toast_of(board: &Board, map: &Map, id: &Ref, place: Place) -> Option<Toast> {
    let layers = &board.layers;
    let about = |text: &str| Some(plain(text)).filter(|text| !text.trim().is_empty()).map(SharedString::from);
    let spot = Spot { map: id.clone(), pin: place.pinned(map) };
    Some(match place {
        Place::Map(index) => {
            let pin = &map.pins[index];
            let face = Face {
                name: pin.name.clone().into(),
                group: Some(layers.group(pin.group).name.clone().into()),
                color: rgb(map.categories[pin.group.0].color).into(),
                picture: pin.image.as_ref().map(|image| Picture::Url(image.preview.clone().into())),
                description: about(&pin.description),
            };
            Toast { face, spot, at: pin.at }
        }
        Place::Mine(id) => {
            let pin = board.saved.pin(&id)?;
            let face = Face {
                name: pin.name.clone().into(),
                group: layers.group_of(pin).map(|at| layers.group(at).name.clone().into()),
                color: rgb(pin.color).into(),
                picture: pin.media.iter().find(|name| !media::is_clip(name)).map(|name| Picture::Kept(name.as_str().into())),
                description: about(&pin.description),
            };
            Toast { face, spot, at: plane(pin.at) }
        }
    })
}

fn found(saved: &Saved, pin: &Pinned) -> bool {
    match pin {
        Pinned::Map(id) => saved.found(id),
        Pinned::Mine(id) => saved.pin(id).is_some_and(|pin| saved.found_mine(pin)),
    }
}
