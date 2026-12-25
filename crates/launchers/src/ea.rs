use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};
use model::{Game, Install, normalize_folder};

use super::{
    command::{Ask, Command, plain},
    found, inside,
    registry::{LOCAL_MACHINE, View, children, string},
    store::{Store, store},
};

pub const STORE: Store = store!("origin", "EA");
const INSTALLER: &str = "__Installer";

/// What EA's installer leaves in every game it installs, in the copies other launchers sell too.
struct Manifest {
    ids: Vec<String>,
    title: Option<String>,
    exe: Option<String>,
}

impl Manifest {
    fn read(dir: &Path) -> Option<Self> {
        Self::parse(&fs::read(dir.join(INSTALLER).join("installerdata.xml")).ok()?)
    }

    fn parse(raw: &[u8]) -> Option<Self> {
        // Older ones are UTF-16.
        let xml = match raw.strip_prefix(b"\xFF\xFE") {
            Some(wide) => String::from_utf16_lossy(&wide.as_chunks().0.iter().copied().map(u16::from_le_bytes).collect::<Vec<_>>()),
            None => String::from_utf8_lossy(raw).into_owned(),
        };
        let doc = roxmltree::Document::parse(&xml).ok()?;
        let all = |tag: &'static str| doc.descendants().filter(move |node| node.has_tag_name(tag));
        let text = |node: roxmltree::Node| node.text().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned);
        let title = all("gameTitle").find(|node| node.attribute("locale") == Some("en_US")).or_else(|| all("gameTitle").next());
        let child = |node: roxmltree::Node, tag: &str| node.children().find(|child| child.has_tag_name(tag)).and_then(text);
        let game = all("launcher").find(|launcher| child(*launcher, "trial").as_deref() != Some("1"));
        // `[<the registry value of the install folder>]Game\x.exe`
        let exe = game.and_then(|launcher| child(launcher, "filePath"));
        Some(Self {
            ids: all("contentID").filter_map(text).collect(),
            title: title.and_then(text),
            exe: exe.and_then(|exe| inside(exe.rsplit_once(']').map_or(&*exe, |(_, path)| path))),
        })
    }
}

/// EA's own installs, and other launchers' copies its installer went over: those lead at their folder.
pub fn apps(locations: &[(String, PathBuf)]) -> Vec<Install> {
    let keys = [View::Wow32, View::Wow64].into_iter().flat_map(|view| children(LOCAL_MACHINE, r"SOFTWARE\EA Games", view));
    let own = keys.filter_map(|(_, key)| string(&key, "Install Dir")).map(PathBuf::from);
    let mut seen = HashSet::new();
    let folders = locations.iter().map(|(_, dir)| dir.clone()).chain(own);
    folders.filter(|dir| dir.is_absolute() && seen.insert(normalize_folder(dir))).filter_map(install).collect()
}

fn install(dir: PathBuf) -> Option<Install> {
    let Manifest { ids, title, exe } = Manifest::read(&dir)?;
    Some(Install { label: title, exe, ..found(&format!("origin:{}", ids.first()?), dir)? })
}

/// Whether `game` may be an EA install by its version file there: the ids of EA's records are not the catalog's.
pub fn recognises(game: &Game) -> bool {
    // The installer's own files are in every EA install: they name no game.
    let own = |exe: &str| !exe.split(['\\', '/']).next().is_some_and(|head| head.eq_ignore_ascii_case(INSTALLER));
    game.exe.as_deref().is_some_and(own) && game.store_ids.iter().any(|id| id.store().eq_ignore_ascii_case(STORE.prefix))
}

pub fn command(ask: &Ask, _: Option<PathBuf>) -> Result<Option<Command>> {
    // The account may own the game by any of them; another game may be in the folder by now.
    let ids = Manifest::read(ask.location).map(|manifest| manifest.ids).filter(|ids| ids.iter().any(|id| id == ask.id.id()));
    let ids = ids.unwrap_or_else(|| vec![ask.id.id().to_owned()]);
    ensure!(ids.iter().all(|id| plain(id, b"._-:")), "unexpected EA ids {ids:?}");
    Ok(Some(Command::uri(format!("origin2://game/launch?offerIds={}&autoDownload=1", ids.join(",")))))
}

#[cfg(test)]
mod tests {
    use std::env;

    use model::StoreId;

    use super::*;

    const DATA: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<DiPManifest version="4.0"><contentIDs><contentID>198196</contentID><contentID>DR:225064100</contentID></contentIDs>
<gameTitles><gameTitle locale="de_DE">Masse</gameTitle><gameTitle locale="en_US">Mass Effect™</gameTitle></gameTitles>
<runtime><launcher uid="1"><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\X\Install Dir]Trial.exe</filePath><trial>1</trial></launcher>
<launcher uid="2"><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\X\Install Dir]Game\Launcher.exe</filePath></launcher></runtime></DiPManifest>"#;

    fn folder(name: &str, data: &[u8]) -> PathBuf {
        let dir = env::temp_dir().join(format!("impulse-ea-{name}-{}", std::process::id()));
        fs::create_dir_all(dir.join(INSTALLER)).unwrap();
        fs::write(dir.join(INSTALLER).join("installerdata.xml"), data).unwrap();
        dir
    }

    #[test]
    fn an_installers_data_names_the_game_in_either_encoding() {
        let wide: Vec<u8> = [0xFEFF].into_iter().chain(DATA.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        for (name, data) in [("utf8", DATA.as_bytes()), ("utf16", &wide)] {
            let dir = folder(name, data);
            let installs = apps(&[("a".into(), dir.clone()), ("b".into(), dir.clone()), ("c".into(), dir.join("none"))]);
            let ask = |id: &StoreId| command(&Ask { id, location: &dir, app: None, arguments: None }, None).unwrap().unwrap().target;
            let mine: Vec<_> = installs.iter().filter(|install| install.location == dir).collect();
            assert_eq!(mine.len(), 1);
            let id = mine[0].origin.store_id().unwrap();
            assert_eq!(
                (id.as_str(), mine[0].label.as_deref(), mine[0].exe.as_deref()),
                ("origin:198196", Some("Mass Effect™"), Some(r"Game\Launcher.exe"))
            );
            assert_eq!(ask(id), "origin2://game/launch?offerIds=198196,DR:225064100&autoDownload=1");
            fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_start_names_only_plain_ids_and_only_of_the_game_asked_for() {
        let dir = folder("start", DATA.replace("DR:225064100", "1/x").as_bytes());
        let start = |id: &str| {
            let id = StoreId::parse(id).unwrap();
            command(&Ask { id: &id, location: &dir, app: None, arguments: None }, None).map(|command| command.unwrap().target)
        };
        assert!(start("origin:198196").is_err(), "an odd id beside its own");
        assert_eq!(start("origin:7").unwrap(), "origin2://game/launch?offerIds=7&autoDownload=1", "another game's folder now");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_record_is_recognised_by_a_file_of_the_games_own() {
        let game = |store_id: &str, exe| crate::tests::game(store_id, exe, &[store_id]);
        assert!(recognises(&game("Origin:Origin.OFR.50.0000001", Some(r"bin\game.exe"))));
        assert!(!recognises(&game("steam:1", Some(r"bin\game.exe"))));
        assert!(!recognises(&game("origin:1", None)));
        assert!(!recognises(&game("origin:DR:4", Some(r"__installer\directx\redist\DSETUP.dll"))), "the installer's DirectX names no game");
    }
}
