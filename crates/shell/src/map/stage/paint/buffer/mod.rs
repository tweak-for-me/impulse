//! One immutable stream per open stage. Built-ins are Y-sorted; packs and personal pins keep their paint order.

mod order;
#[cfg(test)]
mod tests;

use std::{ops::Range, rc::Rc, sync::Arc};

use client::map::state::Face;
use gpui_kit::{App, Bounds, DevicePixels, Pixels, RenderImage, SpriteBuffer, SpriteInstance, Window, size};
use model::{Map, Point};
use rustc_hash::FxHashMap as HashMap;

use self::order::Layer;
use super::marker::{Sprite, appearance, corner};
use crate::map::{
    board::{Board, Marks, Place, plane},
    markers::{GroupIcon, Look, Marker, MarkerPalette, SIZE, TIP},
    stage::{
        Stage,
        camera::{Camera, Pixel},
        pins::{self, Grouping},
    },
};

type Style = (Marker, Option<Face>);

pub(in crate::map::stage) struct Snapshot {
    device: f32,
    palette: MarkerPalette,
    dirty: bool,
    apart: bool,
    // Remember declined uploads across camera moves.
    batch: Option<Batch>,
}

pub(super) struct Batch {
    buffer: SpriteBuffer,
    styles: Vec<Style>,
    pending: Vec<Slot>,
    inactive: Vec<Slot>,
    pins: Layer,
    marks: Layer,
}

struct Slot {
    id: usize,
    left: f32,
    right: f32,
    // Y-sorted independently of paint order. Released when the image is final.
    indices: Vec<usize>,
    visible: Vec<usize>,
    waiting: bool,
    only_marks: bool,
}

impl Snapshot {
    pub(in crate::map::stage) fn invalidate(&mut self) {
        self.dirty = true;
    }

    pub(in crate::map::stage) fn wake_icons(&mut self) {
        if let Some(batch) = &mut self.batch {
            for slot in &mut batch.pending {
                slot.waiting = false;
            }
        }
    }

    pub(super) fn get(held: Option<Self>, map: &Map, marks: &Marks, board: &Board, palette: MarkerPalette, device: f32) -> Self {
        held.filter(|s| s.device == device && s.palette == palette).unwrap_or_else(|| Self {
            device,
            palette,
            dirty: true,
            apart: false,
            batch: Batch::new(map, marks, board, device),
        })
    }

    pub(super) fn singles(&self, map: &Map, board: &Board) -> Option<Vec<pins::Marker>> {
        let batch = self.batch.as_ref()?;
        let listing = board.listing(map);
        Some(
            batch
                .pins
                .places
                .iter()
                .filter_map(|place| {
                    let Place::Map(pin) = *place else { unreachable!() };
                    let point = &map.pins[pin];
                    listing.shows(pin).then(|| pins::Marker { at: point.at, pin, count: 1, found: board.saved.found(&point.id) })
                })
                .collect(),
        )
    }
}

