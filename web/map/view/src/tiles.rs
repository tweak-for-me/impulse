use std::{collections::HashMap, io::Cursor, sync::Arc, time::Duration};

use gpui::{Bounds, Pixels, RenderImage, TransformationMatrix, Window, point, px, radians};
use image::{DynamicImage, Frame, ImageDecoder, RgbaImage, codecs::jpeg::JpegDecoder};
use web_time::Instant;

use crate::{
    Stats,
    camera::{Camera, Pixel},
    fixture::{MAX_LEVEL, SIDE, TILE, Tile},
};

const IN_FLIGHT: usize = 4;
const KEEP: usize = 64;
const DECODE_PER_FRAME: usize = 2;

impl Tile {
    fn parent(self) -> Option<Self> {
        match self {
            Self::Part(z, x, y) if z > 0 => Some(Self::Part(z - 1, x / 2, y / 2)),
            _ => None,
        }
    }

    fn bounds(self, camera: Camera, area: Pixel, origin: gpui::Point<Pixels>) -> Bounds<Pixels> {
        let (z, x, y) = match self {
            Self::Part(z, x, y) => (z, x, y),
            Self::Whole => (0, 0, 0),
        };
        let [l, t, r, b] = camera.tile(z, x, y, area);
        let corner = |x, y| origin + point(px(x as f32), px(y as f32));
        Bounds::from_corners(corner(l, t), corner(r, b))
    }
}

enum State {
    Loading(usize),
    Bytes(Vec<u8>),
    Ready(Arc<RenderImage>),
    Waiting(usize),
    Retry(usize),
    Invalid,
}

struct Entry {
    used: u32,
    state: State,
}

pub(crate) struct Tiles {
    whole: bool,
    cache: HashMap<Tile, Entry>,
    wanted: Vec<Tile>,
    loading: usize,
}

impl Tiles {
    pub fn new(whole: bool) -> Self {
        Self { whole, cache: HashMap::new(), wanted: Vec::new(), loading: 0 }
    }

    pub fn images(&self) -> impl Iterator<Item = &Arc<RenderImage>> {
        self.cache.values().filter_map(|entry| match &entry.state {
            State::Ready(image) => Some(image),
            _ => None,
        })
    }

    fn request(&mut self, key: Tile, frame: u32) -> bool {
        if self.loading == IN_FLIGHT {
            return false;
        }
        let attempt = match self.cache.get(&key).map(|entry| &entry.state) {
            None => 0,
            Some(State::Retry(attempt)) => *attempt,
            _ => return false,
        };
        self.cache.insert(key, Entry { used: frame, state: State::Loading(attempt) });
        self.loading += 1;
        true
    }

    pub fn complete(&mut self, key: Tile, bytes: Option<Vec<u8>>, stats: &mut Stats) -> Option<Duration> {
        self.loading -= 1;
        let entry = self.cache.get_mut(&key).expect("in-flight tiles stay in the cache");
        let State::Loading(attempt) = entry.state else { unreachable!() };
        if let Some(bytes) = bytes {
            entry.state = State::Bytes(bytes);
        } else if let Some(delay) = [250, 1000, 5000].get(attempt) {
            entry.state = State::Waiting(attempt + 1);
            stats.retries += 1;
            return Some(Duration::from_millis(*delay));
        } else {
            entry.state = State::Invalid;
            stats.errors += 1;
        }
        None
    }

    pub fn wake(&mut self, key: Tile, frame: u32) -> bool {
        let Some(entry) = self.cache.get_mut(&key) else { return false };
        let State::Waiting(attempt) = entry.state else { return false };
        entry.state = State::Retry(attempt);
        entry.used == frame
    }

    fn viewport(&mut self, camera: Camera, area: Pixel) {
        self.wanted.clear();
        if self.whole {
            self.wanted.push(Tile::Whole);
            return;
        }
        let z = camera.level(TILE as f64, &(0..=MAX_LEVEL));
        let (columns, rows) = camera.tiles(z, area);
        let mid = ((columns.start() + columns.end()) / 2, (rows.start() + rows.end()) / 2);
        for y in rows {
            for x in columns.clone() {
                if camera.sees(z, x, y, area) {
                    self.wanted.push(Tile::Part(z, x, y));
                }
            }
        }
        self.wanted.sort_unstable_by_key(|key| match key {
            Tile::Part(_, x, y) => x.abs_diff(mid.0).pow(2) + y.abs_diff(mid.1).pow(2),
            _ => 0,
        });
    }

