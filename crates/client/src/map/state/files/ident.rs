//! Which map a folder of `map_data` is: a folder's name is a hash past a bound and cannot be read back, so each
//! one names its map in `ident.json`.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use model::Ref;
use serde::{Deserialize, Serialize};

use crate::{
    map::state::{Look, View},
    storage::{self, MapFiles, Paths, Stored, text_of},
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::map::state) struct Ident {
    /// A `Ref` as `source:id`.
    map: String,
    /// What the map was called when last opened, for lists that cannot ask its source.
    title: String,
}

impl Ident {
    /// The identity of `id`'s folder: a folder from before it, or of another map, is marked for the next write.
    pub(in crate::map::state) fn load(file: PathBuf, id: &Ref) -> Stored<Self> {
        let mut ident = Stored::<Self>::load(file);
        let name = id.to_string();
        if ident.map != name {
            ident.get_mut().map = name;
        }
        ident
    }

    pub(in crate::map::state) fn set_title(ident: &mut Stored<Self>, title: &str) {
        if !title.is_empty() && ident.title != title {
            ident.get_mut().title = title.to_owned();
        }
    }
}

/// A map with a folder of its own.
pub struct Known {
    pub id: Ref,
    /// Empty before the map was opened by a build that names it.
    pub title: String,
}

/// The maps with a folder of their own on disk, in no order (blocking: a folder scan); an error when a folder does not
/// read, as a map left out reads as gone. A folder with no identity file is named by its own and its source's folder
/// names, unless a long id hashed them: that one waits for its map to be opened.
pub fn known(paths: &Paths) -> io::Result<Vec<Known>> {
    let mut known = Vec::new();
    for source in folders(&paths.map_data())? {
        for folder in folders(&source)? {
            let ident = Stored::<Ident>::load(MapFiles::at(folder.clone()).ident());
            let named = || {
                let (source, map) = (folder.parent()?.file_name()?.to_str()?, folder.file_name()?.to_str()?);
                Ref::parse(&format!("{}:{}", text_of(source)?, text_of(map)?))
            };
            known.extend(Ref::parse(&ident.map).or_else(named).map(|id| Known { id, title: ident.title.clone() }));
        }
    }
    Ok(known)
}

/// The layers of the map whose view was written last (blocking: a folder scan). Under a view they may be the view's:
/// that map is passed over.
pub(crate) fn last_look(paths: &Paths) -> Option<Look> {
    let maps = folders(&paths.map_data()).ok()?.into_iter().flat_map(|source| folders(&source).unwrap_or_default());
    let shown = |map| {
        let file = MapFiles::at(map).view();
        Some((fs::metadata(&file).ok()?.modified().ok()?, file))
    };
    let mut views: Vec<_> = maps.filter_map(shown).collect();
    views.sort_unstable_by(|a, b| b.cmp(a));
    views.into_iter().filter_map(|(_, file)| storage::read::<View>(&file)).find(|view| view.active.is_none()).map(|view| view.look)
}

/// The folders in `dir`; none when it is missing.
fn folders(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let Some(entries) = disk::found(fs::read_dir(dir))? else { return Ok(Vec::new()) };
    let mut folders = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        }
    }
    Ok(folders)
}
