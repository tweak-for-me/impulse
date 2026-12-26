//! The `.impack` file: a zip of `pack.json` (`state::Pack`), `progress.json` when asked for, and `media/<name>`, the
//! files its pins and icons show, stored as they are. Blocking; read in place, never extracted.

#[cfg(test)]
mod tests;

use std::{
    fs::File,
    io::{self, BufReader, Read, Write},
    path::Path,
};

use anyhow::{Context, Result, anyhow, ensure};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{
    media,
    state::{Export, PackFile, PackFound},
};
use crate::storage::MapFiles;

/// What the file picker and a written pack are named with.
pub const SUFFIX: &str = "impack";
const PACK: &str = "pack.json";
const PROGRESS: &str = "progress.json";
const MEDIA: &str = "media/";
const ENTRIES: usize = 4096;
const PACK_BYTES: u64 = 16 << 20;
const PROGRESS_BYTES: u64 = 4 << 20;
// Its pictures and clips together.
const MEDIA_BYTES: u64 = 4 << 30;

/// Writes `export` to `file`, its media from `media_dir`; one gone from there is left out. One a reader would refuse
/// is not written.
pub fn write(file: &Path, export: &Export, media_dir: &Path) -> Result<()> {
    let entries = 1 + usize::from(export.found.is_some()) + export.media.len();
    let words = export.json.len() as u64 <= PACK_BYTES && export.found.as_ref().is_none_or(|found| found.len() as u64 <= PROGRESS_BYTES);
    let media: u64 = export.media.iter().map(|name| disk::size(&media::path(media_dir, name))).sum();
    ensure!(entries <= ENTRIES && words && media <= MEDIA_BYTES, "too large to share");
    let staged = disk::stage(file.parent().context("a file in no folder")?)?;
    let mut zip = ZipWriter::new(staged);
    let words = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file(PACK, words)?;
    zip.write_all(&export.json)?;
    if let Some(found) = &export.found {
        zip.start_file(PROGRESS, words)?;
        zip.write_all(found)?;
    }
    // Pictures and clips are compressed already.
    let files = SimpleFileOptions::default().compression_method(CompressionMethod::Stored).large_file(true);
    for name in &export.media {
        let Ok(mut from) = File::open(media::path(media_dir, name)) else {
            log::warn!("a pack's file is gone: {name}");
            continue;
        };
        zip.start_file(format!("{MEDIA}{name}"), files)?;
        io::copy(&mut from, &mut zip).with_context(|| format!("copy {name}"))?;
    }
    zip.finish()?.publish(file)
}

/// About the size `export` would be: its media and its words.
pub fn size(export: &Export, media_dir: &Path) -> u64 {
    let words = export.json.len() + export.found.as_ref().map_or(0, Vec::len);
    words as u64 + export.media.iter().map(|name| disk::size(&media::path(media_dir, name))).sum::<u64>()
}

/// The pack in `file`, checked.
pub fn read(file: &Path) -> Result<PackFile> {
    let mut zip = Archive::open(file)?;
    let json = zip.get(PACK, PACK_BYTES)?;
    let found = match zip.has(PROGRESS) {
        true => Some(serde_json::from_slice::<PackFound>(&zip.get(PROGRESS, PROGRESS_BYTES)?).context("not a pack's progress")?),
        false => None,
    };
    let held = |name: &str| zip.size(&format!("{MEDIA}{name}"));
    let offer = PackFile::new(file.to_owned(), json, found, held)?;
    ensure!(offer.media.iter().map(|(_, size)| size).sum::<u64>() <= MEDIA_BYTES, "a pack too large");
    Ok(offer)
}

/// Keeps `offer`'s media in `media_dir`, then the pack where `files` keep the map's state; a file changed since it was
/// read is refused.
pub fn install(offer: &PackFile, media_dir: &Path, files: &MapFiles) -> Result<()> {
    take_media(offer, media_dir)?;
    offer.keep(files)
}

/// Keeps `offer`'s media in `media_dir`, all a restore of My map needs of the file; one changed since it was read is
/// refused.
pub fn take_media(offer: &PackFile, media_dir: &Path) -> Result<()> {
    let mut zip = Archive::open(&offer.file)?;
    ensure!(zip.get(PACK, PACK_BYTES)? == offer.json, "the file changed since it was read");
    for (name, size) in &offer.media {
        let entry = zip.entry(&format!("{MEDIA}{name}"), *size)?;
        media::take(media_dir, name, entry, *size).with_context(|| format!("keep {name}"))?;
    }
    Ok(())
}

struct Archive(ZipArchive<BufReader<File>>);

impl Archive {
    fn open(file: &Path) -> Result<Self> {
        let zip =
            ZipArchive::new(BufReader::new(File::open(file).with_context(|| format!("open {}", file.display()))?)).context("not a pack")?;
        ensure!(zip.len() <= ENTRIES, "a pack of {} files", zip.len());
        // A name twice could mean either file.
        ensure!(!zip.has_duplicate_names(), "a pack holding a name twice");
        Ok(Self(zip))
    }

    fn has(&self, name: &str) -> bool {
        self.0.index_for_name(name).is_some()
    }

    /// The plain file `name`, of at most `most` bytes as its header says; the reader stops past them too.
    fn entry(&mut self, name: &str, most: u64) -> Result<impl Read + '_> {
        let entry = self.0.by_name(name).map_err(|_| anyhow!("a pack without {name}"))?;
        let plain = matches!(entry.compression(), CompressionMethod::Stored | CompressionMethod::Deflated);
        ensure!(entry.is_file() && plain && !entry.encrypted(), "{name} is not a plain file");
        ensure!(entry.size() <= most, "{name} is past {most} bytes");
        Ok(entry.take(most + 1))
    }

    fn get(&mut self, name: &str, most: u64) -> Result<Vec<u8>> {
        disk::bounded(self.entry(name, most)?, most).with_context(|| format!("read {name}"))
    }

    fn size(&self, name: &str) -> Option<u64> {
        Some(self.0.by_index_data(self.0.index_for_name(name)?).ok()?.size())
    }
}
