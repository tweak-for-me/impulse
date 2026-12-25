use std::{cell::OnceCell, io, rc::Rc, task::Poll};

use anyhow::{Result, ensure};
use model::{Level, Map, Point, Text};
use rustc_hash::FxHashMap;

use super::{MapCategory, MapGroup, MapIcon, MapLabel, MapPin, MapRegion, MapScene, MapSet, SCENE_BYTES};
use crate::map::{
    Content, PinRef, Place,
    state::{Face, Layers, pack_of},
};

const MOST_PINS: usize = 100_000;
const MOST_GROUPS: usize = 4096;
const MOST_SETS: usize = 8;
const MOST_LABELS: usize = 20_000;
const MOST_REGIONS: usize = 10_000;
const MOST_VERTICES: usize = 2_000_000;

/// The local half of one scene. Only the scene itself crosses the wire.
pub struct MapIndex {
    map: Rc<Map>,
    pub(super) places: Vec<(Place, u64)>,
    pub(super) local_media: bool,
    icons: Vec<Face>,
    /// What the scene's groups and hidden places were made of: a list of this scene lists by them.
    pub(super) layers: Rc<Layers>,
    /// The map's region at each of the scene's.
    pub(super) regions: Vec<usize>,
    pub(super) handles: OnceCell<FxHashMap<Place, u32>>,
}

#[derive(Default)]
struct Icons {
    faces: Vec<Face>,
    handles: FxHashMap<Face, u32>,
}

impl Icons {
    fn handle(&mut self, face: Option<&Face>) -> Option<u32> {
        let face = face?;
        if let Some(&handle) = self.handles.get(face) {
            return Some(handle);
        }
        let handle = self.faces.len() as u32;
        self.handles.insert(face.clone(), handle);
        self.faces.push(face.clone());
        Some(handle)
    }
}

impl MapIndex {
    pub async fn build(
        content: &Content,
        name: String,
        local_media: bool,
        translate: impl Fn(&Text) -> String,
    ) -> Result<(Self, MapScene, String)> {
        let map = content.map();
        let saved = content.saved();
        ensure!(
            map.tile_sets.len() <= MOST_SETS && map.labels.len() <= MOST_LABELS && map.regions.len() <= MOST_REGIONS,
            "too many map layers"
        );
        ensure!(map.categories.len() + saved.categories().take(MOST_GROUPS + 1).count() <= MOST_GROUPS, "too many categories");
        let groups = map.categories.iter().map(|category| category.groups.len()).sum::<usize>();
        ensure!(groups + saved.groups().take(MOST_GROUPS + 1).count() <= MOST_GROUPS, "too many groups");
        let layers = Rc::new(Layers::for_listing(map, saved));
        let mut budget = Budget(SCENE_BYTES);
        budget.take(name.len())?;
        let sets = tile_sets(map, translate, &mut budget)?;
        let mut icons = Icons::default();
        let categories = categories(&layers, &mut icons, &mut budget)?;
        let mut batch = Batch::default();
        let labels = labels(map, &mut budget, &mut batch).await?;
        let (regions, kept) = regions(map, &mut batch).await?;
        let (index, pins, progress) = Self::pins(content, layers, kept, &categories, icons, local_media, &mut budget).await?;
        let icons = index.icons.iter().map(|face| icon_kind(map, face)).collect();
        let scene = MapScene { name, background: map.background, sets, categories, icons, pins, labels, regions };
        Ok((index, scene, progress))
    }

    async fn pins(
        content: &Content,
        layers: Rc<Layers>,
        regions: Vec<usize>,
        categories: &[MapCategory],
        mut icons: Icons,
        local_media: bool,
        budget: &mut Budget,
    ) -> Result<(Self, Vec<MapPin>, String)> {
        let mut found = Bits::default();
        let mut pins = Vec::new();
        let mut places = Vec::new();
        let mut batch = Batch::default();
        for (place, entry) in content.pins() {
            batch.step().await;
            ensure!(pins.len() < MOST_PINS, "too many map pins");
            let pin = match entry {
                PinRef::Map(pin) => {
                    let group = &categories[pin.group.0].groups[pin.group.1];
                    MapPin {
                        at: point(pin.at)?,
                        name: budget.text(&pin.name)?,
                        group: Some(pin.group),
                        color: group.color,
                        icon: group.icon,
                        above: pin.level.map(|level| level == Level::Above),
                        mine: false,
                    }
                }
                PinRef::Mine(pin) => MapPin {
                    at: point(crate::map::plane(pin.at))?,
                    name: budget.text(&pin.name)?,
                    group: layers.group_of(pin),
                    color: layers.color_of(pin),
                    icon: icons.handle(layers.face_of(pin)),
                    above: None,
                    mine: pack_of(&pin.id).is_none(),
                },
            };
            if entry.progress(content.saved()).1 {
                found.set(pins.len());
            }
            pins.push(pin);
            places.push((place, entry.stamp()));
        }
        let index = Self { map: content.map().clone(), places, local_media, icons: icons.faces, layers, regions, handles: OnceCell::new() };
        let found = found.encode(pins.len());
        Ok((index, pins, found))
    }

