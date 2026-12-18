use std::{io::Cursor, sync::Arc};

use client::{
    api::{MAP_BODY, MAP_SCENE, MapCard, MapResource},
    media::{self, Fetched},
};
use futures::{FutureExt, future::BoxFuture};
use gpui_kit::App;
use image::{ImageFormat, ImageReader};
use model::Tiles;

use super::{Maps, PanelMap, Place};
use crate::{
    map::{icons, markers::GroupIcon, plain},
    ui::art::Router,
};

const MAX_TILE: usize = 8 << 20;
type Resource = BoxFuture<'static, Option<Arc<[u8]>>>;

fn json(value: &impl serde::Serialize, limit: usize) -> Option<Arc<[u8]>> {
    use std::io::{self, Write};

    struct Body(Vec<u8>, usize);
    impl Write for Body {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() > self.1 - self.0.len() {
                return Err(io::ErrorKind::FileTooLarge.into());
            }
            self.0.write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut body = Body(Vec::new(), limit);
    serde_json::to_writer(&mut body, value).ok()?;
    Some(body.0.into())
}

fn tile_url(tiles: &Tiles, z: u8, x: u32, y: u32) -> Option<String> {
    if z > Tiles::MAX_ZOOM {
        return None;
    }
    let side = 1u32 << z;
    (x < side && y < side && tiles.covers(z, x, y)).then(|| tiles.url(z, x, y))
}

impl PanelMap {
    pub fn read(&self, maps: &Maps, resource: MapResource, cx: &App) -> Option<Resource> {
        let board = self.board(maps, cx)?;
        Some(match resource {
            MapResource::Scene => {
                let scene = self.scene.clone();
                if scene.pins.len() > map_scene::MAX_PINS {
                    return None;
                }
                blocking::unblock(move || json(&*scene, MAP_SCENE)).boxed()
            }
            MapResource::Progress(_) => {
                let progress = self.progress.clone();
                blocking::unblock(move || json(&*progress, MAP_BODY)).boxed()
            }
            MapResource::Pin(handle) => {
                let saved = board.effective();
                let (description, position) = match self.place(handle, &saved)? {
                    Place::Map(index) => {
                        let pin = &self.map.pins[*index];
                        (pin.description.clone(), pin.position)
                    }
                    Place::Mine(id) => {
                        let pin = saved.pin(id)?;
                        (pin.description.clone(), pin.position)
                    }
                };
                blocking::unblock(move || {
                    let description = description.lines().map(plain).collect::<Vec<_>>().join("\n");
                    let position = position.filter(|xyz| xyz.iter().all(|n| n.is_finite()));
                    json(&MapCard { description, position }, MAP_BODY)
                })
                .boxed()
            }
            MapResource::Tile { set, z, x, y } => {
                let url = tile_url(&self.map.tile_sets.get(set as usize)?.tiles, z, x, y)?;
                let registry = Router::registry(cx);
                let dir = maps.live_map().read(cx).tile_dir.clone();
                blocking::unblock(move || {
                    let Fetched::Ready(bytes) = media::tile(&dir, &url, &registry) else { return None };
                    if bytes.len() > MAX_TILE {
                        return None;
                    }
                    let image = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().ok()?;
                    if !matches!(image.format(), Some(ImageFormat::WebP | ImageFormat::Jpeg | ImageFormat::Png)) {
                        return None;
                    }
                    let (w, h) = image.into_dimensions().ok()?;
                    ((1..=4096).contains(&w) && (1..=4096).contains(&h)).then(|| bytes.into())
                })
                .boxed()
            }
            MapResource::Icon(handle) => {
                let face = self.faces.get(handle as usize)?;
                let (glyph, picture) = match board.icon(Some(face), cx) {
                    GroupIcon::Glyph(_, glyph) => (Some(glyph.path.clone()), None),
                    GroupIcon::Picture(_, picture) => (None, Some(picture.clone())),
                    GroupIcon::Default => return None,
                };
                blocking::unblock(move || {
                    let picture = match glyph {
                        Some(path) => {
                            if path.contains(['"', '<', '&']) {
                                return None;
                            }
                            let svg = format!(
                                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><path d="{path}" fill="white"/></svg>"#
                            );
                            icons::decode(svg.as_bytes()).ok()?
                        }
                        None => picture?,
                    };
                    let mut bytes = Cursor::new(Vec::new());
                    picture.write_to(&mut bytes, ImageFormat::Png).ok()?;
                    Some(bytes.into_inner().into())
                })
                .boxed()
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_tile_keys_never_reach_the_template() {
        let t = Tiles { template: "{z}/{x}/{y}".into(), flipped: true, size: 256, min_zoom: 1, max_zoom: 4, bounds: None };
        assert_eq!(tile_url(&t, 1, 0, 0).as_deref(), Some("1/0/1"));
        for (z, x, y) in [(0, 0, 0), (1, 2, 0), (1, 0, 2), (5, 1, 1), (255, 0, 0)] {
            assert!(tile_url(&t, z, x, y).is_none());
        }
    }
}
