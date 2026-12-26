use std::{fmt, path::Path, sync::Arc};

use model::{Install, Origin, Ref, StoreId, normalize_folder};
use serde::{Deserialize, Serialize};

use super::game::Title;

/// A library game: `store:<store id>@<folder>` for a launcher's install, `exe:<path>` for an executable the user picked
/// apart from one, else a catalog record's `Ref` as text (a browsed game, or a key an older build wrote: `moved` takes
/// it to its install's). No source is named `store` or `exe`.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GameId(Arc<str>);

const STORE: &str = "store:";
const EXE: &str = "exe:";

impl GameId {
    /// The game an install is on its own.
    pub(crate) fn of(install: &Install) -> Self {
        match &install.origin {
            Origin::Launcher(id) => Self::store(id, &install.location),
            Origin::Picked(exe) => Self::exe(exe),
        }
    }

    pub(crate) fn store(id: &StoreId, location: &Path) -> Self {
        Self(format!("{STORE}{}@{}", id.as_str().to_lowercase(), normalize_folder(location)).into())
    }

    /// A collection member. `|` cannot occur in a Windows folder; the title id is opaque catalog data.
    pub(super) fn member(&self, (source, title): Title<'_>) -> Self {
        Self(format!("{self}|{}:{}", source.as_str(), crate::storage::name(title)).into())
    }

    pub(super) fn at_install(&self, base: &Self) -> Self {
        let Some((_, member)) = self.0.rsplit_once('|') else { return base.clone() };
        Self(format!("{base}|{member}").into())
    }

    pub(super) fn collection(&self) -> Option<&str> {
        let (base, _) = self.0.rsplit_once('|')?;
        base.starts_with(STORE).then_some(base)
    }

    pub fn exe(path: &Path) -> Self {
        Self(format!("{EXE}{}", normalize_folder(path)).into())
    }

    /// The file it is named by, when that is in `folder`.
    pub(super) fn file_in(&self, folder: &Path) -> Option<&str> {
        model::file_in(folder, self.0.strip_prefix(EXE)?)
    }

    pub fn record(record: &Ref) -> Self {
        Self(record.to_string().into())
    }

    /// Each of `keys` that `moved_to` gives a new one, with it.
    pub(crate) fn moves<'a>(keys: impl Iterator<Item = &'a Self>, moved_to: impl Fn(&Self) -> Option<Self>) -> Vec<(Self, Self)> {
        keys.filter_map(|key| Some((key.clone(), moved_to(key)?))).collect()
    }

    /// An id as printed (`--launch`); `None` when empty.
    pub fn parse(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.into()))
    }

    /// The record of a game no install keys.
    pub(crate) fn as_record(&self) -> Option<Ref> {
        (!self.0.starts_with(STORE) && !self.0.starts_with(EXE)).then(|| Ref::parse(&self.0)).flatten()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_install_keys_by_its_id_and_folder_and_only_a_record_reads_back() {
        let steam = StoreId::parse("steam:1").unwrap();
        let id = GameId::store(&steam, Path::new("D:/Games/Echoes/"));
        assert_eq!(id, GameId::store(&steam, Path::new(r"d:\games\echoes")));
        assert_eq!(id.as_str(), r"store:steam:1@d:\games\echoes");
        assert_eq!(GameId::exe(Path::new("C:/X/Game.exe")).as_str(), r"exe:c:\x\game.exe");
        assert_eq!((id.as_record(), GameId::exe(Path::new("x")).as_record()), (None, None));
        let record = Ref::parse("wand:1").unwrap();
        assert_eq!(GameId::record(&record).as_record(), Some(record));
    }
}
