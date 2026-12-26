//! PE image headers: a game's version, an image's architecture and file version, an executable's icon, a DLL's exports
//! and their code.

mod icon;

use std::{
    fs::{self, File},
    io::{self, Cursor, Read, Seek, SeekFrom},
    path::Path,
};

pub use icon::icon;

pub const X64: u16 = 0x8664;
pub const X86: u16 = 0x14c;

#[derive(Debug, PartialEq, Eq)]
pub struct Header {
    pub machine: u16,
    /// The catalog's `supportedVersions` hold this for the game executable.
    pub timestamp: u32,
    pub size_of_image: u32,
}

struct Coff {
    pe: usize,
    machine: u16,
    sections: usize,
    timestamp: u32,
    optional_size: usize,
}

fn read_coff(reader: &mut (impl Read + Seek)) -> Option<Coff> {
    let mut dos = [0u8; 64];
    reader.read_exact(&mut dos).ok()?;
    if &dos[..2] != b"MZ" {
        return None;
    }
    let pe = u32_at(&dos, 60)?;
    reader.seek(SeekFrom::Start(pe.into())).ok()?;
    // Signature (4) plus full 20-byte COFF file header.
    let mut head = [0u8; 24];
    reader.read_exact(&mut head).ok()?;
    if &head[..4] != b"PE\0\0" {
        return None;
    }
    Some(Coff {
        pe: pe as usize,
        machine: u16::from_le_bytes([head[4], head[5]]),
        sections: u16::from_le_bytes([head[6], head[7]]) as usize,
        timestamp: u32::from_le_bytes([head[8], head[9], head[10], head[11]]),
        optional_size: u16::from_le_bytes([head[20], head[21]]) as usize,
    })
}

/// Reads only the headers: game executables can be gigabytes.
pub fn header(path: &Path) -> Option<Header> {
    read_header(&mut File::open(path).ok()?)
}

/// The header of an image whose first bytes are in memory, as a loaded module's first page.
pub fn header_of(bytes: &[u8]) -> Option<Header> {
    read_header(&mut Cursor::new(bytes))
}

fn read_header(reader: &mut (impl Read + Seek)) -> Option<Header> {
    let coff = read_coff(reader)?;
    // The optional header follows the COFF one just read; `SizeOfImage` sits at 56 in both PE32 and PE32+. A
    // hand-made image may lack it and still be a header: the machine and the stamp are all some callers use.
    let mut optional = [0u8; 60];
    let size_of_image =
        if coff.optional_size >= optional.len() && reader.read_exact(&mut optional).is_ok() { u32_at(&optional, 56)? } else { 0 };
    Some(Header { machine: coff.machine, timestamp: coff.timestamp, size_of_image })
}

/// The RVA of an exported function.
pub fn export(path: &Path, name: &str) -> Option<u32> {
    export_slot(path, name).map(|(_, rva)| rva)
}

/// An exported function's export table slot and the RVA the slot holds: the slot is what a loaded image's
/// callers read, so a new RVA there redirects every caller that resolves the name after it.
pub fn export_slot(path: &Path, name: &str) -> Option<(u32, u32)> {
    export_slot_of(&fs::read(path).ok()?, name)
}

/// `export_slot` of an image already read, so a caller's header and exports come from one snapshot.
pub fn export_slot_of(image: &[u8], name: &str) -> Option<(u32, u32)> {
    let coff = read_coff(&mut Cursor::new(image))?;
    export_entry(image, &coff, name)
}

/// Where an image whose first bytes are in memory lists its import table, and the table's RVA; `None` when it has none.
pub fn import_directory_of(bytes: &[u8]) -> Option<(usize, u32)> {
    let coff = read_coff(&mut Cursor::new(bytes))?;
    let at = directory_at(bytes, &coff, IMPORTS)?;
    let rva = u32_at(bytes, at)?;
    (rva != 0).then_some((at, rva))
}

/// The first `len` raw bytes of an exported function in the file on disk (forwarders skipped).
pub fn code(path: &Path, name: &str, len: usize) -> Option<Vec<u8>> {
    let image = fs::read(path).ok()?;
    let coff = read_coff(&mut Cursor::new(&image))?;
    let (_, rva) = export_entry(&image, &coff, name)?;
    section_slice(&image, &coff, rva)?.get(..len).map(<[u8]>::to_vec)
}

