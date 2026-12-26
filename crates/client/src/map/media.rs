//! The user's own pictures and clips of pins and their icons, one folder for every map: a file is named by what it
//! holds, so it is kept once and travels by name.

use std::{
    fmt,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use disk::Staged;
use image::{ExtendedColorType, codecs::jpeg::JpegEncoder};
use sha2::{Digest, Sha256};

use crate::storage;

/// A format we keep: the suffix of its name, whether it is a clip, and the bytes it holds at `at`.
struct Format {
    suffix: &'static str,
    clip: bool,
    at: usize,
    magic: &'static [u8],
}

const FORMATS: [Format; 5] = [
    Format { suffix: "png", clip: false, at: 0, magic: b"\x89PNG" },
    Format { suffix: "jpg", clip: false, at: 0, magic: b"\xFF\xD8\xFF" },
    Format { suffix: "webp", clip: false, at: 8, magic: b"WEBP" },
    Format { suffix: "mp4", clip: true, at: 4, magic: b"ftyp" },
    Format { suffix: "webm", clip: true, at: 0, magic: b"\x1A\x45\xDF\xA3" },
];
// Brands of an `ftyp` box with no clip to play: sound, or HEIF and AVIF stills and sequences.
const STILL_OR_SOUND: [&[u8]; 16] = [
    b"M4A ", b"M4B ", b"M4P ", b"F4A ", b"F4B ", b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"hevm", b"hevs", b"mif1", b"msf1",
    b"avif",
];
const HEAD: usize = 12;
const SHOT_QUALITY: u8 = 85;
/// An icon is drawn small: a larger file is no icon.
pub(crate) const ICON_BYTES: u64 = 1 << 20;
const SVG: &str = "svg";

/// Bytes refused for what they are: of no kept format, past their size, or not the file their name says.
#[derive(Debug)]
pub struct Unfit(&'static str);

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Unfit {}

/// Whether the kept `name` is a clip.
pub fn is_clip(name: &str) -> bool {
    let suffix = Path::new(name).extension().and_then(|ext| ext.to_str());
    FORMATS.iter().any(|format| format.clip && Some(format.suffix) == suffix)
}

/// `bytes`, a picture or a clip, kept in `dir`: its name. Blocking.
pub fn keep(dir: &Path, bytes: &[u8]) -> Result<String> {
    store(dir, named(&Sha256::digest(bytes), bytes)?, bytes)
}

/// The icon `file`'s bytes, a PNG or an SVG. Blocking.
pub fn read_icon(file: &Path) -> Result<Vec<u8>> {
    let length = std::fs::metadata(file).with_context(|| format!("open {}", file.display()))?.len();
    if length > ICON_BYTES {
        bail!("an icon of {length} bytes");
    }
    let bytes = std::fs::read(file).with_context(|| format!("read {}", file.display()))?;
    icon_suffix(&bytes)?;
    Ok(bytes)
}

/// An icon's `bytes`, a PNG or an SVG that draws (the caller decoded it), kept in `dir`: its name. Blocking.
pub fn keep_icon(dir: &Path, bytes: &[u8]) -> Result<String> {
    let name = format!("{}.{}", storage::hex(&Sha256::digest(bytes)), icon_suffix(bytes)?);
    store(dir, name, bytes)
}

fn icon_suffix(bytes: &[u8]) -> Result<&'static str> {
    // Markup that may be an SVG: whether it draws is its decoder's to tell.
    let markup = std::str::from_utf8(bytes).is_ok_and(|text| text.trim_start_matches('\u{feff}').trim_start().starts_with('<'));
    match () {
        _ if bytes.starts_with(b"\x89PNG") => Ok("png"),
        _ if markup => Ok(SVG),
        _ => bail!(Unfit("not a PNG or SVG")),
    }
}

/// Whether `name` is one this folder gives: a sha256 and the suffix of a kept format; `icon`, of an icon's.
pub(crate) fn canonical(name: &str, icon: bool) -> bool {
    let Some((digest, suffix)) = name.split_once('.') else { return false };
    let hex = digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    let kept = if icon { matches!(suffix, "png" | SVG) } else { FORMATS.iter().any(|format| format.suffix == suffix) };
    hex && kept
}

/// The file a pack names `name`, read from `from`, kept in `dir` unless it is already; refused past `most` bytes or
/// when its bytes are not that name's. Blocking.
pub(crate) fn take(dir: &Path, name: &str, from: impl Read, most: u64) -> Result<()> {
    let kept = dir.join(name);
    if kept.is_file() {
        return Ok(());
    }
    // Whether markup is an SVG takes all of it.
    let svg = name.ends_with(SVG);
    let (staged, digest, head) = copy(dir, from, if svg { usize::MAX } else { HEAD }, most)?;
    let made = if svg { format!("{}.{}", storage::hex(&digest), icon_suffix(&head)?) } else { named(&digest, &head)? };
    ensure!(made == name, Unfit("a file not of its name"));
    publish(staged, &kept)
}

/// `from` staged in `dir`, its digest and up to `head` of its first bytes; refused past `most` bytes.
fn copy(dir: &Path, mut from: impl Read, head: usize, most: u64) -> Result<(Staged, Vec<u8>, Vec<u8>)> {
    let (mut staged, mut hasher) = (disk::stage(dir)?, Sha256::new());
    let (mut first, mut buffer, mut total) = (Vec::with_capacity(head.min(HEAD)), vec![0; 1 << 16], 0);
    loop {
        let read = from.read(&mut buffer).context("read")?;
        if read == 0 {
            break;
        }
        total += read as u64;
        ensure!(total <= most, Unfit("a file past its size"));
        let bytes = &buffer[..read];
        first.extend_from_slice(&bytes[..(head.saturating_sub(first.len())).min(read)]);
        hasher.update(bytes);
        staged.write_all(bytes)?;
    }
    Ok((staged, hasher.finalize().to_vec(), first))
}

/// Kept already, maybe open to play: left as it is.
fn publish(staged: Staged, kept: &Path) -> Result<()> {
    if kept.is_file() {
        return Ok(());
    }
    staged.publish(kept).or_else(|e| if kept.is_file() { Ok(()) } else { Err(e) })
}

fn store(dir: &Path, name: String, bytes: &[u8]) -> Result<String> {
    let file = dir.join(&name);
    if !file.is_file() {
        disk::replace(&file, bytes)?;
    }
    Ok(name)
}

/// The picture or clip `file` kept in `dir`: named by the bytes copied, read once (a clip may be large). Blocking.
pub fn import(dir: &Path, file: &Path) -> Result<String> {
    let from = File::open(file).with_context(|| format!("open {}", file.display()))?;
    let (staged, digest, head) = copy(dir, from, HEAD, u64::MAX).with_context(|| format!("copy {}", file.display()))?;
    let name = named(&digest, &head)?;
    publish(staged, &dir.join(&name))?;
    Ok(name)
}

/// A shot of the game (BGRA rows, top-down) as the JPEG a pin keeps. Blocking.
pub fn jpeg(width: u32, height: u32, bgra: &[u8]) -> Result<Vec<u8>> {
    let rgb: Vec<u8> = bgra.as_chunks::<4>().0.iter().flat_map(|&[b, g, r, _]| [r, g, b]).collect();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, SHOT_QUALITY)
        .encode(&rgb, width, height, ExtendedColorType::Rgb8)
        .context("encode the shot")?;
    Ok(jpeg)
}

