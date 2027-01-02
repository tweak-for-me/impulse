//! The user's calibration of a source map against one game's camera.

use std::{mem, sync::Arc};

use futures::{StreamExt, stream::BoxStream};
use model::{Camera, Frame, Locale, Map, MapOffer, Places, Point, Ref, Snapshot};
use serde::{Deserialize, Serialize};

use super::{File, OwnMaps, Owners, from_above, game_key};
use crate::{
    Registry,
    library::GameId,
    map::state::{delete, live, stamp, touch},
};

/// Closer samples replace one another: they give an unreliable scale.
const APART_METRES: f64 = 60.;
/// Places off by more than this share of the way between them: one of them must be wrong.
const LOOSE: f64 = 0.05;

/// Where on a map the user said they stood.
#[derive(Clone, Default, PartialEq)]
pub struct Told {
    pub places: Vec<Point>,
    /// The places do not fit together.
    pub loose: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Tie {
    #[serde(skip)]
    pub id: String,
    map: String,
    pub game: GameId,
    name: String,
    /// `Map::tied_to`: the game's key as it was tied first, which its pins' positions name, though the game's own moved.
    #[serde(default)]
    tied_to: String,
    axes: [usize; 3],
    mirrored: bool,
    metre: f64,
    places: Vec<([f64; 3], [f64; 2])>,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub deleted: bool,
}

fn tie_id(map: &str, game: &GameId) -> String {
    format!("{map}\n{}", game_key(game))
}

impl Tie {
    pub fn reset_id(&mut self) {
        self.id = tie_id(&self.map, &self.game);
        if self.tied_to.is_empty() {
            // Before tied_to was stored, picked games tagged their pins with the portable suffix.
            let (base, member) = self.game.anywhere();
            self.tied_to = format!("{}|{member}", self.game.picked_suffix().unwrap_or(base));
        }
    }

    pub fn is_sound(&self) -> bool {
        let finite = |(position, at): &([f64; 3], [f64; 2])| position.iter().chain(at).all(|at| at.is_finite());
        Frame::are_axes(self.axes) && self.metre.is_finite() && self.metre > 0. && self.places.iter().all(finite)
    }

    fn add_point(&mut self, camera: &Camera, at: Point) {
        (self.axes, self.mirrored) = from_above(camera);
        self.metre = camera.metre().into();
        let (axes, here) = (self.axes, camera.at.map(f64::from));
        let near = APART_METRES * self.metre;
        self.places.retain(|(old, drawn)| apart(axes, *old, here) >= near && *drawn != [at.x, at.y]);
        self.places.push((here, [at.x, at.y]));
    }

    fn frame(&self) -> Option<Frame> {
        if self.places.len() < 2 {
            return None;
        }
        let places: Vec<_> = self.places.iter().map(|&(position, [x, y])| (position, Point { x, y })).collect();
        let mut frame = Frame { metre: self.metre, ..Frame::laid(self.axes, self.mirrored, &places)? };
        // The last place is exact: the player's marker stays where it was just put.
        let (last, told) = places.last()?;
        let lies = frame.to_map(*last);
        frame.origin = Point { x: frame.origin.x + told.x - lies.x, y: frame.origin.y + told.y - lies.y };
        Some(frame)
    }

    fn told(&self) -> Told {
        let places: Vec<_> = self.places.iter().map(|&(_, [x, y])| Point { x, y }).collect();
        let between = |a: Point, b: Point| (a.x - b.x).hypot(a.y - b.y);
        let loose = self.frame().zip(places.last()).is_some_and(|(frame, last)| {
            let off = self.places.iter().zip(&places).map(|((position, _), told)| between(frame.to_map(*position), *told));
            let wide = places.iter().map(|place| between(*place, *last)).fold(0., f64::max);
            off.fold(0., f64::max) > wide * LOOSE
        });
        Told { places, loose }
    }
}

/// How far apart two places of the game lie across the plane.
fn apart([x, y, _]: [usize; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[x] - b[x]).hypot(a[y] - b[y])
}

impl File {
    // An exact tie, even a tombstone, takes priority over a portable match.
    fn tie(&self, owners: &Owners, map: &Ref) -> Option<&Tie> {
        let map = map.to_string();
        self.ties.iter().filter(|tie| tie.map == map && owners.includes(&tie.game)).min_by_key(|tie| !tie.game.same_anywhere(&owners.game))
    }

    fn calibrations(&self, owners: Owners, registry: &Registry, live_only: bool) -> impl Iterator<Item = (Ref, &Tie)> {
        let local: std::collections::HashSet<_> =
            self.ties.iter().filter(|tie| owners.imported.is_some() && tie.game == owners.game).map(|tie| &tie.map).collect();
        let matches = move |tie: &&Tie| {
            tie.game.same_anywhere(&owners.game) || owners.imported.as_ref() == Some(&tie.game) && !local.contains(&tie.map)
        };
        live(&self.ties).filter(matches).filter_map(move |tie| {
            let id = Ref::parse(&tie.map)?;
            (!OwnMaps::holds(&id) && registry.has(id.source()) && (!live_only || tie.frame().is_some())).then_some((id, tie))
        })
    }
}

/// A change to an untied source map, including removal of a user tie.
pub struct Calibration {
    tied_to: Option<String>,
    frame: Option<Frame>,
}

impl Calibration {
    pub fn apply(self, map: &mut Map) {
        // Only Trainer maps without a frame or positioned pins can have taken a tie.
        map.places = if self.tied_to.is_some() { Places::Camera } else { Places::Trainer };
        map.tied_to = self.tied_to;
        map.frame = self.frame;
    }
}

impl OwnMaps {
    /// None when the source places the player itself, or this copy is already current.
    pub fn calibration(&self, game: &GameId, id: &Ref, map: &Map) -> Option<Calibration> {
        let file = self.file.lock();
        let tie = file.tie(&self.owners(&file, game), id).filter(|tie| !tie.deleted);
        if map.tied_to.is_none() && (tie.is_none() || !map.untied()) {
            return None;
        }
        let tied_to = tie.map(|tie| tie.tied_to.clone());
        let frame = tie.and_then(Tie::frame);
        (map.tied_to != tied_to || map.frame != frame).then_some(Calibration { tied_to, frame })
    }