/// The file version its version resource gives (`VS_FIXEDFILEINFO`); reads the headers and the resources only.
pub fn version(path: &Path) -> Option<[u16; 4]> {
    let (resources, root) = resources(&mut File::open(path).ok()?, usize::MAX).ok()??;
    let (info, _) = named(&resources, root, below(resource(&resources, 0, Some(RT_VERSION))?)?, None, None)?;
    let at = (0..info.len()).step_by(4).find(|&at| u32_at(info, at) == Some(0xFEEF_04BD) && u32_at(info, at + 4) == Some(0x1_0000))?;
    let (high, low) = (u32_at(info, at + 8)?, u32_at(info, at + 12)?);
    Some([(high >> 16) as u16, high as u16, (low >> 16) as u16, low as u16])
}

const EXPORTS: usize = 0;
const IMPORTS: usize = 1;
const RESOURCES: usize = 2;
const RT_VERSION: u32 = 16;
const SUBDIRECTORY: u32 = 0x8000_0000;

/// The bytes of the section holding the resource directory, from the directory's start, and the directory's RVA; the
/// file's first 4096 bytes and that span are all that is read. `Ok(None)`: no resources, a span out of bounds or over
/// `largest`.
fn resources(file: &mut File, largest: usize) -> io::Result<Option<(Vec<u8>, u32)>> {
    let mut headers = Vec::with_capacity(4096);
    file.by_ref().take(4096).read_to_end(&mut headers)?;
    let span = || {
        let coff = read_coff(&mut Cursor::new(&headers))?;
        let (root, _) = directory(&headers, &coff, RESOURCES)?;
        let (start, end) = section_span(&headers, &coff, root)?;
        Some((root, start, end))
    };
    let Some((root, start, end)) = span() else { return Ok(None) };
    if end - start > largest || end as u64 > file.metadata()?.len() {
        return Ok(None);
    }
    let mut resources = vec![0; end - start];
    file.seek(SeekFrom::Start(start as u64))?;
    file.read_exact(&mut resources)?;
    Ok(Some((resources, root)))
}

/// The directory a resource entry leads to, as an offset in the resources.
fn below(entry: u32) -> Option<usize> {
    (entry & SUBDIRECTORY != 0).then_some((entry & !SUBDIRECTORY) as usize)
}

/// In a type's names directory at `names`: the data of the name `name` (else the first) and its language, `language`
/// when the name has it, else its first.
fn named(resources: &[u8], root: u32, names: usize, name: Option<u32>, language: Option<u32>) -> Option<(&[u8], u32)> {
    let languages = below(resource(resources, names, name)?)?;
    let language = language.filter(|&id| resource(resources, languages, Some(id)).is_some()).or(u32_at(resources, languages + 16))?;
    Some((data(resources, root, resource(resources, languages, Some(language))?)?, language))
}

/// The bytes of a resource entry that is data, not a directory; `root` is the directory's RVA.
fn data(resources: &[u8], root: u32, entry: u32) -> Option<&[u8]> {
    if entry & SUBDIRECTORY != 0 {
        return None;
    }
    let at = entry as usize;
    let from = u32_at(resources, at)?.checked_sub(root)? as usize;
    resources.get(from..from.checked_add(u32_at(resources, at + 4)? as usize)?)
}

/// In the resource directory at `at`: the target of the entry `id`, else of the first.
fn resource(resources: &[u8], at: usize, id: Option<u32>) -> Option<u32> {
    let count = u16_at(resources, at + 12)? as usize + u16_at(resources, at + 14)? as usize;
    let entry = (0..count).map(|n| at + 16 + 8 * n).find(|&entry| id.is_none_or(|id| u32_at(resources, entry) == Some(id)))?;
    u32_at(resources, entry + 4)
}

/// Where data directory `index` is listed: the offset of its RVA, its size after it.
fn directory_at(image: &[u8], coff: &Coff, index: usize) -> Option<usize> {
    let start = coff.pe.checked_add(24)?;
    let optional = image.get(start..start.checked_add(coff.optional_size)?)?;
    let count_at = match u16_at(optional, 0)? {
        0x20b => 108,
        0x10b => 92,
        _ => return None,
    };
    if u32_at(optional, count_at)? as usize <= index {
        return None;
    }
    let at = count_at + 4 + 8 * index;
    (at + 8 <= optional.len()).then_some(start + at)
}

