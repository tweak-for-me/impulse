//! The map's ground: its tiles drawn under the turn and loaded from the middle out.

use std::{sync::Arc, time::Instant};

use anyhow::Context as _;
use blocking::unblock;
use client::media::{self, Fetched};
use gpui_kit::{Bounds, Context, Corners, RenderImage, Window, point, px};
use image::{DynamicImage, Frame, RgbaImage};
use model::Tiles;

use super::turned_about;
use crate::{
    map::stage::{
        Stage,
        camera::{Camera, Pixel},
        tiles::{BACKDROP, Key, STAND_INS},
    },
    ui::art::{self, Router},
};

// A tile, or a map that is one picture, is held whole in memory and in the atlas: at most this many texels across.
const TILE_SIDE: u32 = 4096;

/// The tiles of `level` that `camera` shows of those the server has, row by row.
fn seen(pyramid: &Tiles, camera: &Camera, level: u8, area: Pixel) -> impl Iterator<Item = (u32, u32)> {
    let (columns, rows) = camera.tiles(level, area);
    rows.flat_map(move |row| columns.clone().map(move |column| (column, row)))
        .filter(move |&(column, row)| pyramid.covers(level, column, row) && camera.sees(level, column, row, area))
}

impl Stage {
    /// Draws `camera`'s tiles and loads `end`'s, the view it is on its way to.
    pub(super) fn paint_tiles(&mut self, pyramid: &Tiles, camera: &Camera, end: &Camera, window: &mut Window, cx: &mut Context<Self>) {
        let (area, origin) = (self.size(), self.bounds.origin);
        let level = camera.level(self.tile, &(pyramid.min_zoom..=pyramid.max_zoom));
        let rect = |[left, top, right, bottom]: [f64; 4]| {
            let corner = |x: f64, y: f64| origin + point(px(x as f32), px(y as f32));
            Bounds::from_corners(corner(left, top), corner(right, bottom))
        };
        // One turn for all of them, about the view's middle, in device pixels.
        let angle = camera.angle();
        let middle = origin + point(px(area.0 as f32 / 2.), px(area.1 as f32 / 2.));
        let turn = (angle != 0.).then(|| turned_about(middle, window.scale_factor(), angle as f32));
        for (column, row) in seen(pyramid, camera, level, area) {
            let place = rect(camera.tile(level, column, row, area));
            // A stand-in paints only its share of the tile: an ancestor's part scaled up, a descendant whole.
            self.tiles.draw((level, column, row), |(from, column, row), image| {
                let whole = rect(camera.tile(from, column, row, area));
                let part = place.intersect(&whole);
                // Out to the padded image's edge, so `part` maps onto the real texels.
                let texels = image.size(0).width.0.saturating_sub(2).max(1);
                let whole = whole.dilate(whole.size.width / texels as f32);
                let _ = match turn {
                    Some(turn) => window.paint_image_transformed(part, whole, image, 0, turn),
                    None => window.paint_image(part, whole, Corners::default(), image, 0, false),
                };
            });
        }
        self.load_view(pyramid, end, cx);
    }

    /// Asks for what `camera` shows: its backdrop first, then its own tiles from the middle out. With every load
    /// taken it only keeps what is loaded.
    fn load_view(&mut self, pyramid: &Tiles, camera: &Camera, cx: &mut Context<Self>) {
        let (mut area, now, free) = (self.size(), Instant::now(), !self.tiles.busy());
        // A minimap turning with the player asks for all its circle holds: no corner waits for a tile as it turns.
        let camera = match self.live.as_ref().is_some_and(|live| live.read(cx).heading_up()) {
            true => {
                area = (area.0.hypot(area.1), area.0.hypot(area.1));
                &camera.upright()
            }
            false => camera,
        };
        let level = camera.level(self.tile, &(pyramid.min_zoom..=pyramid.max_zoom));
        let backdrop = level.saturating_sub(BACKDROP).max(pyramid.min_zoom);
        // No higher than the view's own stand-ins reach: a backdrop's ancestor above them would never show.
        let lowest = level.saturating_sub(STAND_INS).max(pyramid.min_zoom);
        let mut wanted = std::mem::take(&mut self.wanted);
        for level in std::iter::once(backdrop).chain((level > backdrop).then_some(level)) {
            let (columns, rows) = camera.tiles(level, area);
            let middle = ((columns.start() + columns.end()) / 2, (rows.start() + rows.end()) / 2);
            for (column, row) in seen(pyramid, camera, level, area) {
                if let Some(load) = self.tiles.need((level, column, row), lowest, now)
                    && free
                {
                    let distance = column.abs_diff(middle.0).pow(2) + row.abs_diff(middle.1).pow(2);
                    wanted.push((level != backdrop, distance, load));
                }
            }
        }
        wanted.sort_unstable_by_key(|(view, distance, _)| (*view, *distance));
        for (.., key) in wanted.drain(..) {
            if self.tiles.claim(key, now) {
                self.load_tile(pyramid, key, cx);
            }
        }
        self.wanted = wanted;
    }

