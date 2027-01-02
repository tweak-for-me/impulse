//! A card's photo count and item handles come from the same filtered sequence.

use std::io::{Cursor, ErrorKind};

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

use super::{MapIndex, TILE_BYTES};
use crate::{
    Registry,
    map::{Content, PinRef, Pinned, media as kept},
    media::{self, Fetched},
    storage::Paths,
};

const ITEMS: usize = 128;
const PREVIEW: u32 = 750;

impl MapIndex {
    pub(super) fn photos<'a>(&self, content: &'a Content, pin: PinRef<'a>) -> impl Iterator<Item = &'a str> + use<'a> {
        let (image, files): (_, &[String]) = match pin {
            PinRef::Map(pin) => (pin.image.as_ref(), &[]),
            PinRef::Mine(pin) => match pin.media_from().and_then(|id| Pinned::source_index(content.map(), id)) {
                Some(original) => (content.map().pins[original].image.as_ref(), &[]),
                None if self.local_media => (None, &pin.media),
                None => (None, &[]),
            },
        };
        let source = image.and_then(|p| [p.preview.as_str(), &p.full].into_iter().find(|url| url.starts_with("https://")));
        let local = files.iter().take(ITEMS).filter(|name| kept::canonical(name, false) && !kept::is_clip(name));
        source.into_iter().chain(local.map(String::as_str))
    }

    pub fn picture(&self, content: &Content, pin: u32, item: u32) -> Option<impl FnOnce(&Paths, &Registry) -> Fetched + Send + use<>> {
        let (_, pin) = self.resolve(content, pin)?;
        let name = self.photos(content, pin).nth(item as usize)?.to_owned();
        let local = kept::canonical(&name, false);
        Some(move |paths: &Paths, registry: &Registry| {
            let picture = if local {
                match disk::bounded_file(&kept::path(&paths.map_media(), &name), TILE_BYTES as u64) {
                    Ok(bytes) => Fetched::Ready(bytes),
                    Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::FileTooLarge) => Fetched::Absent,
                    Err(_) => Fetched::Retry,
                }
            } else {
                media::panel::picture(&paths.pictures(), &name, registry, TILE_BYTES)
            };
            picture.and_then(|bytes| preview(bytes).map_or(Fetched::Absent, Fetched::Ready))
        })
    }
}

fn preview(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let (format, w, h) = media::panel::raster(&bytes)?;
    if w.max(h) <= PREVIEW {
        return Some(bytes);
    }
    let mut decoder = ImageReader::with_format(Cursor::new(bytes), format).into_decoder().ok()?;
    let orientation = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?.thumbnail(PREVIEW, PREVIEW);
    image.apply_orientation(orientation);
    let mut preview = Cursor::new(Vec::new());
    image.write_to(&mut preview, if image.color().has_alpha() { ImageFormat::Png } else { ImageFormat::Jpeg }).ok()?;
    Some(preview.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portrait_preview_keeps_the_original_orientation() {
        use image::{ImageEncoder, RgbImage, codecs::jpeg::JpegEncoder};
        let mut jpeg = Vec::new();
        let mut encoder = JpegEncoder::new(&mut jpeg);
        encoder.set_exif_metadata(b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0".to_vec()).unwrap();
        encoder.encode_image(&RgbImage::new(900, 120)).unwrap();
        let thumb = preview(jpeg).unwrap();
        let (_, w, h) = media::panel::raster(&thumb).unwrap();
        assert_eq!((w, h), (100, 750));
    }
}