    pub fn tile(&self, set: u32, z: u8, x: u32, y: u32) -> Option<String> {
        let tiles = &self.map.tile_sets.get(set as usize)?.tiles;
        if z > model::Tiles::MAX_ZOOM || x >= 1 << z || y >= 1 << z || !tiles.covers(z, x, y) {
            return None;
        }
        Some(tiles.url(z, x, y))
    }

    pub fn icon(&self, handle: u32) -> Option<&Face> {
        self.icons.get(handle as usize)
    }

    pub fn handle(&self, place: &Place) -> Option<u32> {
        self.handles
            .get_or_init(|| self.places.iter().enumerate().map(|(i, (place, _))| (place.clone(), i as u32)).collect())
            .get(place)
            .copied()
    }

    pub fn place(&self, content: &Content, handle: u32) -> Option<&Place> {
        Some(self.resolve(content, handle)?.0)
    }

    /// Whether `content` is of the map this scene was made from: a handle means nothing in another.
    fn is_of(&self, content: &Content) -> bool {
        Rc::ptr_eq(&self.map, content.map())
    }

    pub(super) fn resolve<'a>(&self, content: &'a Content, handle: u32) -> Option<(&Place, PinRef<'a>)> {
        if !self.is_of(content) {
            return None;
        }
        let (place, stamp) = self.places.get(handle as usize)?;
        let pin = content.resolve(place)?;
        (pin.stamp() == *stamp).then_some((place, pin))
    }

    /// Only for a committed note: the pin's stamp changed, but none of its scene fields did.
    pub fn refresh_note(&mut self, content: &Content, id: &Rc<str>) -> Option<()> {
        if !self.is_of(content) {
            return None;
        }
        let handle = self.handle(&Place::Mine(id.clone()))?;
        self.places[handle as usize].1 = content.saved().pin(id)?.updated;
        Some(())
    }

    /// A changed or hidden place needs a new scene; never shift the remaining handles.
    pub async fn progress(&self, content: &Content) -> Option<String> {
        if !self.is_of(content) {
            return None;
        }
        let mut found = Bits::default();
        let mut expected = self.places.iter();
        let mut batch = Batch::default();
        for (handle, (place, pin)) in content.pins().enumerate() {
            batch.step().await;
            if expected.next()? != &(place, pin.stamp()) {
                return None;
            }
            if pin.progress(content.saved()).1 {
                found.set(handle);
            }
        }
        expected.next().is_none().then(|| found.encode(self.places.len()))
    }
}

// The snapshot contains Rc pins. Yield between batches so a newer revision can cancel this projection.
#[derive(Default)]
struct Batch(usize);

impl Batch {
    async fn step(&mut self) {
        self.0 += 1;
        if self.0 == 2048 {
            self.0 = 0;
            let mut yielded = false;
            std::future::poll_fn(|cx| {
                if yielded {
                    return Poll::Ready(());
                }
                yielded = true;
                cx.waker().wake_by_ref();
                Poll::Pending
            })
            .await;
        }
    }
}

fn tile_sets(map: &Map, translate: impl Fn(&Text) -> String, budget: &mut Budget) -> Result<Vec<MapSet>> {
    map.tile_sets
        .iter()
        .map(|set| {
            let name = translate(&set.name);
            budget.take(name.len())?;
            let tiles = &set.tiles;
            let bounds = match tiles.bounds {
                Some([low, high]) => Some([point(low)?, point(high)?]),
                None => None,
            };
            Ok(MapSet { name, size: tiles.size, min: tiles.min_zoom, max: tiles.max_zoom, bounds })
        })
        .collect()
}

