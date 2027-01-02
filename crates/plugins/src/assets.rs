//! The files a plugin brings. They are approved with the rest of it; each is checked again when it is read, as all of
//! them together are too many bytes to hash at every start.

use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind, SourceId};

use crate::{
    bundle::hash,
    manifest::{PICTURES, reserved},
    refused,
};

pub const FOLDER: &str = "assets/";
pub const MOST: usize = 512;
pub const FILE: u64 = 16 << 20;
pub const TOTAL: u64 = 64 << 20;
const NAME: usize = 128;
const KINDS: [&str; 9] = ["png", "jpg", "jpeg", "webp", "svg", "wgsl", "ct", "json", "txt"];

/// Whether the file `name` of a plugin is checked when it is read, not at every start: an asset, or what its page shows.
pub fn late(name: &str) -> bool {
    // A module may be `icon.js`: what runs is always checked at the start.
    let icon = name.strip_prefix("icon.").is_some_and(|kind| PICTURES.contains(&kind));
    name.starts_with(FOLDER) || icon || matches!(name, "README.md" | "CHANGELOG.md")
}

/// Whether a plugin may bring the file `name` (`assets/icons/a.png`): it becomes a path and a part of a URL as it is.
pub fn check(name: &str) -> Result<()> {
    let plain = |part: &str| {
        !part.starts_with('.')
            && !part.ends_with('.')
            && part.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            && !reserved(part)
    };
    let inside = name.strip_prefix(FOLDER).context("not in assets/")?;
    ensure!(name.len() <= NAME && inside.split('/').all(|part| !part.is_empty() && plain(part)), "a name takes a-z, 0-9, - _ and .");
    let kind = name.rsplit_once('.').map(|(_, kind)| kind.to_ascii_lowercase());
    ensure!(kind.is_some_and(|kind| KINDS.contains(&kind.as_str())), "not one of {}", KINDS.join(", "));
    Ok(())
}

/// The assets of one installed version.
#[derive(Clone)]
pub struct Assets(Arc<Kept>);

struct Kept {
    dir: PathBuf,
    route: String,
    /// Lower-case hex sha256 by name.
    files: BTreeMap<String, String>,
}

impl Assets {
    /// `files`: every approved file of the version in `dir`.
    pub fn new(source: &SourceId, digest: &str, dir: PathBuf, files: &BTreeMap<String, String>) -> Self {
        let files = files.iter().filter(|(name, _)| late(name)).map(|(name, hash)| (name.clone(), hash.clone())).collect();
        Self(Arc::new(Kept { dir, route: model::extensions::assets(source, digest), files }))
    }

    #[cfg(test)]
    pub fn none() -> Self {
        Self::new(&SourceId::plugin("bare").unwrap(), "", PathBuf::new(), &BTreeMap::new())
    }

    pub fn is_empty(&self) -> bool {
        !self.0.files.keys().any(|name| name.starts_with(FOLDER))
    }

    /// The name of the asset the app's address `url` means. What only the page shows has no such address.
    pub fn named(&self, url: &str) -> Option<String> {
        url.strip_prefix(&self.0.route).map(|inside| format!("{FOLDER}{inside}"))
    }

    pub fn size(&self, name: &str) -> Option<u64> {
        self.0.files.get(name)?;
        std::fs::metadata(self.0.dir.join(name)).ok().filter(|m| m.is_file() && m.len() <= FILE).map(|m| m.len())
    }

    /// The file `name` as it was approved (blocking).
    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let approved = self.0.files.get(name);
        let approved = approved.ok_or_else(|| anyhow!("no file {name:.128}")).context(Failure::new(FailureKind::NotFound))?;
        let bytes = crate::read(&self.0.dir.join(name), FILE)?;
        if hash(&bytes) != *approved {
            return Err(refused(anyhow!("{name} changed since install: install it again")));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_asset_is_a_plain_name_of_a_known_kind() {
        for good in ["assets/a.png", "assets/icons/A-1_b.v2.svg", "assets/Game.CT"] {
            assert!(check(good).is_ok(), "{good}");
        }
        for bad in [
            "a.png",
            "assets/",
            "assets/a",
            "assets/a.exe",
            "assets/a.png/",
            "assets//a.png",
            "assets/../a.png",
            "assets/.a.png",
            "assets/a b.png",
            "assets/a%20b.png",
            "assets/nul.png",
            "assets/c:/a.png",
            "assets/b./a.png",
        ] {
            assert!(check(bad).is_err(), "{bad}");
        }
        assert!(check(&format!("assets/{}.png", "a".repeat(NAME))).is_err());
    }
}