impl Batch {
    fn new(map: &Map, marks: &Marks, board: &Board, device: f32) -> Option<Self> {
        // The position stream is bounded to 1 MiB, including disabled packs.
        let count =
            map.pins.len() + board.saved.packs().iter().map(|pack| pack.pins().len()).sum::<usize>() + board.saved.my_pins().count();
        if !(256..=65_536).contains(&count) {
            return None;
        }
        let mut slots = HashMap::default();
        let mut styles = Vec::new();
        let mut pending = Vec::new();
        let mut points = Vec::with_capacity(count);
        let mut add = |at: Point, style: Style| {
            let x = at.x as f32;
            let id = *slots.entry(style).or_insert_with_key(|style| {
                let id = styles.len();
                styles.push(style.clone());
                let only_marks = points.len() >= map.pins.len();
                pending.push(Slot { id, left: x, right: x, indices: Vec::new(), visible: Vec::new(), waiting: false, only_marks });
                id
            });
            let cell = &mut pending[id];
            cell.indices.push(points.len());
            cell.left = cell.left.min(x);
            cell.right = cell.right.max(x);
            points.push(SpriteInstance { position: [x, at.y as f32], slot: id as u32, id: points.len() as u32 });
        };
        let mut sorted: Vec<_> = (0..map.pins.len()).collect();
        sorted.sort_by(|&a, &b| map.pins[a].at.y.total_cmp(&map.pins[b].at.y));
        let pins = Layer::new(
            0,
            sorted.into_iter().map(|i| {
                let pin = &map.pins[i];
                add(pin.at, appearance(map, i, board.saved.found(&pin.id), Look::Plain));
                Place::Map(i)
            }),
        );
        let marks = Layer::new(
            map.pins.len(),
            marks.inventory(map).map(|(mark, fill, face, found)| {
                add(plane(mark.at), (Marker { fill, look: Look::Plain, found, level: None }, face));
                Place::Mine(mark.id.clone())
            }),
        );
        for slot in &mut pending {
            slot.indices.sort_by(|&a, &b| points[a].position[1].total_cmp(&points[b].position[1]));
        }
        let (w, h) = Look::Plain.pixels(device);
        let buffer = SpriteBuffer::new(points, size(DevicePixels(w as i32), DevicePixels(h as i32)), styles.len())?;
        Some(Self { buffer, styles, pending, inactive: Vec::new(), pins, marks })
    }

    fn refresh(&mut self, singles: Option<&[pins::Marker]>, marks: Option<&Marks>) {
        let styles = &self.styles;
        if let Some(pins) = singles {
            let current = pins.iter().map(|m| (Place::Map(m.pin), m.found));
            self.pins.reconcile(&mut self.buffer, current, |found, instance| styles[instance.slot as usize].0.found == found);
        }
        if let Some(marks) = marks {
            let current = marks.order(None).map(|pin| (Place::Mine(pin.id.clone()), pin));
            self.marks.reconcile(&mut self.buffer, current, |pin, instance| {
                let (fill, face, found) = marks.appearance(pin);
                let (style, icon) = &styles[instance.slot as usize];
                instance.position == [pin.at.0 as f32, pin.at.1 as f32]
                    && style.fill == fill
                    && style.found == found
                    && icon.as_ref() == face
            });
        }
        let show_pins = singles.is_some() && self.pins.retained();
        let show_marks = self.marks.retained();
        self.pending.append(&mut self.inactive);
        self.inactive.extend(self.pending.extract_if(.., |slot| {
            if marks.is_some() || !slot.only_marks {
                slot.waiting = false;
                slot.visible.clear();
                slot.visible.extend(slot.indices.iter().copied().filter(|&i| {
                    let active = if i < self.marks.range.start { show_pins } else { show_marks };
                    active && self.buffer.is_visible(i)
                }));
            }
            slot.visible.is_empty()
        }));
    }

    pub(super) fn retains_pins(&self) -> bool {
        self.pins.retained()
    }

    pub(super) fn retains_marks(&self) -> bool {
        self.marks.retained()
    }

    /// Only unresolved, visible styles need an exact intersection test.
    fn fill(
        &mut self,
        camera: Camera,
        area: Pixel,
        device: f32,
        mut image: impl FnMut(&Style) -> Option<(Arc<RenderImage>, bool)>,
    ) -> bool {
        // One extra pixel per edge covers CPU f64 vs shader f32 rounding.
        let pad = 2. / f64::from(device);
        let area = (area.0 + pad, area.1 + pad);
        let (dx, dy) = camera.reach((area.0 + SIZE.0 * 2., area.1 + SIZE.1 * 2.));
        let mut valid = true;
        self.pending.retain_mut(|slot| {
            if slot.waiting || f64::from(slot.left) > camera.center.x + dx || f64::from(slot.right) < camera.center.x - dx {
                return true;
            }
            let points = self.buffer.instances();
            let y = |i: usize| f64::from(points[i].position[1]);
            let start = slot.visible.partition_point(|&i| y(i) < camera.center.y - dy);
            let visible = slot.visible[start..].iter().take_while(|&&i| y(i) <= camera.center.y + dy).any(|&i| {
                let [x, y] = points[i].position.map(f64::from);
                (x - camera.center.x).abs() <= dx && corner(camera.to_view(Point { x, y }, area), Look::Plain, area, device).is_some()
            });
            if !visible {
                return true;
            }
            let Some((image, loading)) = image(&self.styles[slot.id]) else { return false };
            valid &= self.buffer.set_image(slot.id as u32, image);
            slot.waiting = loading;
            loading
        });
        valid
    }

