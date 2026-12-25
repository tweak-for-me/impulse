//! `installs.json`: the last scan's launcher installs. The list shows from them at start while the launchers are read
//! again.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
};

use launchers::Found;
use model::{AntiCheat, AppKind, Art, Image, Install, Match, Origin, Ref, StoreId, normalize_folder};
use serde::{Deserialize, Serialize};

use super::GameId;
use crate::storage::{Paths, Stored};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Installs {
    /// `installs` held an older shape: such a file reads as no scan.
    found: Option<Vec<Kept>>,
    /// A member's version file can disappear temporarily while the rest of the collection stays installed.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    members: BTreeSet<GameId>,
}

/// A `Found` with its ids as text.
#[derive(PartialEq, Serialize, Deserialize)]
struct Kept {
    store_id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    aliases: Vec<String>,
    location: PathBuf,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    alternates: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    extra: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exe: Option<String>,
    /// Pictures as text: a URL, else a file's path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cover: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hero: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    /// `TAGS`' names: a name this build does not know is left out, never the whole list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    anti_cheat: Vec<String>,
    matches: Vec<KeptMatch>,
}

// The file's names, apart from the enum's: a rename in code never empties a kept list.
const TAGS: [(AntiCheat, &str); 13] = [
    (AntiCheat::EasyAntiCheat, "eac"),
    (AntiCheat::BattlEye, "battleye"),
    (AntiCheat::EaAntiCheat, "ea"),
    (AntiCheat::PunkBuster, "punkbuster"),
    (AntiCheat::GameGuard, "gameguard"),
    (AntiCheat::Xigncode, "xigncode"),
    (AntiCheat::Ace, "ace"),
    (AntiCheat::Equ8, "equ8"),
    (AntiCheat::NetEase, "netease"),
    (AntiCheat::BlackCipher, "blackcipher"),
    (AntiCheat::Ricochet, "ricochet"),
    (AntiCheat::HackShield, "hackshield"),
    (AntiCheat::Vac, "vac"),
];

fn text(image: &Option<Image>) -> Option<String> {
    match image.as_ref()? {
        Image::Url(url) => Some(url.clone()),
        Image::File(path) => path.to_str().map(str::to_owned),
    }
}

fn image(text: &Option<String>) -> Option<Image> {
    let text = text.as_deref()?;
    let web = ["https://", "http://"].iter().any(|scheme| text.starts_with(scheme));
    if web { Some(Image::Url(text.to_owned())) } else { Path::new(text).is_absolute().then(|| Image::File(text.into())) }
}

#[derive(PartialEq, Serialize, Deserialize)]
struct KeptMatch {
    record: String,
    build: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    app: Option<String>,
    /// Absent from an older file: until the first scan rewrites it, such a start goes through the install's own launcher.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    via: Option<String>,
}

impl Kept {
    fn all(found: &[Found]) -> Vec<Self> {
        found.iter().filter_map(Self::of).collect()
    }

    fn of(found: &Found) -> Option<Self> {
        let install = &found.install;
        let matches = found.matches.iter().map(|m| KeptMatch {
            record: m.record.to_string(),
            build: m.build,
            app: m.app.clone(),
            via: m.via.as_ref().map(|id| id.as_str().to_owned()),
        });
        Some(Self {
            store_id: install.origin.store_id()?.as_str().to_owned(),
            aliases: install.aliases.iter().map(|id| id.as_str().to_owned()).collect(),
            location: install.location.clone(),
            alternates: install.alternates.clone(),
            label: install.label.clone(),
            extra: install.kind == AppKind::Extra,
            exe: install.exe.clone(),
            cover: text(&install.art.cover),
            hero: text(&install.art.hero),
            icon: text(&install.art.icon),
            anti_cheat: install.anti_cheat.iter().filter_map(|of| Some(TAGS.iter().find(|(tag, _)| tag == of)?.1.to_owned())).collect(),
            matches: matches.collect(),
        })
    }

    fn found(&self) -> Option<Found> {
        let install = Install {
            aliases: self.aliases.iter().filter_map(|id| StoreId::parse(id)).collect(),
            alternates: self.alternates.clone(),
            label: self.label.clone(),
            kind: if self.extra { AppKind::Extra } else { AppKind::Game },
            exe: self.exe.clone(),
            art: Art { cover: image(&self.cover), hero: image(&self.hero), icon: image(&self.icon) },
            anti_cheat: self.anti_cheat.iter().filter_map(|name| Some(TAGS.iter().find(|(_, tag)| tag == name)?.0)).collect(),
            ..Install::new(Origin::Launcher(StoreId::parse(&self.store_id)?), self.location.clone())
        };
        let matched = |m: &KeptMatch| {
            let via = m.via.as_deref().and_then(StoreId::parse);
            Some(Match { record: Ref::parse(&m.record)?, build: m.build, app: m.app.clone(), via })
        };
        Some(Found { install, matches: self.matches.iter().filter_map(matched).collect() })
    }
}

/// The last scan's installs; `None` before a first scan completed (blocking).
pub(super) fn kept(paths: &Paths) -> Option<(Vec<Found>, BTreeSet<GameId>)> {
    let scan = Stored::<Installs>::load(paths.installs());
    Some((scan.found.as_ref()?.iter().filter_map(Kept::found).collect(), scan.members.clone()))
}