/// Data directory `index`: its RVA and size; `None` when the image has none.
fn directory(image: &[u8], coff: &Coff, index: usize) -> Option<(u32, u32)> {
    let at = directory_at(image, coff, index)?;
    let (rva, size) = (u32_at(image, at)?, u32_at(image, at + 4)?);
    (rva != 0).then_some((rva, size))
}

fn export_entry(image: &[u8], coff: &Coff, name: &str) -> Option<(u32, u32)> {
    let (directory, directory_size) = directory(image, coff, EXPORTS)?;
    if directory_size < 40 {
        return None;
    }
    let exports = section_slice(image, coff, directory)?;
    let num_functions = u32_at(exports, 20)? as usize;
    let num_names = u32_at(exports, 24)? as usize;
    let functions_rva = u32_at(exports, 28)?;
    let functions = section_slice(image, coff, functions_rva)?;
    let names = section_slice(image, coff, u32_at(exports, 32)?)?;
    let ordinals = section_slice(image, coff, u32_at(exports, 36)?)?;
    if functions.len() < num_functions.checked_mul(4)?
        || names.len() < num_names.checked_mul(4)?
        || ordinals.len() < num_names.checked_mul(2)?
    {
        return None;
    }
    (0..num_names).find_map(|n| {
        let name_slice = section_slice(image, coff, u32_at(names, 4 * n)?)?;
        let end = name_slice.iter().position(|b| *b == 0)?;
        if &name_slice[..end] != name.as_bytes() {
            return None;
        }
        let ordinal = u16_at(ordinals, 2 * n)? as usize;
        if ordinal >= num_functions {
            return None;
        }
        let rva = u32_at(functions, 4 * ordinal)?;
        // Zero is an empty EAT slot; an RVA inside the export directory is a forwarder string.
        let function = (rva != 0 && !(directory..directory.saturating_add(directory_size)).contains(&rva)).then_some(rva)?;
        Some((functions_rva.checked_add(4 * ordinal as u32)?, function))
    })
}

/// The file-backed tail of the section holding `rva`, starting at `rva`.
fn section_slice<'a>(image: &'a [u8], coff: &Coff, rva: u32) -> Option<&'a [u8]> {
    let (start, end) = section_span(image, coff, rva)?;
    image.get(start..end)
}

/// Where `section_slice` lies in the file; `headers` need hold only up to the section table.
fn section_span(headers: &[u8], coff: &Coff, rva: u32) -> Option<(usize, usize)> {
    let table = coff.pe.checked_add(24)?.checked_add(coff.optional_size)?;
    (0..coff.sections).find_map(|n| {
        let at = table + 40 * n;
        let (virtual_size, va, raw_size, raw) =
            (u32_at(headers, at + 8)?, u32_at(headers, at + 12)?, u32_at(headers, at + 16)?, u32_at(headers, at + 20)?);
        let size = virtual_size.max(raw_size);
        if !(va..va.checked_add(size)?).contains(&rva) {
            return None;
        }
        let in_section = (rva - va) as usize;
        if in_section >= raw_size as usize {
            return None;
        }
        let offset = (raw as usize).checked_add(in_section)?;
        Some((offset, (raw as usize).checked_add(raw_size as usize)?))
    })
}

