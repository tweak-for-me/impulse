//! The main board as a second screen sees it. No desktop selection, query, comparison or camera.

mod assets;
mod scene;

use std::{rc::Rc, sync::Arc};

use client::{
    Load,
    api::{MapAction, MapProgress, MapScene, View},
    map::state::{Face, Saved},
};
use gpui_kit::{App, Context, EventEmitter};
use model::{Map, Point};
use rustc_hash::FxHashMap;

use super::{
    Maps,
    board::{Board, Place, Spot},
};
use crate::ui::text::text;

#[derive(Clone, Copy)]
pub enum PanelChange {
    Content,
    Progress,
    Live,
    Failed,
}

impl EventEmitter<PanelChange> for Board {}

impl EventEmitter<PanelChange> for Maps {}

pub struct PanelMap {
    map: Rc<Map>,
    places: Vec<Place>,
    handles: FxHashMap<Place, u32>,
    faces: Vec<Face>,
    stamps: Vec<u64>,
    scene: Arc<MapScene>,
    progress: Arc<MapProgress>,
}

fn point(at: Point) -> (f64, f64) {
    (at.x, at.y)
}

impl Maps {
    pub fn panel_map(&self, cx: &App) -> Load<PanelMap> {
        let board = self.board().read(cx);
        if let Load::Failed(error) = &board.map {
            return Load::Failed(error.clone());
        }
        let (true, Load::Ready(map), Some(offer)) = (self.panel_ready(cx), &board.map, self.offers().get(self.chosen())) else {
            return Load::Pending;
        };
        let saved = board.effective();
        let layers = board.effective_layers(map, &saved);
        let names = map.tile_sets.iter().map(|set| text(cx, &set.name).to_string());
        Load::Ready(PanelMap::build(map.clone(), &saved, &layers, offer.name.clone(), names))
    }
}

impl PanelMap {
    pub fn same_base(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.map, &other.map) && self.scene.groups == other.scene.groups
    }

    pub fn same_scene(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.map, &other.map)
            && self.places == other.places
            && self.stamps == other.stamps
            && self.faces == other.faces
            && self.scene == other.scene
    }

    pub fn same_progress(&self, other: &Self) -> bool {
        self.progress == other.progress
    }

    /// A map's indexes are valid only in this exact immutable copy. Personal pins use their persistent IDs.
    fn board<'a>(&self, maps: &Maps, cx: &'a App) -> Option<&'a Board> {
        let board = maps.board().read(cx);
        (maps.panel_ready(cx) && Rc::ptr_eq(board.map.ready()?, &self.map)).then_some(board)
    }

    pub fn player(&self, maps: &Maps, game: u32, scene: u32, run: Option<u32>, cx: &App) -> Option<View> {
        let board = self.board(maps, cx)?;
        let run = run.filter(|_| board.panel_run().is_some());
        let tracking = run.is_some() && board.panel_tracking();
        let at = board.fix().zip(self.map.frame.as_ref()).filter(|_| tracking).map(|(position, frame)| point(frame.to_map(position)));
        let bearing = board.bearing.filter(|_| at.is_some());
        let target = board.panel_routed().filter(|pin| run.is_some() && self.handles.contains_key(&pin.place));
        Some(View::Player {
            game,
            scene,
            run,
            at,
            heading: bearing.map(|b| b.angle),
            fresh: bearing.is_some_and(|b| b.fresh),
            target: target.as_ref().and_then(|pin| self.handles.get(&pin.place).copied()),
            distance: target.and_then(|pin| board.course(&pin)).map(|course| course.distance),
            teleport: run.is_some() && board.can_teleport(&self.map),
            tracking,
            height: at.is_some() && board.here,
            shot: at.is_some() && maps.can_capture(cx),
            busy: maps.panel_busy(cx),
        })
    }

    fn place(&self, handle: u32, saved: &Saved) -> Option<&Place> {
        let place = self.places.get(handle as usize)?;
        let valid = match place {
            Place::Map(index) => !saved.hides(&self.map.pins[*index].id),
            Place::Mine(id) => saved.pin(id)?.updated == self.stamps[handle as usize],
        };
        valid.then_some(place)
    }

    pub fn act(&self, maps: &mut Maps, live: Option<u32>, action: MapAction, cx: &mut Context<Maps>) -> bool {
        let Some(board) = self.board(maps, cx) else { return false };
        let saved = board.effective();
        let Some(id) = board.id() else { return false };
        let valid = |run| live == Some(run) && board.panel_run().is_some();
        match action {
            MapAction::Found { pin, on } => {
                let Some(place) = self.place(pin, &saved) else { return false };
                maps.board().update(cx, |board, cx| board.set_found(std::slice::from_ref(place), on, cx));
            }
            MapAction::Track { run, pin } if valid(run) && board.panel_tracking() => {
                let Some(place) = self.place(pin, &saved) else { return false };
                maps.track(Spot { map: id.clone(), pin: place.pinned(&self.map) }, cx);
            }
            MapAction::Stop { run, pin } if valid(run) => {
                let Some(place) = self.place(pin, &saved) else { return false };
                if !maps.tracking().is_some_and(|spot| &spot.map == id && spot.pin.is(&self.map, place)) {
                    return false;
                }
                maps.stop_tracking(cx);
            }
            MapAction::Teleport { run, pin } if valid(run) => {
                let Some(place) = self.place(pin, &saved) else { return false };
                let pin = place.pinned(&self.map);
                if maps.panel_busy(cx) || !board.can_teleport_to_pin(&pin) {
                    return false;
                }
                if let Place::Mine(id) = place
                    && saved.pin(id).is_some_and(|mark| mark.position.is_none())
                    && (!board.panel_tracking() || board.fix().is_none() || !board.here)
                {
                    return false;
                }
                maps.board().update(cx, |board, cx| board.teleport_to_pin(&pin, cx));
            }
            MapAction::PinHere { run, shot } if valid(run) && board.panel_tracking() && board.fix().is_some() => {
                return maps.panel_pin_here(shot, cx);
            }
            _ => return false,
        }
        true
    }
}