    pub fn paint(&mut self, camera: Camera, bounds: Bounds<Pixels>, stats: &mut Stats, window: &mut Window, mut request: impl FnMut(Tile)) {
        let area = crate::area(bounds);
        self.viewport(camera, area);
        let fallback = Tile::Part(0, 0, 0);
        let mut budget = DECODE_PER_FRAME;
        let mut deferred = false;
        let mut pending = 0;
        let mut failed = 0;
        let turn = TransformationMatrix::unit()
            .translate(bounds.center().scale(window.scale_factor()))
            .rotate(radians(camera.angle() as f32))
            .translate(bounds.center().scale(-window.scale_factor()));
        let wanted = std::mem::take(&mut self.wanted);
        let backdrop = (!self.whole && wanted.first() != Some(&fallback)).then_some(fallback);
        for key in backdrop.into_iter().chain(wanted.iter().copied()) {
            if self.request(key, stats.frames) {
                request(key);
            }
            if let Some(entry) = self.cache.get_mut(&key) {
                entry.used = stats.frames;
                if let State::Bytes(bytes) = &entry.state {
                    if budget > 0 {
                        budget -= 1;
                        entry.state = decode(key, bytes, stats).map_or_else(
                            || {
                                stats.errors += 1;
                                State::Invalid
                            },
                            State::Ready,
                        );
                    } else {
                        deferred = true;
                    }
                }
                match entry.state {
                    State::Ready(_) => {}
                    State::Invalid => failed += 1,
                    _ => pending += 1,
                }
            } else {
                pending += 1;
            }
            if Some(key) == backdrop {
                continue;
            }
            let part = key.bounds(camera, area, bounds.origin);
            let mut source = Some(key);
            while let Some(from) = source {
                if let Some(Entry { used, state: State::Ready(image) }) = self.cache.get_mut(&from) {
                    *used = stats.frames;
                    let full = from.bounds(camera, area, bounds.origin);
                    let padded = full.dilate(full.size.width / (image.size(0).width.0 - 2) as f32);
                    let start = Instant::now();
                    if window.paint_image_transformed(part.intersect(&full), padded, image.clone(), 0, turn).is_err() {
                        failed += 1;
                        stats.errors += 1;
                    }
                    stats.paint_ms += start.elapsed().as_secs_f64() * 1000.;
                    break;
                }
                source = from.parent();
            }
        }
        self.wanted = wanted;
        if deferred {
            window.request_animation_frame();
        }
        if self.cache.len() > KEEP {
            self.cache.retain(|_, entry| {
                if entry.used == stats.frames || matches!(entry.state, State::Loading(_) | State::Waiting(_)) {
                    return true;
                }
                if let State::Ready(image) = &entry.state {
                    let _ = window.drop_image(image.clone());
                }
                false
            });
        }
        stats.pending = pending;
        stats.loading = self.loading;
        stats.failed = failed;
        stats.cached = self.cache.len();
    }
}

fn decode(key: Tile, bytes: &[u8], stats: &mut Stats) -> Option<Arc<RenderImage>> {
    let start = Instant::now();
    let side = if key == Tile::Whole { SIDE } else { TILE } as u32;
    let decoder = JpegDecoder::new(Cursor::new(bytes)).ok()?;
    if decoder.dimensions() != (side, side) {
        return None;
    }
    let rgb = DynamicImage::from_decoder(decoder).ok()?.into_rgb8();
    stats.decode_ms += start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    // A duplicate edge texel keeps the atlas sampler out of neighboring tiles.
    let padded = RgbaImage::from_fn(side + 2, side + 2, |x, y| {
        let edge = |v: u32| v.clamp(1, side) - 1;
        let [r, g, b] = rgb.get_pixel(edge(x), edge(y)).0;
        image::Rgba([b, g, r, 255])
    });
    stats.pad_ms += start.elapsed().as_secs_f64() * 1000.;
    stats.decoded += 1;
    Some(Arc::new(RenderImage::new([Frame::new(padded)])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::Point;

    #[test]
    fn requests_are_bounded_and_coalesced_even_across_view_changes() {
        let mut tiles = Tiles::new(false);
        let camera = Camera::new(Point { x: 0.5, y: 0.5 }, 4608., 0.6);
        tiles.viewport(camera, (390., 844.));
        assert!((5..32).contains(&tiles.wanted.len()));
        let keys = tiles.wanted.clone();
        for &key in &keys[..IN_FLIGHT] {
            assert!(tiles.request(key, 0));
            assert!(!tiles.request(key, 1));
        }
        assert!(!tiles.request(keys[IN_FLIGHT], 1));
        tiles.viewport(Camera::new(camera.center, 512., 0.), (390., 844.));
        assert!(!tiles.wanted.contains(&keys[0]));
        let mut stats = Stats::default();
        assert_eq!(tiles.complete(keys[0], None, &mut stats), Some(Duration::from_millis(250)));
        assert!(!tiles.request(keys[0], 2));
        assert!(tiles.request(tiles.wanted[0], 2));
        assert_eq!(tiles.loading, IN_FLIGHT);
        assert!(!tiles.wake(keys[0], 2));
    }

    #[test]
    fn a_failed_visible_request_releases_its_slot_and_retries_only_three_times() {
        let mut tiles = Tiles::new(false);
        let mut stats = Stats::default();
        let key = Tile::Part(0, 0, 0);
        for ms in [250, 1000, 5000] {
            assert!(tiles.request(key, 1));
            assert_eq!(tiles.complete(key, None, &mut stats), Some(Duration::from_millis(ms)));
            assert_eq!(tiles.loading, 0);
            assert!(!tiles.request(key, 1));
            assert!(tiles.wake(key, 1));
        }
        assert!(tiles.request(key, 1));
        assert_eq!(tiles.complete(key, None, &mut stats), None);
        assert_eq!((stats.retries, stats.errors), (3, 1));
        assert!(!tiles.request(key, 2));
    }

    #[test]
    fn a_tile_must_match_the_requested_size() {
        let mut jpg = Vec::new();
        let mut stats = Stats::default();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut jpg);
        encoder.encode(&vec![0; TILE * TILE * 3], TILE as u32, TILE as u32, image::ExtendedColorType::Rgb8).unwrap();
        assert!(decode(Tile::Whole, &jpg, &mut stats).is_none());
        assert!(decode(Tile::Part(0, 0, 0), &jpg, &mut stats).is_some());
        assert_eq!(stats.decoded, 1);
    }
}
