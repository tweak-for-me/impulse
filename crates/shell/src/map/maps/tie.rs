//! A source's map the user ties to the game, by saying where on it they stand.

use client::map::own::Told;
use gpui_kit::{App, Context};
use model::{Camera, Point, Ref};

use super::{Maps, MapsEvent};

/// Metres to walk before the next place: closer ones tell the map's scale badly.
pub const FAR: u32 = 100;

/// What the user does next to tie the open map to its game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TieStep {
    /// They may: nothing else places them on it.
    Offer,
    /// The game does not run.
    Start,
    /// Its camera is looked for.
    Search,
    First,
    /// So many metres of `FAR` are between them and the place told last.
    Walk(u32),
    Again,
}

impl TieStep {
    fn of(walked: Option<f64>) -> Self {
        match walked {
            None => Self::First,
            Some(metres) if metres < f64::from(FAR) => Self::Walk(metres as u32),
            Some(_) => Self::Again,
        }
    }

    /// The marker can be put on the map now.
    pub fn takes(self) -> bool {
        matches!(self, Self::First | Self::Walk(_) | Self::Again)
    }
}

impl Maps {
    pub(in crate::map) fn tie(&mut self, cx: &mut Context<Self>) {
        if let (Some(game), Some(offer)) = (&self.game, self.offers.get(self.chosen)) {
            self.own.start_calibration(game, offer);
            self.tie_edited(cx);
        }
    }

    /// The open map is as its source has it again.
    pub(in crate::map) fn untie(&mut self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        if let Some((game, map)) = board.game().zip(board.id()) {
            self.own.untie(game, map);
            self.tie_edited(cx);
        }
    }

    /// Of the open map, while it is tied by them: its source may tie it by now.
    pub(in crate::map) fn told(&self, cx: &App) -> Option<Told> {
        let board = self.board.read(cx);
        board.map.ready()?.tied_to.as_ref()?;
        self.own.told(board.game()?, board.id()?)
    }

    /// None once the open map places the player.
    pub fn tie_step(&self, cx: &App) -> Option<TieStep> {
        let board = self.board.read(cx);
        if !board.asks_place() {
            return None;
        }
        if board.map.ready()?.tied_to.is_none() {
            return Some(TieStep::Offer);
        }
        let (game, map) = board.game().zip(board.id())?;
        Some(match board.ties(cx) {
            _ if !board.running() => TieStep::Start,
            None => TieStep::Search,
            Some(camera) => TieStep::of(self.own.walked(game, map, &camera)),
        })
    }

    /// The camera a map waits for was told again.
    pub(super) fn sighted(&mut self, cx: &mut Context<Self>) {
        let step = self.tie_step(cx);
        if self.step == step {
            return;
        }
        let walks = |step: Option<TieStep>| matches!(step, Some(TieStep::Walk(_)));
        if !(walks(self.step) && walks(step)) {
            // What else goes by the camera (I'M HERE) comes and goes with it.
            self.board.update(cx, |_, cx| cx.notify());
        }
        self.step = step;
        cx.emit(MapsEvent::TieStep);
    }

    pub(super) fn stood(&mut self, map: &Ref, camera: &Camera, at: Point, cx: &mut Context<Self>) {
        let Some(game) = self.board.read(cx).game() else { return };
        self.own.add_point(game, map, camera, at);
        self.tie_edited(cx);
        if self.board.read(cx).map.ready().is_some_and(|map| map.frame.is_some()) {
            cx.emit(MapsEvent::Tied);
        }
    }

    /// The place told at `from` was `to`.
    pub(in crate::map) fn move_told(&mut self, from: Point, to: Point, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        if let Some((game, map)) = board.game().zip(board.id()) {
            self.own.move_point(game, map, from, to);
            self.tie_edited(cx);
        }
    }

    pub(super) fn tie_edited(&mut self, cx: &mut Context<Self>) {
        cx.emit(MapsEvent::Edited);
        self.retie(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::TieStep;

    #[test]
    fn the_marker_waits_for_a_hundred_metres_and_can_be_put_before() {
        assert_eq!(TieStep::of(None), TieStep::First);
        assert_eq!(TieStep::of(Some(99.9)), TieStep::Walk(99));
        assert_eq!(TieStep::of(Some(100.)), TieStep::Again);
        assert!(TieStep::Walk(0).takes() && !TieStep::Search.takes());
    }
}
