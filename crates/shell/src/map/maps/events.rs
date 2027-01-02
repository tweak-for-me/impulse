//! What `Maps` tells whoever follows it (the overlay, which it never names): the boards' answers to the keys.

use std::sync::Arc;

use client::map::state::Imported;
use gpui_kit::{Context, Entity, EventEmitter, RenderImage, SharedString};
use model::Failure;

use super::{
    super::board::{Board, BoardEvent, MapChange, Spot},
    Maps,
    route::Tracked,
};

pub enum MapsEvent {
    /// The tiles remembered absent may be there now: the stage asks for them again.
    Retile,
    /// PIN HERE WITH A SHOT in the map: whoever takes the shot answers with `pin_here`.
    PinWithShot,
    /// SHOW ON MAP of a pin in the game: whoever holds the map over the game opens it there.
    ShowOnMap(Spot),
    /// IMPORT FROM's answer, for the map still shown.
    Imported(Result<Imported, Failure>),
    /// TELEPORT moved the player; `back`: TELEPORT BACK can return now.
    Teleported { went: Went, back: bool },
    /// The user's state of a map changed here (a mark, a pin, a delete): something new for the user's other PCs.
    Edited,
    /// MARK FOUND or autofind marked a pin.
    Found(SharedString),
    /// PIN HERE placed a pin on the map named, with a small copy of its shot.
    Pinned { map: SharedString, shot: Option<Arc<RenderImage>> },
    /// The user tied the map by one more place, and it shows the player.
    Tied,
    /// `Maps::tie_step` is another one while the user walks.
    TieStep,
    /// The titles of every source were read.
    Titled,
    /// PIN HERE placed none: the user's own map has no places until the game's camera is found.
    Unplaced,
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
            BoardEvent::Installed { .. } => {
                if !self.current_visit(cx) {
                    self.autofind.reset();
                }
                self.reconcile(cx);
            }
            BoardEvent::Filtered => {
                self.autofind_skips(cx);
                self.reconcile(cx);
            }
            BoardEvent::Moved { .. } => self.autofind(cx),
            BoardEvent::Begun { map, camera } => self.begin_own(map, camera, cx),
            _ => {}
        }
    }

    /// Only MARK FOUND and autofind mark through `Then::Mark`. TELEPORT BACK undoes either board's teleport.
    pub(super) fn board_event(&mut self, board: Entity<Board>, event: &BoardEvent, cx: &mut Context<Self>) {
        match event {
            BoardEvent::Moved { .. } | BoardEvent::Turned if board.read(cx).presenting => cx.emit(MapChange::Player),
            BoardEvent::Edited => cx.emit(MapsEvent::Edited),
            BoardEvent::Found(name) => cx.emit(MapsEvent::Found(name.clone())),
            BoardEvent::Teleported { to, from } => self.landed(*from, *to, cx),
            BoardEvent::Track(Some(place)) => {
                if let Some(tracked) = Tracked::at(board.read(cx), place) {
                    self.track(tracked, cx);
                }
            }
            BoardEvent::Stood { map, camera, at } => self.stood(map, camera, *at, cx),
            BoardEvent::Sighted => self.sighted(cx),
            BoardEvent::Track(None) => self.stop_tracking(cx),
            BoardEvent::TrackNext => self.track_next(cx),
            BoardEvent::Begun { map, camera } => self.begin_own(map, camera, cx),
            // What was found or deleted, or a map that came in, may be the tracked pin's.
            BoardEvent::Filtered | BoardEvent::Installed { .. } => self.reconcile(cx),
            _ => {}
        }
    }
}
