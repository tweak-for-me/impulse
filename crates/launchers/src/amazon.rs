use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use model::Install;
use serde_json::Value;

use super::{
    command::{Ask, Command},
    found, inside,
    registry::{CURRENT_USER, INSTALL_LOCATION, UNINSTALL, View, children, string},
    store::{Store, store},
};

pub const STORE: Store = store!("amazon", "AMAZON");

pub fn apps() -> Vec<Install> {
    let entries = children(CURRENT_USER, UNINSTALL, View::Wow64).into_iter().filter(|(name, _)| name.starts_with("AmazonGames/"));
    entries
        .filter_map(|(_, key)| {
            let id = string(&key, "UninstallString").and_then(|remover| product(&remover).map(str::to_owned))?;
            let location = PathBuf::from(string(&key, INSTALL_LOCATION)?);
            Some(Install { label: string(&key, "DisplayName"), exe: exe(&location), ..found(&format!("amazon:{id}"), location)? })
        })
        .collect()
}

/// The game's id as its uninstall entry names it: `"...\Amazon Game Remover.exe" -m Game -p <id>`.
fn product(remover: &str) -> Option<&str> {
    let id = remover.rsplit_once(" -p ")?.1.trim().trim_matches('"');
    (!id.is_empty()).then_some(id)
}

/// What the app starts, as the game's `fuel.json` names it.
fn exe(location: &Path) -> Option<String> {
    let fuel: Value = serde_json::from_slice(&fs::read(location.join("fuel.json")).ok()?).ok()?;
    inside(fuel["Main"]["Command"].as_str()?)
}

pub fn command(ask: &Ask, _: Option<PathBuf>) -> Result<Option<Command>> {
    Ok(Some(Command::uri(format!("amazon-games://play/{}", ask.plain_id(b".-")?))))
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn an_uninstall_entry_ends_with_the_games_id() {
        let remover = r#""C:\Amazon Games\Library\__InstallData__\Amazon Game Remover.exe" -m Game -p "#;
        for id in ["amzn1.adg.product.b8b2f7c1-0d2e", "0b1f2c3d-4e5f"] {
            assert_eq!(product(&format!("{remover}{id}")), Some(id));
        }
        assert_eq!((product(remover), product("remover.exe")), (None, None));
    }

    #[test]
    fn the_start_executable_is_the_one_its_fuel_names_inside_the_game() {
        let dir = env::temp_dir().join(format!("impulse-amazon-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let named = |fuel: &str| {
            fs::write(dir.join("fuel.json"), fuel).unwrap();
            exe(&dir)
        };
        assert_eq!(named(r#"{"Main": {"Command": "bin/Game.exe", "Args": []}}"#).as_deref(), Some(r"bin\Game.exe"));
        assert_eq!(named(r#"{"Main": {"Command": "..\\Game.exe"}}"#), None);
        assert_eq!(named("// a comment"), None);
        fs::remove_dir_all(&dir).unwrap();
    }
}