/// The kept `name`'s bytes. Blocking.
pub fn read(dir: &Path, name: &str) -> Result<Vec<u8>> {
    let file = path(dir, name);
    std::fs::read(&file).with_context(|| format!("read {}", file.display()))
}

/// Where the kept `name` is; a name with a folder in it stays inside `dir`.
pub fn path(dir: &Path, name: &str) -> PathBuf {
    dir.join(Path::new(name).file_name().unwrap_or_default())
}

/// Told by its first bytes: a name or a URL may not say.
fn named(digest: &[u8], head: &[u8]) -> Result<String> {
    let starts = |at: usize, magic: &[u8]| head.get(at..at + magic.len()) == Some(magic);
    let format = FORMATS.iter().find(|format| starts(format.at, format.magic));
    let Some(format) = format.filter(|format| format.suffix != "mp4" || !STILL_OR_SOUND.iter().any(|brand| starts(8, brand))) else {
        bail!(Unfit("not a picture or clip"));
    };
    Ok(format!("{}.{}", storage::hex(digest), format.suffix))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn the_same_content_is_kept_once_under_one_name_of_its_format() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let picked = dir.join("picked").join("shot.png");
        fs::create_dir_all(picked.parent().unwrap()).unwrap();
        let jpeg = b"\xFF\xD8\xFF\xE0 jpeg bytes";
        fs::write(&picked, jpeg).unwrap();
        let kept = dir.join("kept");

        let name = import(&kept, &picked).unwrap();
        assert_eq!((import(&kept, &picked).unwrap(), keep(&kept, jpeg).unwrap()), (name.clone(), name.clone()));
        assert!(name.ends_with(".jpg") && !is_clip(&name));
        let clip = keep(&kept, b"\0\0\0\x18ftypisom").unwrap();
        assert!(clip.ends_with(".mp4") && is_clip(&clip));
        assert_eq!(fs::read_dir(&kept).unwrap().count(), 2, "no staged file is left");
        for refused in [&b"MZ an exe"[..], b"\0\0\0\x18ftypM4A sound", b"\0\0\0\x18ftypheix", b"GIF89a"] {
            assert!(keep(&kept, refused).is_err());
        }
        fs::write(&picked, b"MZ an exe").unwrap();
        assert!(import(&kept, &picked).is_err());
        assert_eq!(fs::read_dir(&kept).unwrap().count(), 2, "a refused file leaves nothing");
        assert_eq!(path(&kept, "..\\..\\x.png"), kept.join("x.png"));
        let shot = super::jpeg(2, 1, &[0, 0, 255, 255, 255, 0, 0, 255]).unwrap();
        assert!(keep(&kept, &shot).unwrap().ends_with(".jpg"));
    }

    #[test]
    fn an_icon_is_a_png_or_an_svg_kept_once() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let svg = "\u{feff}<?xml version=\"1.0\"?>\n<!-- drawn -->\n<svg xmlns=\"http://www.w3.org/2000/svg\"/>".as_bytes();
        let name = keep_icon(dir, svg).unwrap();
        assert!(name.ends_with(".svg") && keep_icon(dir, svg).unwrap() == name);
        assert!(keep_icon(dir, b"\x89PNG\r\n").unwrap().ends_with(".png"));
        assert!(keep_icon(dir, b"\xFF\xD8\xFF jpeg").is_err());
        let file = dir.join("big.svg");
        fs::write(&file, vec![b' '; ICON_BYTES as usize + 1]).unwrap();
        assert!(read_icon(&file).is_err());
    }
}
