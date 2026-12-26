//! What `Maps` tells whoever follows it (the overlay, which it never names): the boards' answers to the keys.

use std::sync::Arc;

use client::map::state::Imported;
use gpui_kit::{Context, Entity, EventEmitter, RenderImage, SharedString};
use model::Failure;

use super::{
    super::board::{Board, BoardEvent, Found, MapChange},
    Maps,
    route::Tracked,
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
impl EventEmitter<MapChange> for Maps {}

impl Maps {
    /// Only TELEPORT moves the player through the live board.
    pub(super) fn live_board_event(&mut self, _: Entity<Board>, event: &BoardEvent, cx: &mut Context<Self>) {
        match event {
            BoardEvent::Teleported { to, from } => {
                self.landed(*from, *to, cx);
                if let Some(name) = self.teleporting.take() {
                    cx.emit(MapsEvent::Teleported { went: Went::Pin(name), back: self.back.is_some() });
                }
            }
            // A pin another PC found or deleted may be the tracked one.
            BoardEvent::Installed { .. } | BoardEvent::Filtered => self.reconcile(cx),
            _ => {}
        }
    }

    /// Only MARK FOUND marks through `Then::Found`. TELEPORT BACK undoes either board's teleport.
    pub(super) fn board_event(&mut self, board: Entity<Board>, event: &BoardEvent, cx: &mut Context<Self>) {
        match event {
            BoardEvent::Moved { .. } if board.read(cx).presenting => cx.emit(MapChange::Player),
            BoardEvent::Edited => cx.emit(MapsEvent::Edited),
            BoardEvent::Found(found) => cx.emit(MapsEvent::Found(found.clone())),
            BoardEvent::Teleported { to, from } => self.landed(*from, *to, cx),
            BoardEvent::Track(Some(place)) => {
                if let Some(tracked) = Tracked::at(board.read(cx), place) {
                    self.track(tracked, cx);
                }
            }
            BoardEvent::Track(None) => self.stop_tracking(cx),
            BoardEvent::TrackNext => self.track_next(cx),
            // What was found or deleted, or a map that came in, may be the tracked pin's.
            BoardEvent::Filtered | BoardEvent::Installed { .. } => self.reconcile(cx),
            _ => {}
        }
    }
}
