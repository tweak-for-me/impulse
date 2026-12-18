//! What `Maps` tells whoever follows it (the overlay, which it never names): the boards' answers to the keys.

use std::sync::Arc;

use client::map::state::Imported;
use gpui_kit::{Context, Entity, EventEmitter, RenderImage, SharedString};
use model::Failure;

use super::{
    super::board::{Board, BoardEvent, Found, Spot},
    Maps,
};

pub enum MapsEvent {
    /// The tiles remembered absent may be there now: the stage asks for them again.
    Retile,
    /// PIN HERE WITH A SHOT in the map: whoever takes the shot answers with `pin_here`.
    PinWithShot,
    /// IMPORT FROM's answer, for the map still shown.
    Imported(Result<Imported, Failure>),
    /// TELEPORT moved the player; `back`: TELEPORT BACK can return now.
    Teleported { went: Went, back: bool },
    /// The user's state of a map changed here (a mark, a pin, a delete): something new for the user's other PCs.
    Edited,
    /// MARK FOUND marked the Nearby pin.
    Found(Found),
    /// PIN HERE placed a pin on the map named, with a small copy of its shot.
    Pinned { map: SharedString, shot: Option<Arc<RenderImage>> },
}

/// Where a TELEPORT key took the player.
#[derive(Clone)]
pub enum Went {
    /// The Nearby pin, by its name.
    Pin(SharedString),
    Back,
}

impl EventEmitter<MapsEvent> for Maps {}

impl Maps {
    /// Only TELEPORT moves the player through the live board; only MARK FOUND marks through `Then::Found`. Either board's
    /// teleport is the one TELEPORT BACK undoes.
    pub(super) fn hear_boards(board: &Entity<Board>, live: &Entity<Board>, cx: &mut Context<Self>) {
        cx.subscribe(board, |_, _, change: &crate::map::PanelChange, cx| cx.emit(*change)).detach();
        cx.subscribe(live, |maps, _, _: &crate::map::PanelChange, cx| {
            if maps.panel && !maps.is_open(cx) {
                maps.board.update(cx, |board, cx| board.watch(cx));
            }
        })
        .detach();
        cx.subscribe(live, |maps, _, event: &BoardEvent, cx| match event {
            BoardEvent::Teleported { to, from } => {
                maps.landed(*from, *to, cx);
                if let Some(name) = maps.teleporting.take() {
                    cx.emit(MapsEvent::Teleported { went: Went::Pin(name), back: maps.back.is_some() });
                }
            }
            // A pin another PC found or deleted may be the tracked one.
            BoardEvent::Installed { .. } | BoardEvent::Filtered => maps.reconcile(cx),
            _ => {}
        })
        .detach();
        cx.subscribe(board, |maps, board, event: &BoardEvent, cx| match event {
            BoardEvent::Edited => cx.emit(MapsEvent::Edited),
            BoardEvent::Moved { .. } if maps.panel => cx.emit(crate::map::PanelChange::Live),
            BoardEvent::Installed { .. } => {
                maps.reconcile(cx);
                cx.emit(crate::map::PanelChange::Content);
            }
            BoardEvent::Found(found) => cx.emit(MapsEvent::Found(found.clone())),
            BoardEvent::Teleported { to, from } => maps.landed(*from, *to, cx),
            BoardEvent::Track(Some(pin)) => {
                if let Some(map) = board.read(cx).id().cloned() {
                    maps.track(Spot { map, pin: pin.clone() }, cx);
                }
            }
            BoardEvent::Track(None) => maps.stop_tracking(cx),
            BoardEvent::TrackNext => maps.track_next(cx),
            // What was found or deleted, or a map that came in, may be the tracked pin's.
            BoardEvent::Filtered | BoardEvent::MarkDeleted => maps.reconcile(cx),
            _ => {}
        })
        .detach();
    }
}