fn u16_at(buf: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(buf.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(buf: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_header_and_rejects_non_pe() {
        let mut image = vec![0u8; 0x98 + 96];
        image[..2].copy_from_slice(b"MZ");
        image[60..64].copy_from_slice(&0x80u32.to_le_bytes());
        image[0x80..0x84].copy_from_slice(b"PE\0\0");
        image[0x84..0x86].copy_from_slice(&X64.to_le_bytes());
        image[0x88..0x8C].copy_from_slice(&1_793_791_052u32.to_le_bytes());
        image[0x94..0x96].copy_from_slice(&96u16.to_le_bytes());
        image[0x98 + 56..0x98 + 60].copy_from_slice(&0x2000u32.to_le_bytes());
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let exe = dir.join("game.exe");
        fs::write(&exe, &image).unwrap();
        assert_eq!(header(&exe), Some(Header { machine: X64, timestamp: 1_793_791_052, size_of_image: 0x2000 }));
        assert_eq!(header_of(&image), header(&exe));
        assert_eq!(export(&exe, "Run"), None);
        // Truncated right after TimeDateStamp leaves the COFF header incomplete; inside `SizeOfImage` only that is lost.
        fs::write(&exe, &image[..0x8C]).unwrap();
        assert!(super::header(&exe).is_none());
        assert_eq!(header_of(&image[..0x98 + 58]).map(|header| (header.timestamp, header.size_of_image)), Some((1_793_791_052, 0)));
        fs::write(&exe, b"not an image at all, just text padding to 64 bytes......").unwrap();
        assert!(super::header(&exe).is_none());
        assert!(export(&exe, "Run").is_none());
        assert!(super::header(&dir.join("missing.exe")).is_none());
    }

    // Any system DLL exports this; the RVA must point inside the image.
    #[test]
    fn finds_an_export() {
        let dll = Path::new(r"C:\Windows\System32\kernel32.dll");
        let rva = export(dll, "LoadLibraryW").unwrap();
        assert!(rva > 0x1000 && rva < fs::metadata(dll).unwrap().len() as u32 * 2);
        assert_eq!(export(dll, "NoSuchExport"), None);
        assert_eq!(export(dll, "AcquireSRWLockExclusive"), None, "forwarded to ntdll");
    }

    #[test]
    fn reads_raw_export_bytes_and_skips_missing_or_short() {
        let mut image = vec![0u8; 0x300];
        let (pe, opt, dir, sec, raw) = (0x80usize, 0x98usize, 0x108usize, 0x188usize, 0x200usize);
        image[..2].copy_from_slice(b"MZ");
        image[60..64].copy_from_slice(&(pe as u32).to_le_bytes());
        image[pe..pe + 4].copy_from_slice(b"PE\0\0");
        image[pe + 4..pe + 6].copy_from_slice(&X64.to_le_bytes());
        image[pe + 6..pe + 8].copy_from_slice(&1u16.to_le_bytes());
        image[pe + 20..pe + 22].copy_from_slice(&((sec - opt) as u16).to_le_bytes());
        image[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
        image[opt + 108..opt + 112].copy_from_slice(&1u32.to_le_bytes());
        // Export directory at RVA 0x1000, size 0x40.
        image[dir..dir + 4].copy_from_slice(&0x1000u32.to_le_bytes());
        image[dir + 4..dir + 8].copy_from_slice(&0x40u32.to_le_bytes());
        // One section: VirtualSize 0x100, VA 0x1000, SizeOfRawData 0x100, PointerToRawData 0x200.
        image[sec + 8..sec + 12].copy_from_slice(&0x100u32.to_le_bytes());
        image[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        image[sec + 16..sec + 20].copy_from_slice(&0x100u32.to_le_bytes());
        image[sec + 20..sec + 24].copy_from_slice(&(raw as u32).to_le_bytes());
        // Export directory: 2 functions, 2 names; functions @ 0x1040, names @ 0x1048, ordinals @ 0x1050.
        image[raw + 20..raw + 24].copy_from_slice(&2u32.to_le_bytes());
        image[raw + 24..raw + 28].copy_from_slice(&2u32.to_le_bytes());
        image[raw + 28..raw + 32].copy_from_slice(&0x1040u32.to_le_bytes());
        image[raw + 32..raw + 36].copy_from_slice(&0x1048u32.to_le_bytes());
        image[raw + 36..raw + 40].copy_from_slice(&0x1050u32.to_le_bytes());
        // Function 0: RVA 0x1010 (inside export directory = forwarder), Function 1: RVA 0x1080 (code).
        image[raw + 0x40..raw + 0x44].copy_from_slice(&0x1010u32.to_le_bytes());
        image[raw + 0x44..raw + 0x48].copy_from_slice(&0x1080u32.to_le_bytes());
        // Name 0 ("Fwd") @ 0x1060, Name 1 ("Run") @ 0x1064; ordinals 0, 1.
        image[raw + 0x48..raw + 0x4c].copy_from_slice(&0x1060u32.to_le_bytes());
        image[raw + 0x4c..raw + 0x50].copy_from_slice(&0x1064u32.to_le_bytes());
        image[raw + 0x50..raw + 0x52].copy_from_slice(&0u16.to_le_bytes());
        image[raw + 0x52..raw + 0x54].copy_from_slice(&1u16.to_le_bytes());
        image[raw + 0x60..raw + 0x68].copy_from_slice(b"Fwd\0Run\0");
        let stub = [0x4c, 0x8b, 0xd1, 0xb8, 0xc2, 0x00, 0x00, 0x00];
        image[raw + 0x80..raw + 0x88].copy_from_slice(&stub);

        let temp = tempfile::tempdir().unwrap();
        let dll = temp.path().join("stub.dll");
        fs::write(&dll, &image).unwrap();
        assert_eq!(code(&dll, "Run", 8).as_deref(), Some(stub.as_slice()));
        assert_eq!(export_slot(&dll, "Run"), Some((0x1044, 0x1080)), "the second slot of the table at 0x1040");
        assert_eq!(code(&dll, "Run", 0x90), None, "past the section's raw size");
        assert_eq!(code(&dll, "Fwd", 8), None, "forwarders are skipped");
        assert_eq!(code(&dll, "Missing", 8), None);

        // Zero data directories rejects exports.
        let mut zero_dirs = image.clone();
        zero_dirs[opt + 108..opt + 112].copy_from_slice(&0u32.to_le_bytes());
        fs::write(&dll, &zero_dirs).unwrap();
        assert_eq!(code(&dll, "Run", 8), None);

        // Name in zero-filled virtual tail past SizeOfRawData is rejected.
        let mut tail_name = image.clone();
        tail_name[sec + 16..sec + 20].copy_from_slice(&0x80u32.to_le_bytes());
        tail_name[raw + 0x4c..raw + 0x50].copy_from_slice(&0x1090u32.to_le_bytes());
        tail_name[raw + 0x70..raw + 0x78].copy_from_slice(&stub);
        tail_name[raw + 0x44..raw + 0x48].copy_from_slice(&0x1070u32.to_le_bytes());
        tail_name[raw + 0x90..raw + 0x94].copy_from_slice(b"Run\0");
        fs::write(&dll, &tail_name).unwrap();
        assert_eq!(code(&dll, "Run", 8), None);

        // Ordinal >= NumberOfFunctions is rejected.
        let mut bad_ordinal = image.clone();
        bad_ordinal[raw + 20..raw + 24].copy_from_slice(&1u32.to_le_bytes());
        fs::write(&dll, &bad_ordinal).unwrap();
        assert_eq!(code(&dll, "Run", 8), None);

        // Truncated export address table (NumberOfFunctions past raw end) is rejected.
        let mut bad_eat = image.clone();
        bad_eat[raw + 20..raw + 24].copy_from_slice(&49u32.to_le_bytes());
        fs::write(&dll, &bad_eat).unwrap();
        assert_eq!(export(&dll, "Run"), None);
        assert_eq!(code(&dll, "Run", 8), None);

        // Zero EAT slot for a named export is treated as missing.
        let mut zero_slot = image.clone();
        zero_slot[raw + 0x44..raw + 0x48].copy_from_slice(&0u32.to_le_bytes());
        fs::write(&dll, &zero_slot).unwrap();
        assert_eq!(export(&dll, "Run"), None);
        assert_eq!(code(&dll, "Run", 8), None);

        // Oversized NumberOfNames fails promptly without probing past the section.
        let mut huge_names = image;
        huge_names[raw + 24..raw + 28].copy_from_slice(&u32::MAX.to_le_bytes());
        fs::write(&dll, &huge_names).unwrap();
        assert_eq!(code(&dll, "Missing", 8), None);

        let ntdll = Path::new(r"C:\Windows\System32\ntdll.dll");
        assert_eq!(code(ntdll, "NtCreateThreadEx", 8).map(|b| b.len()), Some(8));
        assert_eq!(code(ntdll, "NtWriteVirtualMemory", 8).map(|b| b.len()), Some(8));
    }

    #[test]
    fn reads_the_file_version_of_a_system_dll() {
        let [major, ..] = version(Path::new(r"C:\Windows\System32\kernel32.dll")).unwrap();
        assert_eq!(major, 10);
        assert_eq!(version(Path::new(r"C:\Windows\System32\missing.dll")), None);
    }

    #[test]
    fn a_first_page_in_memory_reads_as_the_file_does() {
        for (path, machine) in [(r"C:\Windows\System32\kernel32.dll", X64), (r"C:\Windows\SysWOW64\kernel32.dll", X86)] {
            let page = &fs::read(path).unwrap()[..4096];
            let header = header_of(page).unwrap();
            assert_eq!(header.machine, machine);
            assert!(header.size_of_image >= 0x1000);
            assert_eq!(Some(header), self::header(Path::new(path)));
        }
    }
}
