//! A second screen of the chosen map, independent of desktop selection and camera.

use std::{io::Cursor, rc::Rc};

use client::{
    Load,
    api::map::{MapAction, MapIndex, MapPlayer},
    map::{Content, Place, state::Face},
    media::Fetched,
};
use gpui_kit::{App, Context};
use image::ImageFormat;
use model::Map;

use super::{GameId, Maps};
use crate::map::{markers::GroupIcon, pictures::icons};

impl Maps {
    pub fn offers_map(&self, game: &GameId) -> bool {
        self.game.as_ref() == Some(game) && self.offers.get(self.chosen).is_some_and(|offer| self.registry.has(offer.id.source()))
    }

    /// The open game's maps by name and the chosen one, as the desktop's tabs.
    pub fn tabs(&self, cx: &App) -> (Vec<String>, u32) {
        (self.offers.iter().map(|offer| self.title(offer, cx).into()).collect(), self.chosen as u32)
    }

    /// A tab press from another screen: `false` when `game` no longer has that tab, as a refreshed list may move it.
    pub fn choose_shared(&mut self, game: &GameId, index: usize, name: &str, cx: &mut Context<Self>) -> bool {
        if self.game.as_ref() != Some(game) || self.offers.get(index).is_none_or(|offer| self.title(offer, cx) != name) {
            return false;
        }
        self.pick(index, cx);
        true
    }

    pub fn set_watched(&mut self, watched: bool, cx: &mut Context<Self>) {
        if self.watched == watched {
            return;
        }
        self.watched = watched;
        if !watched {
            self.present(false, cx);
        }
        if watched {
            self.ensure_chosen(cx);
        } else {
            self.forget_later(cx);
        }
    }

    pub fn present(&mut self, active: bool, cx: &mut Context<Self>) {
        let active = active && self.watched;
        if self.board.read(cx).presenting != active {
            self.board.update(cx, |board, cx| board.set_presenting(active, cx));
            if !self.is_open(cx) {
                self.follow_board(cx);
            }
        }
    }

    pub fn snapshot(&self, cx: &App) -> Load<(&model::MapOffer, Content)> {
        let Some(offer) = self.offers.get(self.chosen) else { return Load::Pending };
        let board = self.board.read(cx);
        if !self.watched || !board.requested(offer, self.game.as_ref(), &self.locale) {
            return Load::Pending;
        }
        match &board.map {
            Load::Ready(map) => Load::Ready((offer, board.content(map))),
            Load::Pending => Load::Pending,
            Load::Failed(why) => Load::Failed(why.clone()),
        }
    }

    pub fn presenting(&self, cx: &App) -> bool {
        self.board.read(cx).presenting
    }

    pub fn shared_player(&self, scene: u32, index: &MapIndex, cx: &App) -> Option<MapPlayer> {
        let board = self.board.read(cx);
        let map = board.map.ready()?;
        let fix = board.fix();
        let at = fix.zip(map.frame.as_ref()).map(|(fix, frame)| frame.to_map(fix.position));
        let target = board.routed_enabled().and_then(|pin| Some((index.handle(&pin.place)?, pin)));
        Some(MapPlayer {
            scene,
            run: board.run_id(),
            tracks: board.tracks(map),
            teleports: board.teleports(map),
            at: at.map(|p| (p.x, p.y)),
            bearing: fix.and_then(|fix| fix.bearing).filter(|bearing| bearing.fresh).map(|bearing| bearing.angle),
            height: board.can_teleport_to_plane(map),
            route: board.route_id,
            target: target.as_ref().map(|(id, _)| *id),
            distance: target.and_then(|(_, pin)| board.course(&pin)).map(|course| course.distance),
        })
    }

    pub fn shared_action(
        &mut self,
        place: &Place,
        action: MapAction,
        valid: impl Fn() -> bool + Sync + 'static,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::Task<bool>> {
        let board = self.board.read(cx);
        if !board.presenting || board.locate(place).is_none() {
            return None;
        }
        if let MapAction::Found { on } = action {
            self.board.update(cx, |board, cx| board.set_found(std::slice::from_ref(place), on, cx));
            return Some(gpui_kit::Task::ready(true));
        }
        let (game, _) = self.runs.read(cx).live_run()?;
        if self.game.as_ref() != Some(game) {
            return None;
        }
        let current = board.run_id()?;
        match action {
            MapAction::Track { run } if current == run && board.can_track() => {
                self.track(super::Tracked::at(board, place)?, cx);
            }
            MapAction::Stop { run, route } if current == run && board.route_id == route && board.routed_enabled()?.place == *place => {
                self.stop_tracking(cx);
            }
            MapAction::Teleport { run } if current == run => {
                return self.board.update(cx, |board, cx| board.teleport_place(place, valid, cx));
            }
            _ => return None,
        }
        Some(gpui_kit::Task::ready(true))
    }

    /// Whether the trainer teleports on the shared map: TELEPORTABLE ONLY counts only then.
    pub fn teleports(&self, cx: &App) -> bool {
        let board = self.board.read(cx);
        board.map.ready().is_some_and(|map| board.teleports(map))
    }

    /// Only a raster of the icon the board resolved may leave the PC.
    pub fn symbol(&self, map: &Rc<Map>, face: &Face, cx: &App) -> Fetched<impl FnOnce() -> Option<Vec<u8>> + Send + use<>> {
        let board = self.board.read(cx);
        if !board.map.ready().is_some_and(|shown| Rc::ptr_eq(map, shown)) {
            return Fetched::Absent;
        }
        let (path, picture) = match board.icon(Some(face), cx) {
            GroupIcon::Glyph(_, glyph) if glyph.path.len() <= 64 << 10 => (Some(glyph.path.clone()), None),
            GroupIcon::Picture(_, pixels) => (None, Some(pixels.clone())),
            GroupIcon::Pending => return Fetched::Retry,
            _ => return Fetched::Absent,
        };
        Fetched::Ready(move || {
            let picture = match path {
                Some(path) => {
                    if path.contains(['"', '<', '&']) {
                        return None;
                    }
                    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><path d="{path}" fill="white"/></svg>"#);
                    icons::decode(svg.as_bytes()).ok()?
                }
                None => picture?,
            };
            let mut png = Cursor::new(Vec::new());
            picture.write_to(&mut png, ImageFormat::Png).ok()?;
            Some(png.into_inner())
        })
    }
}