    fn band(&self, camera: Camera, area: Pixel) -> Range<usize> {
        let (_, dy) = camera.reach((area.0 + SIZE.0 * 2., area.1 + SIZE.1 * 2.));
        let pins = &self.buffer.instances()[self.pins.range.clone()];
        let start = pins.partition_point(|p| f64::from(p.position[1]) < camera.center.y - dy);
        let end = pins.partition_point(|p| f64::from(p.position[1]) <= camera.center.y + dy);
        start..end
    }
}

impl Snapshot {
    pub(super) fn decline(&mut self) {
        self.batch = None;
    }

    pub(super) fn prepare(&mut self, stage: &mut Stage, camera: Camera, marks: &Marks, cx: &App) -> Option<&mut Batch> {
        // Keep f64 for subpixel precision at extreme zoom.
        if camera.span * f64::from(self.device) > 2_097_152. {
            return None;
        }
        let batch = self.batch.as_mut()?;
        let board = stage.board.read(cx);
        let singles = match &stage.shown.markers {
            Some((Grouping::Apart, pins)) => Some(pins.as_slice()),
            _ => None,
        };
        if self.dirty || self.apart != singles.is_some() {
            batch.refresh(singles, self.dirty.then_some(marks));
            self.apart = singles.is_some();
            self.dirty = false;
        }
        if !batch.fill(camera, stage.size(), self.device, |(style, face)| {
            let icon = board.icon(face.as_ref(), cx);
            let image = stage.images.marker(*style, icon, self.device, self.palette, cx)?;
            let retry = matches!(icon, GroupIcon::Pending) || matches!((face, icon), (Some(Face::Mine(_)), GroupIcon::Default));
            Some((image, retry))
        }) {
            self.decline();
        }
        self.batch.as_mut()
    }
}

impl Batch {
    pub(super) fn draw_pins(&mut self, stage: &mut Stage, map: &Map, lifted: [Option<usize>; 2], frame: &mut Frame, cx: &App) {
        let range = self.band(frame.camera, stage.size());
        let board = stage.board.read(cx);
        let mut sprites = stage.sprites(frame.palette, frame.window, cx);
        let (camera, area) = (frame.camera, frame.area);
        let hidden = lifted.map(|pin| pin.map(Place::Map));
        self.pins.paint(&mut self.buffer, frame, range, hidden, [None, None], |place| {
            let Place::Map(i) = *place else { return None };
            let pin = &map.pins[i];
            sprites.pin(map, i, camera.to_view(pin.at, area), board.saved.found(&pin.id), Look::Plain)
        });
    }

    pub(super) fn draw_marks(
        &mut self,
        frame: &mut Frame,
        open: Option<Rc<str>>,
        transient: [Option<Rc<str>>; 2],
        mut sprite: impl FnMut(&str) -> Option<Sprite>,
    ) {
        let hidden = [open.map(Place::Mine), None];
        let transient = transient.map(|id| id.map(Place::Mine));
        self.marks.paint(&mut self.buffer, frame, self.marks.range.clone(), hidden, transient, |place| {
            let Place::Mine(id) = place else { return None };
            sprite(id)
        });
    }
}

pub(super) struct Frame<'a> {
    pub bounds: Bounds<Pixels>,
    pub area: Pixel,
    pub camera: Camera,
    pub palette: MarkerPalette,
    pub window: &'a mut Window,
    pub declined: bool,
}
