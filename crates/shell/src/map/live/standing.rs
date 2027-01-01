//! The live map's pins as they stand in the game's own world: which ones, where, and what they show.

use std::rc::Rc;

use client::map::{
    state::Face,
    world::{Settings, nearest_pins},
};
use gpui_kit::{App, Entity, SharedString};
use model::{Frame, Map, Places, Ref};

use super::{LiveMap, Place, candidates, nearby::group_name};
use crate::{
    map::markers::{GroupIcon, Look, Marker, appearance},
    run::{Fix, Tracker},
};

pub struct Standing {
    pub place: Place,
    pub name: SharedString,
    /// In the coordinates of the map's places; at the player's height when the map does not tell its own.
    pub at: [f64; 3],
    /// Along the ground, in metres.
    pub distance: f64,
    pub marker: Marker,
    pub face: Option<Face>,
}

impl Standing {
    pub fn tracked(&self) -> bool {
        self.marker.look == Look::Selected
    }
}

/// A depth pick can finish after the map or its tie has changed.
#[derive(Clone, PartialEq)]
pub struct Ground {
    pub map: Ref,
    pub tied_to: Option<String>,
    pub places: Places,
    pub frame: Frame,
}

impl LiveMap {
    /// The map whose pins stand in the game now.
    pub fn ground(&self, cx: &App) -> Option<Ground> {
        let board = self.board.read(cx);
        let map = board.map.ready()?;
        Some(Ground { map: board.id()?.clone(), tied_to: map.tied_to.clone(), places: map.places, frame: map.frame.clone()? })
    }

    /// How the map lies in the game, once that is known, and who tells where the player is on it.
    pub fn placing<'a>(&self, cx: &'a App) -> Option<(Option<&'a Frame>, &'a Entity<Tracker>)> {
        let board = self.board.read(cx);
        let map = board.map.ready().filter(|map| map.finds_player())?;
        Some((map.frame.as_ref(), board.tracker()?))
    }

    /// The map's copy: the icons of a fresher one may be others.
    pub fn copy<'a>(&self, cx: &'a App) -> Option<&'a Rc<Map>> {
        self.board.read(cx).map.ready()
    }

    pub fn icon<'a>(&'a self, face: Option<&'a Face>, cx: &'a App) -> GroupIcon<'a> {
        self.board.read(cx).icon(face, cx)
    }

    pub fn group(&self, place: &Place, cx: &App) -> Option<SharedString> {
        let board = self.board.read(cx);
        group_name(board, board.map.ready()?, place)
    }

    /// The tracked pin wherever it is and those the map shows around the `player`, nearest first.
    pub fn standing(&self, player: Fix, settings: Settings, draft: Option<(&Place, [f64; 3])>, cx: &App) -> Vec<Standing> {
        let board = self.board.read(cx);
        let Some((map, frame)) = board.map.ready().and_then(|map| Some((map, map.frame.as_ref()?))) else { return Vec::new() };
        let (listing, routed) = (board.listing(map), board.routed().map(|to| to.place));
        let marks = listing.marks();
        let here = frame.to_map(player.position);
        let heightless = player.height && settings.heightless;
        let stand = |place: &Place, name: &mut SharedString| {
            let to = board.locate(place)?;
            let at = draft
                .map(|(_, at)| at)
                .or(to.position)
                .or_else(|| heightless.then(|| frame.to_game(to.at, frame.height(player.position))))?;
            let look = if Some(place) == routed.as_ref() { Look::Selected } else { Look::Plain };
            let (marker, face) = match place {
                Place::Map(index) => {
                    let (marker, face) = appearance(map, *index, to.found, look);
                    (Marker { level: None, ..marker }, face)
                }
                Place::Mine(id) => {
                    let (fill, face, found) = marks.appearance(board.saved.pin(id)?);
                    (Marker { fill, look, found, level: None }, face.cloned())
                }
            };
            if name.as_str() != to.name {
                *name = SharedString::new(to.name);
            }
            Some(Standing { place: place.clone(), name: name.clone(), at, distance: frame.apart(here, frame.to_map(at)), marker, face })
        };
        let mut chosen = self.chosen.borrow_mut();
        let (first, nearby) = if let Some((place, _)) = draft {
            (Some(place), &[][..])
        } else {
            let by = (Settings { heightless, ..settings }, routed.clone());
            let nearby = chosen.around(frame, here, by, || {
                let pins = candidates(map, frame, marks.order(map, None), heightless);
                // Personal pins were filtered by `order`; the tracked pin stands even outside the radius.
                let shows = |place: &Place| Some(place) != routed.as_ref() && !matches!(place, Place::Map(index) if !listing.shows(*index));
                nearest_pins(frame, here, &settings, pins, shows)
            });
            (routed.as_ref(), nearby)
        };
        let mut names = self.pin_names.borrow_mut();
        names.resize_with(nearby.len() + usize::from(first.is_some()), SharedString::default);
        first.into_iter().chain(nearby).zip(names.iter_mut()).filter_map(|(place, name)| stand(place, name)).collect()
    }
}
