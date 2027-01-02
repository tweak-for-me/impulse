//! The app's own files in the data folder: `Paths` names them, `Stored` keeps one of them typed.
//! Blocking, in place and in order: the files are tiny and change on a click.

mod keys;
mod migrate;
#[cfg(test)]
mod temp;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

pub use disk::{Stored, VERSION, read};
use model::{Ref, SourceId};

pub(crate) use keys::{by_ref, hex, name, random_hex, text_of};
pub use migrate::migrate;
#[cfg(test)]
pub(crate) use temp::{TempPaths, temp_paths};

/// The milliseconds since 1970.
pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}

/// Now, and past `previous`: an edit wins over what it changed even when the clock went back.
pub(crate) fn stamp(previous: u64) -> u64 {
    now().max(previous.saturating_add(1))
}

/// The copy a file keyed by `GameId` keeps before its first game moves from a record's key to an install's
/// (`Stored::keep_copy`): an older build reads it.
pub(crate) const BEFORE_MOVES: &str = "v2";

/// The data folder: the only place that names the app's own files and folders.
#[derive(Clone)]
pub struct Paths(Arc<Path>);

macro_rules! entries {
    ($($name:ident: $entry:literal),* $(,)?) => {
        impl Paths {
            $(pub fn $name(&self) -> PathBuf {
                self.0.join($entry)
            })*
        }
    };
}

entries! {
    settings: "settings.json",
    theme: "theme.json",
    looks: "looks.json",
    bindings: "bindings.json",
    // Older builds' hotkeys, taken over once by `bindings`.
    hotkeys: "hotkeys.json",
    games: "games.json",
    picked: "picked.json",
    installs: "installs.json",
    // The game the library leaves to Linux's `impulse-proton`, for it to start.
    launch: "launch",
    docks: "docks.json",
    cameras: "cameras.json",
    // Older builds' keys of the overlay, taken over once by `bindings`.
    overlay: "overlay.json",
    minimap: "minimap.json",
    player: "player.json",
    map_screen: "map.json",
    resources: "resources.json",
    sync: "sync.json",
    // The sealed sign-in to Google Drive (`drive`).
    drive: "drive.dat",
    remote_devices: "remote.json",
    map_links: "map-links.json",
    own_maps: "own-maps.json",
    // Older builds' trainer links, taken over once by `selection`.
    trainer_links: "trainer-links.json",
    selection: "selection.json",
    engines: "engines.json",
    // Older builds' state per map, taken over by `map::state` into `map_data`.
    map_state: "map-state",
    map_data: "map-data",
    // The user's pins' pictures and clips, of every map (`map::media`).
    map_media: "map-media",
    pictures: "art",
    tiles: "tiles",
    videos: "videos",
    plugins: "plugins",
    plugin_lock: "plugins.lock",
    plugin_layout: "layout.json",
    plugin_start: "plugin-start.json",
    plugin_cache: "plugin-cache",
    // The repositories of plugins the user follows, and what each last answered.
    repositories: "repositories.json",
    // Our overlay DLL's copies, one per build (`overlay`).
    overlay_dll: "overlay",
    // The cheat tables' source's own folder.
    tables: "tables",
    locales: "locales",
    update: "update.json",
    // A release that waits for Windows' permission (`updater::keep`).
    updates: "updates",
    window: "window.json",
}

impl Paths {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self(root.as_ref().into())
    }

    pub fn root(&self) -> &Path {
        &self.0
    }

    /// Map `map`'s folder of the user's state, under `map_data`.
    pub fn map_files(&self, map: &Ref) -> MapFiles {
        MapFiles(self.map_data().join(name(map.source().as_str())).join(name(map.id())))
    }

    /// The folder 0.7 gave `map` when its id is past `name`'s bound: named in full.
    pub(crate) fn unbounded_map_dir(&self, map: &Ref) -> Option<PathBuf> {
        let dir = self.map_data().join(keys::unbounded(map.source().as_str())).join(keys::unbounded(map.id()));
        (dir != self.map_files(map).0).then_some(dir)
    }
}

/// A map's folder: `ident.json`, `view.json`, `views.json`, `progress.json`, `presets/<id>.json`, `packs/<id>.json`.
pub struct MapFiles(PathBuf);

impl MapFiles {
    /// A map's folder found on disk, whatever its map.
    pub(crate) fn at(dir: PathBuf) -> Self {
        Self(dir)
    }

    pub fn dir(&self) -> &Path {
        &self.0
    }

    /// Its sibling, where the folder is made before it takes the name.
    pub(crate) fn staged(&self) -> Self {
        Self(self.0.with_extension("staged"))
    }

    pub(crate) fn view(&self) -> PathBuf {
        self.0.join("view.json")
    }

    pub(crate) fn views(&self) -> PathBuf {
        self.0.join("views.json")
    }

    pub(crate) fn ident(&self) -> PathBuf {
        self.0.join("ident.json")
    }

    pub(crate) fn progress(&self) -> PathBuf {
        self.0.join("progress.json")
    }

    pub(crate) fn preset(&self, id: &str) -> PathBuf {
        self.0.join("presets").join(format!("{}.json", name(id)))
    }

    /// The packs taken in, `<id>.json` each.
    pub(crate) fn packs(&self) -> PathBuf {
        self.0.join("packs")
    }

    pub(crate) fn pack(&self, id: &str) -> PathBuf {
        self.packs().join(format!("{}.json", name(id)))
    }
}

/// A source's folder of map states, under `map_state`; `v1`: the v1 files `migrate` moved there.
pub(crate) fn maps_of(map_state: &Path, source: &SourceId, v1: bool) -> PathBuf {
    let dir = map_state.join(name(source.as_str()));
    if v1 { dir.join("v1") } else { dir }
}
