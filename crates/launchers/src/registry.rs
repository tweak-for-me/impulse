use std::path::PathBuf;

pub use windows_registry::{CLASSES_ROOT, CURRENT_USER, Key, LOCAL_MACHINE};

pub const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
pub const INSTALL_LOCATION: &str = "InstallLocation";

const KEY_WOW64_64KEY: u32 = 0x0100;
const KEY_WOW64_32KEY: u32 = 0x0200;

/// Launchers are 32-bit and write under `WOW6432Node`; packaged apps live in the 64-bit view.
#[derive(Clone, Copy)]
pub enum View {
    Wow32,
    Wow64,
}

pub fn open(root: &Key, path: &str, view: View) -> Option<Key> {
    let flag = match view {
        View::Wow32 => KEY_WOW64_32KEY,
        View::Wow64 => KEY_WOW64_64KEY,
    };
    root.options().read().access(flag).open(path).ok()
}

pub fn string(key: &Key, name: &str) -> Option<String> {
    key.get_string(name).ok().filter(|s| !s.is_empty())
}

pub fn value(root: &Key, path: &str, name: &str, view: View) -> Option<String> {
    string(&open(root, path, view)?, name)
}

/// The folder a launcher registers as `name` of its `key`, when its `exe` is there.
pub fn launcher(key: &str, name: &str, exe: &str) -> Option<PathBuf> {
    let dir = PathBuf::from(value(LOCAL_MACHINE, key, name, View::Wow32)?);
    dir.join(exe).is_file().then_some(dir)
}

/// Reads `name` under `(root, path)` from the 64-bit view first, then the 32-bit view.
pub fn value_any(root: &Key, path: &str, name: &str) -> Option<String> {
    value(root, path, name, View::Wow64).or_else(|| value(root, path, name, View::Wow32))
}

/// One uninstall pass for Steam's library hints and EA's installer markers.
pub fn install_locations() -> Vec<(String, PathBuf)> {
    [View::Wow64, View::Wow32]
        .into_iter()
        .flat_map(|view| children(LOCAL_MACHINE, UNINSTALL, view))
        .filter_map(|(name, entry)| {
            let location = string(&entry, INSTALL_LOCATION)?;
            let dir = PathBuf::from(location.trim().trim_matches('"'));
            dir.is_absolute().then_some((name, dir))
        })
        .collect()
}

/// Subkeys of `(root, path)` opened read-only in `view`; empty if opening or enumeration fails.
pub fn children(root: &Key, path: &str, view: View) -> Vec<(String, Key)> {
    let Some(parent) = open(root, path, view) else {
        return Vec::new();
    };
    let Ok(names) = parent.keys() else {
        return Vec::new();
    };
    names.filter_map(|name| open(&parent, &name, view).map(|k| (name, k))).collect()
}