    fn load_tile(&self, pyramid: &Tiles, key: Key, cx: &mut Context<Self>) {
        let (url, cache, epoch) = (pyramid.url(key.0, key.1, key.2), self.tile_dir.clone(), self.epoch);
        let registry = Router::registry(cx);
        cx.spawn(async move |stage, cx| {
            // Bytes that are no tile count as one the server lacks.
            let fetched = unblock(move || {
                media::tile(&cache, &url, &registry).and_then(|bytes| match decode(&bytes) {
                    Ok(image) => Fetched::Ready(image),
                    Err(e) => {
                        log::debug!("tile {}: {e:#}", media::safe_url(&url));
                        Fetched::Absent
                    }
                })
            })
            .await;
            stage
                .update(cx, |stage, cx| {
                    if stage.epoch == epoch {
                        stage.tiles.loaded(key, fetched, Instant::now());
                        cx.notify();
                    }
                })
                .ok();
        })
        .detach();
    }
}

/// A tile in the atlas's BGRA with its edge texels repeated around it: the atlas has no gaps and filters across an
/// image's border, which shows as seams. One not square, as a map that is one picture may be, is made square with
/// clear texels right and below.
fn decode(bytes: &[u8]) -> anyhow::Result<Arc<RenderImage>> {
    // Most tiles are lossy RGB: read as decoded, without an RGBA copy first.
    let ((width, height), texels, depth) = match art::picture(bytes, TILE_SIDE)? {
        DynamicImage::ImageRgb8(tile) => (tile.dimensions(), tile.into_raw(), 3),
        tile => {
            let tile = tile.into_rgba8();
            (tile.dimensions(), tile.into_raw(), 4)
        }
    };
    let (columns, rows) = (width as usize, height as usize);
    let side = columns.max(rows);
    let mut padded = Vec::with_capacity((side + 2) * (side + 2) * 4);
    for y in (0..side + 2).map(|y| y.saturating_sub(1).min(side - 1)) {
        for x in (0..side + 2).map(|x| x.saturating_sub(1).min(side - 1)) {
            if x >= columns || y >= rows {
                padded.extend_from_slice(&[0; 4]);
                continue;
            }
            let texel = &texels[(y * columns + x) * depth..][..depth];
            padded.extend_from_slice(&[texel[2], texel[1], texel[0], texel.get(3).copied().unwrap_or(u8::MAX)]);
        }
    }
    let padded = RgbaImage::from_raw(side as u32 + 2, side as u32 + 2, padded).context("tile size")?;
    Ok(Arc::new(RenderImage::new([Frame::new(padded)])))
}

#[cfg(test)]
mod tests {
    use image::{
        ExtendedColorType, ImageEncoder,
        codecs::{jpeg::JpegEncoder, png::PngEncoder, webp::WebPEncoder},
    };

    #[test]
    fn a_tile_is_padded_with_its_edges_in_bgra_and_made_square() {
        // Red, then green: without alpha, and with the green half transparent.
        for (texels, color, alpha) in [
            (vec![255, 0, 0, 0, 255, 0], ExtendedColorType::Rgb8, 255),
            (vec![255, 0, 0, 255, 0, 255, 0, 128], ExtendedColorType::Rgba8, 128),
        ] {
            let mut webp = Vec::new();
            WebPEncoder::new_lossless(&mut webp).encode(&texels, 2, 1, color).unwrap();
            let tile = super::decode(&webp).unwrap();
            assert_eq!((tile.size(0).width.0, tile.size(0).height.0), (4, 4));
            let row = [0, 0, 255, 255, 0, 0, 255, 255, 0, 255, 0, alpha, 0, 255, 0, alpha];
            assert_eq!(tile.as_bytes(0).unwrap(), [row.repeat(2), [0; 32].to_vec()].concat());
        }
    }

    #[test]
    fn tiles_are_webp_png_or_jpeg_by_their_first_bytes() {
        let gray = [128u8; 4 * 4 * 3];
        let (mut png, mut jpeg) = (Vec::new(), Vec::new());
        PngEncoder::new(&mut png).write_image(&gray, 4, 4, ExtendedColorType::Rgb8).unwrap();
        JpegEncoder::new(&mut jpeg).write_image(&gray, 4, 4, ExtendedColorType::Rgb8).unwrap();
        for bytes in [png, jpeg] {
            assert_eq!(super::decode(&bytes).unwrap().size(0).width.0, 6);
        }
        assert!(super::decode(b"GIF89a\x01\x00\x01\x00").is_err());
        assert!(super::decode(b"<html>403</html>").is_err());
    }
}
