//! A game's small square picture, cut from the middle of a local cover or icon. A file of its own: `img` keeps every
//! picture decoded until quit, and a 600x900 cover is 2 MB a row.

use std::{
    fs,
    io::Cursor,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use anyhow::{anyhow, bail};
use image::{ImageFormat, ImageReader, Limits, imageops::FilterType};
use model::{Art, Image};
use sha2::{Digest, Sha256};

use super::touch;
use crate::storage::hex;

const SIDE: u32 = 96;
const NAME: &str = "square~";
const EXTENSION: &str = ".png";
// Part of each square's name: a change to the cut makes new files, the sweep drops the old.
const CUT: &str = "square-v2";
const LARGEST_FILE: u64 = 16 << 20;
const LARGEST_SIDE: u32 = 8192;

/// Local launcher art can change between the scan and the read.
pub fn local_picture(path: &Path) -> Option<Vec<u8>> {
    disk::bounded_file(path, LARGEST_FILE).ok()
}

/// Whether a square not there yet is made now (the scan) or left to the scan (the kept list, a browsed game).
#[derive(Clone, Copy, PartialEq)]
pub enum Squares {
    Make,
    Reuse,
}

/// The square of the first of `art`'s cover and icon that is a file and gives one, made now when `squares` says so
/// (blocking: a decode). The one helper of the scan and of the kept list.
pub fn thumbnail(cache: &Path, art: &Art, squares: Squares) -> Option<PathBuf> {
    [&art.cover, &art.icon].into_iter().find_map(|image| match image {
        Some(Image::File(path)) => square(cache, path, squares),
        _ => None,
    })
}

/// The square of the picture `source` (an image file, or an executable's first icon) in `cache`; `None` when the
/// source is gone, no picture, too large, or not made yet. A source read and found no picture is kept as an empty
/// square, so it is not read again; a failure to read or write keeps nothing.
fn square(cache: &Path, source: &Path, squares: Squares) -> Option<PathBuf> {
    let meta = fs::metadata(source).ok().filter(|meta| meta.is_file())?;
    // An executable's reads are bounded by `pe`, whatever its size.
    let executable = source.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
    if !executable && meta.len() > LARGEST_FILE {
        return None;
    }
    let stamp = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let identity = format!("{CUT}|{}|{}|{stamp}", source.display(), meta.len());
    let file = cache.join(format!("{NAME}{}{EXTENSION}", hex(&Sha256::digest(identity.as_bytes())[..8])));
    if let Ok(kept) = fs::metadata(&file) {
        touch(&file);
        return (kept.len() > 0).then_some(file);
    }
    if squares == Squares::Reuse {
        return None;
    }
    let bytes = if executable {
        pe::icon(source).inspect_err(|e| log::debug!("icon of {}: {e}", source.display())).ok()?
    } else {
        Some(local_picture(source)?)
    };
    let square = bytes
        .ok_or_else(|| anyhow!("no icon"))
        .and_then(|bytes| cut(&bytes))
        .inspect_err(|e| log::debug!("square of {}: {e:#}", source.display()))
        .unwrap_or_default();
    match disk::replace(&file, &square) {
        Ok(()) => (!square.is_empty()).then_some(file),
        Err(e) => {
            log::warn!("square not kept: {e:#}");
            None
        }
    }
}

/// Whether `file` is one of `cache`'s squares; a URL's file there never ends in `.png` (`media::name`).
pub fn is_square(cache: &Path, file: &Path) -> bool {
    let name = file.file_name().and_then(|name| name.to_str());
    file.parent() == Some(cache) && name.is_some_and(|name| name.starts_with(NAME) && name.ends_with(EXTENSION))
}

/// The middle square of a JPEG, PNG or ICO (its largest image), `SIDE` across, as a PNG.
fn cut(bytes: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    if !matches!(reader.format(), Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::Ico)) {
        bail!("not a JPEG, PNG or ICO");
    }
    let mut limits = Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(LARGEST_SIDE), Some(LARGEST_SIDE));
    reader.limits(limits);
    let picture = reader.decode()?;
    let side = picture.width().min(picture.height());
    let middle = picture.crop_imm((picture.width() - side) / 2, (picture.height() - side) / 2, side, side);
    let small = middle.resize_exact(SIDE, SIDE, FilterType::Triangle).into_rgba8();
    let mut out = Vec::new();
    small.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use image::{GenericImageView, Rgb, RgbImage, Rgba, RgbaImage};

    use super::*;

    fn cover(dir: &Path, width: u32, height: u32) -> PathBuf {
        let path = dir.join("library_600x900.jpg");
        // A red band in the middle third, blue above and below: the square keeps the red.
        let picture =
            RgbImage::from_fn(
                width,
                height,
                |_, y| if y >= height / 3 && y < height * 2 / 3 { Rgb([255, 0, 0]) } else { Rgb([0, 0, 255]) },
            );
        picture.save_with_format(&path, ImageFormat::Jpeg).unwrap();
        path
    }

    #[test]
    fn oversized_launcher_art_is_rejected_instead_of_truncated() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("large.jpg");
        fs::File::create(&path).unwrap().set_len(LARGEST_FILE + 1).unwrap();
        assert!(local_picture(&path).is_none());
    }

    #[test]
    fn a_portrait_cover_gives_its_middle_as_a_small_square_made_once() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let source = cover(dir, 60, 180);
        assert_eq!(square(dir, &source, Squares::Reuse), None, "the kept list never decodes");
        let made = square(dir, &source, Squares::Make).unwrap();
        let picture = image::open(&made).unwrap();
        assert_eq!(picture.dimensions(), (SIDE, SIDE));
        let middle = picture.get_pixel(SIDE / 2, SIDE / 2);
        assert!(middle[0] > 200 && middle[2] < 60, "the middle of the cover: {middle:?}");
        assert_eq!(square(dir, &source, Squares::Reuse), Some(made.clone()), "once made, found without a decode");
        assert!(is_square(dir, &made) && !is_square(dir, &source), "only a square is one");
        let elsewhere = dir.join("other");
        fs::create_dir_all(&elsewhere).unwrap();
        assert_ne!(square(dir, &cover(&elsewhere, 60, 180), Squares::Make), Some(made), "another cover, another square");
        assert_eq!(square(dir, &dir.join("gone.jpg"), Squares::Make), None);
    }

    #[test]
    fn a_png_icon_keeps_its_alpha() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let source = dir.join("icon.png");
        RgbaImage::from_pixel(32, 32, Rgba([0, 255, 0, 0])).save_with_format(&source, ImageFormat::Png).unwrap();
        let made = square(dir, &source, Squares::Make).unwrap();
        assert_eq!(image::open(&made).unwrap().get_pixel(10, 10)[3], 0);
    }

    #[test]
    fn an_executables_first_icon_gives_a_square() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let exe = Path::new(r"C:\Windows\regedit.exe");
        let made = square(dir, exe, Squares::Make).unwrap();
        assert_eq!(image::open(&made).unwrap().dimensions(), (SIDE, SIDE));
        assert_eq!(square(dir, exe, Squares::Reuse), Some(made));
    }

    #[test]
    fn a_source_that_is_no_picture_is_kept_as_an_empty_square_and_not_read_again() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let cache = dir.join("cache");
        fs::create_dir_all(&cache).unwrap();
        let (text, other, bare) = (dir.join("not.jpg"), dir.join("other.gif"), dir.join("BARE.EXE"));
        fs::write(&text, b"text").unwrap();
        fs::write(&other, b"GIF89a\x01\0\x01\0\0\0\0;").unwrap();
        fs::write(&bare, b"MZ not an image").unwrap();
        for (n, source) in [&text, &other, &bare].into_iter().enumerate() {
            assert_eq!(square(&cache, source, Squares::Make), None);
            assert_eq!(fs::read_dir(&cache).unwrap().count(), n + 1, "an empty square is kept");
        }
        assert!(fs::read_dir(&cache).unwrap().all(|entry| entry.unwrap().metadata().unwrap().len() == 0));
        // The next call answers from the empty file without reading the source.
        fs::write(&text, b"text, now longer than before").unwrap();
        fs::remove_file(&other).unwrap();
        assert_eq!(square(&cache, &bare, Squares::Reuse), None);
        assert_eq!(square(&cache, &bare, Squares::Make), None);
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 3);
    }

    #[test]
    fn the_cover_gives_way_to_the_icon_when_it_cannot_be_squared() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let icon = dir.join("icon.png");
        RgbaImage::new(8, 8).save_with_format(&icon, ImageFormat::Png).unwrap();
        let art = Art { cover: Some(Image::File(dir.join("gone.jpg"))), icon: Some(Image::File(icon.clone())), ..Art::default() };
        assert_eq!(thumbnail(dir, &art, Squares::Reuse), None);
        let made = thumbnail(dir, &art, Squares::Make);
        assert!(made.is_some());
        assert_eq!(made, square(dir, &icon, Squares::Reuse));
        let url = Art { icon: Some(Image::Url("https://a.example/i.png".into())), ..Art::default() };
        assert_eq!(thumbnail(dir, &url, Squares::Make), None);
    }
}
