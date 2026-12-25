//! `locales/`: the user's `<tag>.ftl` over a shipped language and the fonts in `locales/fonts/` (blocking).

use std::{
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

const MAX_FTL: u64 = 512 * 1024;
const MAX_FONT: u64 = 32 * 1024 * 1024;

/// `<tag>.ftl` in `dir`, its lines ending in `\n`; `None` when absent, too big or not UTF-8.
pub fn read(dir: &Path, tag: &str) -> Option<String> {
    let path = dir.join(format!("{tag}.ftl"));
    let text = String::from_utf8(bounded(&path, MAX_FTL)?).inspect_err(|_| log::warn!("skipped {tag}.ftl: not UTF-8")).ok()?;
    Some(text.replace("\r\n", "\n"))
}

pub struct UserFont {
    pub name: String,
    pub bytes: Vec<u8>,
    pub file: Option<FontFile>,
}

/// GPUI takes the bytes. A paired device can request only the exact copy loaded at startup.
#[derive(Clone)]
pub struct FontFile {
    path: PathBuf,
    digest: [u8; 32],
}

// A link can be a desktop font, but it must not publish a file from another directory.
fn local(path: &Path) -> bool {
    path.ancestors().take(3).all(|part| {
        let Ok(meta) = fs::symlink_metadata(part) else { return false };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const REPARSE_POINT: u32 = 0x400;
            meta.file_attributes() & REPARSE_POINT == 0
        }
        #[cfg(not(windows))]
        !meta.is_symlink()
    })
}

impl FontFile {
    pub fn read(&self) -> Option<Vec<u8>> {
        if !local(&self.path) {
            return None;
        }
        let bytes = bounded(&self.path, MAX_FONT)?;
        (Sha256::digest(&bytes)[..] == self.digest).then_some(bytes)
    }
}

/// Each `.ttf` and `.otf` in `dir/fonts`, by its file name.
pub fn fonts(dir: &Path) -> Vec<UserFont> {
    let Ok(entries) = fs::read_dir(dir.join("fonts")) else { return Vec::new() };
    let font =
        |name: &str| Path::new(name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"));
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok().filter(|name| font(name))?;
            let path = entry.path();
            let bytes = bounded(&path, MAX_FONT)?;
            let file = local(&path).then(|| FontFile { path, digest: Sha256::digest(&bytes).into() });
            Some(UserFont { name, bytes, file })
        })
        .collect()
}

/// Writes `<tag>.ftl` into `dir`, never over a file there; `false` when one is.
pub fn export(dir: &Path, tag: &str, text: &str) -> io::Result<bool> {
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{tag}.ftl"));
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(error),
    };
    // A cut file would block the next export.
    file.write_all(text.as_bytes()).inspect_err(|_| drop(fs::remove_file(&path)))?;
    Ok(true)
}

/// A file's bytes, at most `most` of them; a missing file quietly `None`.
fn bounded(path: &Path, most: u64) -> Option<Vec<u8>> {
    let skipped = |error: &io::Error| {
        if error.kind() != ErrorKind::NotFound {
            log::warn!("skipped {}: {error}", path.file_name().unwrap_or_default().to_string_lossy());
        }
    };
    disk::bounded_file(path, most).inspect_err(skipped).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_languages_file_is_read_whole_unless_too_big_or_not_utf8() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(dir.join("pt-BR.ftl"), "hello = Olá\r\nbye = Tchau\r\n").unwrap();
        fs::write(dir.join("de.ftl"), vec![b'a'; MAX_FTL as usize + 1]).unwrap();
        fs::write(dir.join("fr.ftl"), [0xff, 0xfe, b'x']).unwrap();
        assert_eq!(read(dir, "pt-BR").as_deref(), Some("hello = Olá\nbye = Tchau\n"));
        assert!(read(dir, "de").is_none() && read(dir, "fr").is_none() && read(dir, "it").is_none());
    }

    #[test]
    fn fonts_are_the_ttf_and_otf_files() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::create_dir(dir.join("fonts")).unwrap();
        for name in ["Custom.TTF", "Extra.otf", "notes.txt"] {
            fs::write(dir.join("fonts").join(name), b"font").unwrap();
        }
        let fonts_on_disk = fonts(dir);
        let face = &fonts_on_disk[0];
        let file = face.file.as_ref().unwrap();
        assert_eq!(file.read().as_deref(), Some(face.bytes.as_slice()));
        fs::write(dir.join("fonts").join(&face.name), b"edit").unwrap();
        assert!(file.read().is_none());
        let mut names: Vec<_> = fonts_on_disk.into_iter().map(|font| font.name).collect();
        names.sort();
        assert_eq!(names, ["Custom.TTF", "Extra.otf"]);
        assert!(fonts(&dir.join("missing")).is_empty());
    }

    #[test]
    fn export_writes_a_languages_file_once_and_never_overwrites() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("locales");
        assert!(export(&target, "pl", "hello = First\n").unwrap());
        assert!(!export(&target, "pl", "hello = Second\n").unwrap());
        assert_eq!(fs::read_to_string(target.join("pl.ftl")).unwrap(), "hello = First\n");
        assert!(export(&target, "en", "hello = Hi\n").unwrap(), "another language has a file of its own");
    }
}