/// The listing's categories, each group's face given a handle in `icons`.
fn categories(layers: &Layers, icons: &mut Icons, budget: &mut Budget) -> Result<Vec<MapCategory>> {
    layers
        .categories
        .iter()
        .map(|category| {
            let groups = category
                .groups
                .iter()
                .map(|group| Ok(MapGroup { name: budget.text(&group.name)?, color: group.color, icon: icons.handle(group.face.as_ref()) }))
                .collect::<Result<_>>()?;
            Ok(MapCategory { name: budget.text(&category.name)?, groups })
        })
        .collect()
}

async fn labels(map: &Map, budget: &mut Budget, batch: &mut Batch) -> Result<Vec<MapLabel>> {
    let mut labels = Vec::with_capacity(map.labels.len());
    for label in &map.labels {
        batch.step().await;
        ensure!(label.size.is_finite() && finite(label.zoom), "invalid map label");
        labels.push(MapLabel {
            text: budget.text(&label.text)?,
            at: point(label.at)?,
            color: label.color,
            size: label.size,
            zoom: label.zoom,
        });
    }
    Ok(labels)
}

/// The regions with a ring to draw, and the map's region at each: a ring of fewer than three points is left out.
async fn regions(map: &Map, batch: &mut Batch) -> Result<(Vec<MapRegion>, Vec<usize>)> {
    let mut regions = Vec::new();
    let mut kept = Vec::new();
    let mut vertices = Budget(MOST_VERTICES);
    for (at, region) in map.regions.iter().enumerate() {
        let mut outlines = Vec::new();
        for ring in &region.outlines {
            batch.step().await;
            if ring.len() < 3 {
                continue;
            }
            vertices.take(ring.len())?;
            let mut outline = Vec::with_capacity(ring.len());
            for &at in ring {
                batch.step().await;
                outline.push(point(at)?);
            }
            outlines.push(outline);
        }
        if outlines.is_empty() {
            continue;
        }
        ensure!(region.thickness.is_finite() && finite(region.zoom), "invalid map region");
        kept.push(at);
        regions.push(MapRegion { color: region.color, thickness: region.thickness, zoom: region.zoom, outlines });
    }
    Ok((regions, kept))
}

/// How the panel draws an icon handle's face.
fn icon_kind(map: &Map, face: &Face) -> MapIcon {
    match *face {
        Face::Mine(_) => MapIcon::Local,
        Face::Map((category, group)) => match &map.categories[category].groups[group].icon {
            Some(model::Icon::Glyph(_)) => MapIcon::Glyph,
            _ => MapIcon::Picture,
        },
    }
}

fn finite((low, high): (f32, f32)) -> bool {
    low.is_finite() && high.is_finite()
}

fn point(at: Point) -> Result<(f64, f64)> {
    ensure!(at.x.is_finite() && at.y.is_finite(), "invalid map point");
    Ok((at.x, at.y))
}

struct Budget(usize);

impl Budget {
    fn take(&mut self, count: usize) -> Result<()> {
        ensure!(count <= self.0, "map too large");
        self.0 -= count;
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<String> {
        self.take(text.len())?;
        Ok(text.to_owned())
    }
}

impl MapScene {
    pub fn encode(&self) -> Result<Vec<u8>> {
        encode(self, SCENE_BYTES)
    }
}

#[derive(Default)]
pub(super) struct Bits(Vec<u8>);

impl Bits {
    pub(super) fn set(&mut self, handle: usize) {
        let byte = handle / 8;
        if byte >= self.0.len() {
            self.0.resize(byte + 1, 0);
        }
        self.0[byte] |= 1 << (handle % 8);
    }

    pub(super) fn encode(mut self, len: usize) -> String {
        use base64::{Engine, engine::general_purpose::STANDARD};
        self.0.resize(len.div_ceil(8), 0);
        STANDARD.encode(self.0)
    }
}

/// Stop at the wire limit even if JSON escaping expands the input.
pub(crate) fn encode(value: &impl serde::Serialize, limit: usize) -> Result<Vec<u8>> {
    struct Body(Vec<u8>, usize);
    impl io::Write for Body {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() > self.1 - self.0.len() {
                return Err(io::Error::other("map too large"));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut body = Body(Vec::new(), limit);
    serde_json::to_writer(&mut body, value)?;
    Ok(body.0)
}
