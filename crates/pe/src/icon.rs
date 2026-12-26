//! An executable's first icon group, assembled as an .ico file.

use std::{fs::File, io, path::Path};

use super::{below, named, resource, resources, u16_at};

// Icons sit in a few MiB: a larger section is not read for one.
const LARGEST_RESOURCES: usize = 32 << 20;
const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;
const LARGEST_COUNT: usize = 64;
// GRPICONDIR is 6 bytes, then 14 a GRPICONDIRENTRY; an ICONDIRENTRY is 16.
const DIRECTORY: usize = 6;
const GROUP_ENTRY: usize = 14;
const FILE_ENTRY: usize = 16;

/// The first icon group of the image at `path` as an .ico file (reads the headers and the resources only). `Err` only
/// when the file cannot be opened or read; `None` when it is no PE, has no resources, or no icon.
pub fn icon(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let Some((resources, root)) = resources(&mut File::open(path)?, LARGEST_RESOURCES)? else { return Ok(None) };
    Ok(assemble(&resources, root))
}

fn assemble(resources: &[u8], root: u32) -> Option<Vec<u8>> {
    let (group, language) = named(resources, root, below(resource(resources, 0, Some(RT_GROUP_ICON))?)?, None, None)?;
    if u16_at(group, 0)? != 0 || u16_at(group, 2)? != 1 {
        return None;
    }
    let count = (u16_at(group, 4)? as usize).min(LARGEST_COUNT);
    let icons = below(resource(resources, 0, Some(RT_ICON))?)?;
    let mut kept = Vec::new();
    let mut total = 0usize;
    for n in 0..count {
        let at = DIRECTORY + GROUP_ENTRY * n;
        let Some(entry) = group.get(at..at + GROUP_ENTRY) else { break };
        // The group's own language: another one's images may differ in size or depth.
        let image = u16_at(entry, 12).and_then(|id| named(resources, root, icons, Some(id.into()), Some(language)));
        let Some((image, _)) = image else { continue };
        // Entries may share one blob: the sum, not the section, bounds the file.
        total = total.checked_add(image.len())?;
        if total > LARGEST_RESOURCES {
            break;
        }
        kept.push((&entry[..8], image));
    }
    if kept.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(DIRECTORY + FILE_ENTRY * kept.len() + total);
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&u16::try_from(kept.len()).ok()?.to_le_bytes());
    let mut offset = DIRECTORY + FILE_ENTRY * kept.len();
    for (entry, image) in &kept {
        out.extend_from_slice(entry);
        out.extend_from_slice(&u32::try_from(image.len()).ok()?.to_le_bytes());
        out.extend_from_slice(&u32::try_from(offset).ok()?.to_le_bytes());
        offset = offset.checked_add(image.len())?;
    }
    for (_, image) in kept {
        out.extend_from_slice(image);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn put(buf: &mut [u8], at: usize, bytes: &[u8]) {
        buf[at..at + bytes.len()].copy_from_slice(bytes);
    }

    /// A PE image with a 0x100 byte section at RVA 0x1000, file offset 0x200; `resources` fill it when given.
    fn image(resources: Option<&[u8]>) -> Vec<u8> {
        let (pe, optional, section) = (0x80, 0x98, 0x120);
        let mut image = vec![0u8; 0x300];
        put(&mut image, 0, b"MZ");
        put(&mut image, 60, &(pe as u32).to_le_bytes());
        put(&mut image, pe, b"PE\0\0");
        put(&mut image, pe + 4, &crate::X64.to_le_bytes());
        put(&mut image, pe + 6, &1u16.to_le_bytes());
        put(&mut image, pe + 20, &((section - optional) as u16).to_le_bytes());
        put(&mut image, optional, &0x20bu16.to_le_bytes());
        put(&mut image, section + 8, &0x100u32.to_le_bytes());
        put(&mut image, section + 12, &0x1000u32.to_le_bytes());
        put(&mut image, section + 16, &0x100u32.to_le_bytes());
        put(&mut image, section + 20, &0x200u32.to_le_bytes());
        if let Some(resources) = resources {
            put(&mut image, optional + 108, &3u32.to_le_bytes());
            put(&mut image, optional + 128, &0x1000u32.to_le_bytes());
            put(&mut image, optional + 132, &0x100u32.to_le_bytes());
            put(&mut image, 0x200, resources);
        }
        image
    }

    /// Resources of an icon group in 0x409 naming icons 1 (not there) and 2 (`WRONG` in 0x407 first, `ICON2` in 0x409).
    fn resources() -> Vec<u8> {
        let mut r = vec![0u8; 0x100];
        let sub = 0x8000_0000u32;
        // A directory at `at` with one id entry leading to `to`.
        let directory = |r: &mut [u8], at: usize, id: u32, to: u32| {
            put(r, at + 14, &1u16.to_le_bytes());
            put(r, at + 16, &id.to_le_bytes());
            put(r, at + 20, &to.to_le_bytes());
        };
        // The root: type 3 at 0x20 and type 14 at 0x60.
        put(&mut r, 14, &2u16.to_le_bytes());
        put(&mut r, 16, &3u32.to_le_bytes());
        put(&mut r, 20, &(sub | 0x20).to_le_bytes());
        put(&mut r, 24, &14u32.to_le_bytes());
        put(&mut r, 28, &(sub | 0x60).to_le_bytes());
        directory(&mut r, 0x20, 2, sub | 0xE0);
        put(&mut r, 0xE0 + 14, &2u16.to_le_bytes());
        for (n, (language, to)) in [(0x407u32, 0x38u32), (0x409, 0x50)].into_iter().enumerate() {
            put(&mut r, 0xF0 + 8 * n, &language.to_le_bytes());
            put(&mut r, 0xF4 + 8 * n, &to.to_le_bytes());
        }
        directory(&mut r, 0x60, 1, sub | 0x78);
        directory(&mut r, 0x78, 0x409, 0x90);
        // Data entries: the icon in each language, then the group.
        put(&mut r, 0x38, &0x10D8u32.to_le_bytes());
        put(&mut r, 0x3C, &5u32.to_le_bytes());
        put(&mut r, 0xD8, b"WRONG");
        put(&mut r, 0x50, &0x10A0u32.to_le_bytes());
        put(&mut r, 0x54, &5u32.to_le_bytes());
        put(&mut r, 0x90, &0x10B0u32.to_le_bytes());
        put(&mut r, 0x94, &34u32.to_le_bytes());
        put(&mut r, 0xA0, b"ICON2");
        let group = 0xB0;
        put(&mut r, group + 2, &1u16.to_le_bytes());
        put(&mut r, group + 4, &2u16.to_le_bytes());
        for (n, id) in [1u16, 2].into_iter().enumerate() {
            let entry = group + 6 + 14 * n;
            put(&mut r, entry, &[16 * id as u8, 16 * id as u8]);
            put(&mut r, entry + 8, &9999u32.to_le_bytes());
            put(&mut r, entry + 12, &id.to_le_bytes());
        }
        r
    }

    #[test]
    fn a_group_is_assembled_from_its_own_languages_icons_without_those_it_lacks() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let exe = dir.join("game.exe");
        fs::write(&exe, image(Some(&resources()))).unwrap();
        let mut expected = vec![0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 0, 0, 0, 0];
        expected.extend_from_slice(&[5, 0, 0, 0, 22, 0, 0, 0]);
        expected.extend_from_slice(b"ICON2");
        assert_eq!(icon(&exe).unwrap(), Some(expected));
        fs::write(&exe, image(None)).unwrap();
        assert_eq!(icon(&exe).unwrap(), None, "no resources");
        fs::write(&exe, b"not an image at all, just text padding to 64 bytes......").unwrap();
        assert_eq!(icon(&exe).unwrap(), None, "not a PE");
        assert!(icon(&dir.join("missing.exe")).is_err());
    }

    #[test]
    fn a_system_executable_gives_an_ico_whose_first_image_lies_inside() {
        let ico = icon(Path::new(r"C:\Windows\regedit.exe")).unwrap().unwrap();
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert_eq!(ico[..4], [0, 0, 1, 0]);
        assert!(count >= 1);
        let length = u32::from_le_bytes(ico[14..18].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(ico[18..22].try_into().unwrap()) as usize;
        assert!(offset >= 6 + 16 * count && offset + length <= ico.len());
    }

    #[test]
    fn a_system_library_without_icons_gives_none() {
        assert_eq!(icon(Path::new(r"C:\Windows\System32\kernel32.dll")).unwrap(), None);
    }
}