/// The last scan's installs gone from the list, each with the one install new in `now` that it is: the same record's in
/// its folder, under another id of its launcher, or its app's in another folder that is there, moved or installed again
/// (blocking: a folder check per install new or gone). A folder whose parent is not there either (a drive or volume
/// unplugged) moves nothing, nor two candidates either way.
pub(super) fn moved(before: &[Found], now: &[Found]) -> Vec<(GameId, GameId)> {
    let ids = |list: &[Found]| list.iter().map(|found| GameId::of(&found.install)).collect::<HashSet<_>>();
    let (was, is) = (ids(before), ids(now));
    let mut new = HashMap::<GameId, &Found>::new();
    for found in now.iter().filter(|found| !was.contains(&GameId::of(&found.install))) {
        // A launcher may list a folder it no longer has.
        if matches!(found.install.location.try_exists(), Ok(true)) {
            new.entry(GameId::of(&found.install)).or_insert(found);
        }
    }
    let mut pairs = Vec::new();
    for old in before {
        let id = GameId::of(&old.install);
        if is.contains(&id) {
            continue;
        }
        let gone = left(&old.install.location);
        let same = |found: &Found| match normalize_folder(&found.install.location) == normalize_folder(&old.install.location) {
            true => found.matches.iter().any(|new| old.matches.iter().any(|had| had.record == new.record)),
            false => gone && found.install.origin.store_id() == old.install.origin.store_id(),
        };
        let mut same = new.iter().filter(|(_, found)| same(found));
        if let (Some((to, _)), None) = (same.next(), same.next()) {
            pairs.push((id, to.clone()));
        }
    }
    let taken = |to: &GameId| pairs.iter().filter(|(_, other)| other == to).count();
    pairs.iter().filter(|(_, to)| taken(to) == 1).cloned().collect()
}

/// Whether the folder is gone from a parent that is there; a folder that cannot be read is not gone.
fn left(location: &Path) -> bool {
    let parent = location.parent().filter(|parent| !parent.as_os_str().is_empty());
    matches!(location.try_exists(), Ok(false)) && parent.is_some_and(|parent| matches!(parent.try_exists(), Ok(true)))
}

/// Whether `found` is what the last scan kept (blocking).
pub(super) fn unchanged(paths: &Paths, found: &[Found]) -> bool {
    Stored::<Installs>::load(paths.installs()).found == Some(Kept::all(found))
}

/// Keeps `found` for the next start; an unchanged list is not written again (blocking).
pub(super) fn keep(paths: &Paths, found: &[Found], members: &BTreeSet<GameId>) {
    let found = Kept::all(found);
    let mut file = Stored::<Installs>::load(paths.installs());
    if file.found.as_ref() != Some(&found) || file.members != *members {
        file.edit(|file| {
            file.found = Some(found);
            file.members.clone_from(members);
        });
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use super::*;

    #[test]
    fn the_last_scan_is_kept_for_the_next_start_and_an_older_file_is_none() {
        let dir = env::temp_dir().join(format!("impulse-installs-{}", process::id()));
        let paths = Paths::new(dir.clone());
        assert!(kept(&paths).is_none());
        keep(&paths, &[], &BTreeSet::new());
        assert!(kept(&paths).is_some_and(|(list, _)| list.is_empty()));
        let install = Install {
            aliases: vec![StoreId::parse("epic:app").unwrap()],
            alternates: vec![r"E:\Library\Enshrouded".into()],
            label: Some("Enshrouded".into()),
            kind: AppKind::Extra,
            exe: Some("enshrouded.exe".into()),
            art: Art {
                cover: Some(Image::File(r"C:\Steam\cover.jpg".into())),
                hero: Some(Image::Url("https://cdn/h.jpg".into())),
                icon: None,
            },
            anti_cheat: vec![AntiCheat::EasyAntiCheat, AntiCheat::Vac],
            ..Install::new(Origin::Launcher(StoreId::parse("epic:ns:item:app").unwrap()), r"C:\Games\Enshrouded".into())
        };
        let matched =
            |id: &str, build, app: Option<&str>| Match { record: Ref::parse(id).unwrap(), build, app: app.map(str::to_owned), via: None };
        let through = Match { via: StoreId::parse("uplay:5"), ..matched("wand:3", None, None) };
        let matches = vec![matched("wand:1", Some(1793791052), Some("NoEAC")), matched("wand:2", None, None), through];
        keep(
            &paths,
            &[Found { install: install.clone(), matches: matches.clone() }, Found { install: install.clone(), matches: Vec::new() }],
            &BTreeSet::new(),
        );
        let (again, _) = kept(&paths).unwrap();
        assert_eq!((&again[0].install, &again[0].matches), (&install, &matches));
        assert!(again[1].matches.is_empty(), "an install no record names is kept too");

        fs::write(paths.installs(), r#"{"version": 2, "installs": [{"game": "wand:1"}]}"#).unwrap();
        assert!(kept(&paths).is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_anti_cheat_or_picture_this_build_cannot_read_is_left_out_not_the_install() {
        let dir = env::temp_dir().join(format!("impulse-installs-tags-{}", process::id()));
        let paths = Paths::new(dir.clone());
        fs::create_dir_all(&dir).unwrap();
        let kept_file = r#"{"version": 2, "found": [{"store_id": "steam:1", "location": "C:\\G", "cover": "relative.jpg",
            "anti_cheat": ["vac", "from-a-newer-build"], "matches": []}]}"#;
        fs::write(paths.installs(), kept_file).unwrap();
        let install = &kept(&paths).unwrap().0[0].install;
        assert_eq!((&install.art, install.anti_cheat.as_slice()), (&Art::default(), &[AntiCheat::Vac][..]));
        fs::remove_dir_all(&dir).unwrap();
    }
}
