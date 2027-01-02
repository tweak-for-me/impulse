//! Paths as the launchers write them, and as Windows resolves them.

use std::{
    fmt::Write,
    fs, io,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::{Component, Path, PathBuf},
};

use model::{Install, Origin};
use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_INFO, FileIdInfo, GetFileInformationByHandleEx},
};

/// A launcher's start executable as a path inside the install: relative, never a step up, never a URI (Steam's
/// `steam://open/tools` reads as a plain folder name).
pub(crate) fn inside(exe: &str) -> Option<String> {
    let exe = exe.trim().replace('/', "\\");
    let exe = exe.trim_start_matches(r".\");
    let inner = Path::new(exe).components().all(|part| matches!(part, Component::Normal(_)));
    (!exe.is_empty() && !exe.contains(':') && inner).then(|| exe.to_owned())
}

/// `text` as a part of a link.
pub(crate) fn percent(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// The path of an install's start executable, when it has one.
pub(crate) fn start_exe(install: &Install) -> Option<PathBuf> {
    match &install.origin {
        Origin::Picked(exe) => Some(exe.clone()),
        Origin::Launcher(_) => install.exe.as_ref().map(|exe| install.location.join(exe)),
    }
}

/// The location's final path is one of its folders too, for the process search: a library behind a junction, a
/// package on a mount.
pub(crate) fn with_final_path(mut install: Install) -> Install {
    let resolved = final_path(&install.location).filter(|resolved| !same_path(resolved, &install.location));
    if let Some(resolved) = resolved.filter(|resolved| !install.alternates.iter().any(|had| same_path(had, resolved))) {
        install.alternates.insert(0, resolved);
    }
    install
}

/// The path once links resolve, written as a process's image path is (blocking).
pub(crate) fn final_path(path: &Path) -> Option<PathBuf> {
    let resolved = fs::canonicalize(path).ok()?;
    let text = resolved.to_str()?;
    Some(match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}").into(),
        None => text.strip_prefix(r"\\?\").unwrap_or(text).into(),
    })
}

/// Links and Wine drive letters may name the same directory. Copies can have identical timestamps.
pub(crate) fn same_folder(a: &Path, b: &Path) -> bool {
    match (folder_id(a), folder_id(b)) {
        (Some(a), Some(b)) => a == b,
        _ => final_path(a).zip(final_path(b)).is_some_and(|(a, b)| same_path(&a, &b)),
    }
}

fn folder_id(path: &Path) -> Option<FILE_ID_INFO> {
    let folder = fs::File::options().access_mode(0).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0).open(path).ok()?;
    let mut id = FILE_ID_INFO::default();
    // SAFETY: the folder owns the handle; FileIdInfo writes exactly one FILE_ID_INFO.
    unsafe {
        GetFileInformationByHandleEx(
            HANDLE(folder.as_raw_handle()),
            FileIdInfo,
            std::ptr::from_mut(&mut id).cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    }
    .ok()?;
    // A file ID without its volume cannot distinguish two mounts.
    (id.VolumeSerialNumber != 0 && id.FileId.Identifier != [0; 16]).then_some(id)
}

pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    model::normalize_folder(a) == model::normalize_folder(b)
}

pub(crate) fn present(path: &Path) -> bool {
    exists(path, fs::Metadata::is_file)
}

// Protected store packages can refuse even a request for attributes.
pub(crate) fn exists(path: &Path, kind: fn(&fs::Metadata) -> bool) -> bool {
    fs::metadata(path).map_or_else(|e| e.kind() == io::ErrorKind::PermissionDenied, |meta| kind(&meta))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{stores::found, tests::junction};

    #[test]
    fn a_start_executable_stays_inside_its_install() {
        assert_eq!(inside("./Bin/Game.exe").as_deref(), Some(r"Bin\Game.exe"));
        assert_eq!(inside(" game.exe ").as_deref(), Some("game.exe"));
        for outside in ["", r"..\x.exe", r"C:\x.exe", "C:x.exe", r"\x.exe", r"a\..\x.exe", "steam://open/tools", "x.exe:alt"] {
            assert_eq!(inside(outside), None, "{outside}");
        }
    }

    #[test]
    fn a_location_behind_a_junction_also_counts_as_its_final_path() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path();
        let (real, link) = (base.join("real"), base.join("link"));
        fs::create_dir_all(&real).unwrap();
        junction(&link, &real);

        let install = with_final_path(found("steam:1", link.clone()).unwrap());
        let final_real = final_path(&real).unwrap();
        assert!(!final_real.to_string_lossy().starts_with(r"\\?\"), "{final_real:?}");
        assert!(install.alternates.iter().any(|folder| same_path(folder, &final_real)), "{:?}", install.alternates);
    }
}