    /// None on a map the user does not tie.
    pub fn told(&self, game: &GameId, map: &Ref) -> Option<Told> {
        let file = self.file.lock();
        Some(file.tie(&self.owners(&file, game), map).filter(|tie| !tie.deleted)?.told())
    }

    /// Metres from the place told last to where the camera is.
    pub fn walked(&self, game: &GameId, map: &Ref, camera: &Camera) -> Option<f64> {
        let file = self.file.lock();
        let tie = file.tie(&self.owners(&file, game), map).filter(|tie| !tie.deleted)?;
        Some(apart(tie.axes, tie.places.last()?.0, camera.at.map(f64::from)) / tie.metre)
    }

    pub fn has_live_map(&self, game: &GameId, registry: &Registry) -> bool {
        let file = self.file.lock();
        let owners = self.owners(&file, game);
        live(&file.maps).any(|own| owners.includes(&own.game)) || file.calibrations(owners, registry, true).next().is_some()
    }

    /// The desktop keeps unfinished ties so the user can finish them.
    pub fn calibration_offers(&self, game: &GameId, registry: &Registry, live_only: bool) -> Vec<MapOffer> {
        let file = self.file.lock();
        file.calibrations(self.owners(&file, game), registry, live_only)
            // A saved revision would keep an old source copy fresh forever.
            .map(|(id, tie)| MapOffer { id, name: tie.name.clone(), thumbnail: None, revision: None })
            .collect()
    }

    pub fn start_calibration(&self, game: &GameId, offer: &MapOffer) {
        let mut file = self.file.lock();
        let existing = file.tie(&self.owners(&file, game), &offer.id);
        let game = existing.map_or_else(|| game.clone(), |tie| tie.game.clone());
        let map = offer.id.to_string();
        let mut tie = Tie {
            id: tie_id(&map, &game),
            map,
            name: offer.name.clone(),
            tied_to: game_key(&game),
            game,
            axes: [0, 1, 2],
            mirrored: false,
            metre: 1.,
            places: Vec::new(),
            updated: stamp(0),
            deleted: false,
        };
        file.edit(|file| match file.ties.iter_mut().find(|had| had.id == tie.id) {
            Some(had) => {
                (tie.updated, tie.tied_to) = (stamp(had.updated), mem::take(&mut had.tied_to));
                *had = tie;
            }
            None => {
                file.remember_pick(&tie.game);
                file.ties.push(tie);
            }
        });
    }

    pub fn add_point(&self, game: &GameId, map: &Ref, camera: &Camera, at: Point) {
        self.edit_tie(game, map, |tie| tie.add_point(camera, at));
    }

    /// The place told as `from` was at `to`.
    pub fn move_point(&self, game: &GameId, map: &Ref, from: Point, to: Point) {
        self.edit_tie(game, map, |tie| {
            // Two places at one point give no scale.
            let free = tie.places.iter().all(|(_, drawn)| *drawn != [to.x, to.y]);
            if let Some((_, drawn)) = tie.places.iter_mut().find(|(_, drawn)| free && *drawn == [from.x, from.y]) {
                *drawn = [to.x, to.y];
            }
        });
    }

    fn edit_tie(&self, game: &GameId, map: &Ref, change: impl FnOnce(&mut Tie)) {
        let mut file = self.file.lock();
        let Some(id) = file.tie(&self.owners(&file, game), map).filter(|tie| !tie.deleted).map(|tie| tie.id.clone()) else { return };
        file.edit(|file| touch(&mut file.ties, &id, change));
    }

    /// Whether it was tied.
    pub fn untie(&self, game: &GameId, map: &Ref) -> bool {
        let mut file = self.file.lock();
        let Some(id) = file.tie(&self.owners(&file, game), map).filter(|tie| !tie.deleted).map(|tie| tie.id.clone()) else { return false };
        file.edit(|file| delete(&mut file.ties, &id));
        true
    }

    pub fn load(
        self: &Arc<Self>,
        registry: &Registry,
        game: Option<&GameId>,
        offer: &MapOffer,
        locale: &Locale,
    ) -> BoxStream<'static, Snapshot<Map>> {
        let (own, game, id) = (self.clone(), game.cloned(), offer.id.clone());
        let calibrate = move |mut map: Map| {
            if let Some(change) = game.as_ref().and_then(|game| own.calibration(game, &id, &map)) {
                change.apply(&mut map);
            }
            map
        };
        registry
            .map(offer, locale)
            .map(move |snapshot| match snapshot {
                Snapshot::Cached(map) => Snapshot::Cached(map.map(&calibrate)),
                Snapshot::Fresh(map) => Snapshot::Fresh(map.map(&calibrate)),
            })
            .boxed()
    }
}

#[cfg(test)]
mod tests;
