//! What the remote panel may have of the media: single bounded pictures and a row's square, never another file of this PC.

use std::{
    fs,
    io::{Cursor, ErrorKind},
    path::Path,
};

use image::{
    ImageDecoder, ImageFormat,
    codecs::{jpeg::JpegDecoder, png::PngDecoder, webp::WebPDecoder},
};
use model::Image;

use super::{ABSENT, ABSENT_TILE, Download, Fetched, cached, download, file, square::is_square, touch};
use crate::Registry;

/// A single, bounded raster's format and size, for both terrain and photos.
pub fn raster(bytes: &[u8]) -> Option<(ImageFormat, u32, u32)> {
    let format = image::guess_format(bytes).ok()?;
    let input = Cursor::new(bytes);
    let size = match format {
        ImageFormat::Png => {
            let decoder = PngDecoder::with_limits(input, image::Limits::default()).ok()?;
            if decoder.is_apng().ok()? {
                return None;
            }
            decoder.dimensions()
        }
        ImageFormat::WebP => {
            let decoder = WebPDecoder::new(input).ok()?;
            if decoder.has_animation() {
                return None;
            }
            decoder.dimensions()
        }
        ImageFormat::Jpeg => JpegDecoder::new(input).ok()?.dimensions(),
        _ => return None,
    };
    let (w @ 1..=4096, h @ 1..=4096) = size else { return None };
    Some((format, w, h))
}

/// The panel's smaller limit must not mark a tile absent for the desktop.
pub fn tile(cache: &Path, url: &str, registry: &Registry, limit: usize) -> Fetched {
    fetched(cache, url, registry, limit, &ABSENT_TILE)
}

pub(crate) fn picture(cache: &Path, url: &str, registry: &Registry, limit: usize) -> Fetched {
    fetched(cache, url, registry, limit, &ABSENT)
}

fn fetched(cache: &Path, url: &str, registry: &Registry, limit: usize, absent: &[u16]) -> Fetched {
    let path = file(cache, url);
    match disk::bounded_file(&path, limit as u64) {
        Ok(bytes) if bytes.is_empty() => Fetched::Absent,
        Ok(bytes) => {
            touch(&path);
            Fetched::Ready(bytes)
        }
        Err(e) if e.kind() == ErrorKind::FileTooLarge => Fetched::Absent,
        Err(e) if e.kind() == ErrorKind::NotFound => match download(&path, url, absent, registry, Download::Panel(limit)) {
            Ok(Some(bytes)) => Fetched::Ready(bytes),
            Ok(None) => Fetched::Absent,
            Err(e) if e.is::<fetch::Refused>() => Fetched::Absent,
            Err(_) => Fetched::Retry,
        },
        Err(_) => Fetched::Retry,
    }
}

/// What the remote panel may have of `image` (blocking): a URL's kept bytes, or a square; never another file of this PC.
pub fn art(cache: &Path, image: &Image) -> Option<Vec<u8>> {
    match image {
        Image::Url(url) => cached(cache, url),
        Image::File(path) if is_square(cache, path) => fs::read(path).ok().filter(|bytes| !bytes.is_empty()),
        Image::File(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::{
        Squares,
        tests::{asked, served},
        thumbnail,
    };

    #[test]
    fn the_panel_gets_a_square_but_not_its_source_or_another_file_of_the_cache() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path();
        let source = cache.join("icon.png");
        image::RgbaImage::new(8, 8).save_with_format(&source, image::ImageFormat::Png).unwrap();
        let game = model::Art { icon: Some(Image::File(source.clone())), ..model::Art::default() };
        let square = thumbnail(cache, &game, Squares::Make).unwrap();
        assert_eq!(art(cache, &Image::File(square.clone())), fs::read(&square).ok());
        assert_eq!(art(cache, &Image::File(source)), None, "the source is another file of this PC");
        let other = cache.join("other.png");
        fs::write(&other, b"not a square").unwrap();
        assert_eq!(art(cache, &Image::File(other)), None);
    }

    #[test]
    fn a_small_animation_is_not_a_panel_photo() {
        let mut png = Cursor::new(Vec::new());
        image::RgbaImage::new(1, 1).write_to(&mut png, image::ImageFormat::Png).unwrap();
        assert!(raster(png.get_ref()).is_some());
        // Two frames, looping forever. The animation control chunk follows IHDR.
        png.get_mut().splice(33..33, *b"\0\0\0\x08acTL\0\0\0\x02\0\0\0\0\xf3\x8d\x93\x70");
        png.set_position(0);
        assert!(image::codecs::png::PngDecoder::new(&mut png).unwrap().is_apng().unwrap());
        assert!(raster(png.get_ref()).is_none());
    }

    #[test]
    fn a_panel_tile_obeys_the_limit_on_cold_and_cached_reads() {
        let (paths, registry, server) = served();
        let cache = paths.root();
        let url = "server://cdn/tile";
        assert!(matches!(tile(cache, url, &registry, 5), Fetched::Absent));
        assert!(!file(cache, url).exists());
        assert!(matches!(tile(cache, url, &registry, url.len()), Fetched::Ready(bytes) if bytes == url.as_bytes()));
        assert!(matches!(tile(cache, url, &registry, 5), Fetched::Absent));
        assert!(matches!(super::super::tile(cache, url, &registry), Fetched::Ready(bytes) if bytes == url.as_bytes()));
        assert_eq!(asked(&server), 2);
    }
}
