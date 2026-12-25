//! Starting a game through its launcher, or the executable the user picked.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use model::{Failure, FailureKind, Origin};

use crate::{
    amazon,
    command::{Ask, Command},
    custom, ea, epic, gog, rockstar, steam, ubisoft, xbox,
};

/// How a store's games start.
struct Store {
    /// Its launcher's folder, when it is installed and a start uses it.
    launcher: fn() -> Option<PathBuf>,
    /// `None` without the launcher it uses.
    command: fn(&Ask, Option<PathBuf>) -> Result<Option<Command>>,
}

/// The stores whose games are started: standalone games are not.
fn store(name: &str) -> Option<Store> {
    Some(match name {
        "steam" => Store { launcher: steam::launcher, command: steam::command },
        "epic" => Store { launcher: || None, command: epic::command },
        "gog" => Store { launcher: gog::launcher, command: gog::command },
        "uplay" => Store { launcher: ubisoft::launcher, command: ubisoft::command },
        "rockstar" => Store { launcher: rockstar::launcher, command: rockstar::command },
        "uwp" => Store { launcher: || None, command: xbox::command },
        "origin" => Store { launcher: || None, command: ea::command },
        "amazon" => Store { launcher: || None, command: amazon::command },
        _ => return None,
    })
}

/// Starts the game through its launcher, or the executable the user picked in its own folder (blocking). `app`: the
/// package application to open (`Installation::app`), else the manifest's first. `arguments`: the trainer's for the
/// game, remote text, for the launchers that pass any on.
/// `false`: its launcher is not here or cannot start it (a standalone game), so the user starts the game and the run waits.
pub fn start(origin: &Origin, location: &Path, app: Option<&str>, arguments: Option<&str>) -> Result<bool> {
    start_with(origin, location, app, arguments, launcher)
}

fn start_with(
    origin: &Origin,
    location: &Path,
    app: Option<&str>,
    arguments: Option<&str>,
    launcher: impl Fn(&str) -> Option<PathBuf>,
) -> Result<bool> {
    let Some(command) = command(origin, location, app, arguments, launcher).context(Failure::new(FailureKind::LaunchFailed))? else {
        return Ok(false);
    };
    let opened = command.open();
    let kind = match origin {
        Origin::Picked(_) => FailureKind::GameNotFound,
        Origin::Launcher(_) => FailureKind::LaunchFailed,
    };
    opened.context(Failure::new(kind))
}

pub(crate) fn starts(name: &str) -> bool {
    store(name).is_some()
}

fn launcher(name: &str) -> Option<PathBuf> {
    // A relative registry value would run whatever sits in the current folder.
    store(name).and_then(|store| (store.launcher)()).filter(|dir| dir.is_absolute())
}

/// `launcher` is a store's launcher folder, when it is installed.
fn command(
    origin: &Origin,
    location: &Path,
    app: Option<&str>,
    arguments: Option<&str>,
    launcher: impl Fn(&str) -> Option<PathBuf>,
) -> Result<Option<Command>> {
    match origin {
        Origin::Picked(exe) => custom::command(exe, arguments).map(Some),
        Origin::Launcher(id) => match store(id.store()) {
            Some(store) => (store.command)(&Ask { id, location, app, arguments }, launcher(id.store())),
            None => Ok(None),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use model::StoreId;

    use super::*;

    fn command_of(id: &str, location: &str) -> Result<Option<Command>> {
        command_with(id, location, None)
    }

    fn command_with(id: &str, location: &str, app: Option<&str>) -> Result<Option<Command>> {
        // Steam's folder would be read for its app cache.
        let installed = |store: &str| (!["rockstar", "steam"].contains(&store)).then(|| PathBuf::from(format!(r"C:\{store}")));
        command(&Origin::Launcher(StoreId::parse(id).unwrap()), Path::new(location), app, None, installed)
    }

    /// With the trainer's `arguments`; every launcher is in a folder of its name that does not exist (no Steam cache).
    fn passing(id: &str, arguments: &str) -> Result<Option<Command>> {
        let nowhere = |store: &str| Some(env::temp_dir().join(format!("impulse-nowhere-{store}")));
        command(&Origin::Launcher(StoreId::parse(id).unwrap()), Path::new(r"D:\G"), None, Some(arguments), nowhere)
    }

    fn params(id: &str, location: &str) -> Option<String> {
        command_of(id, location).unwrap().unwrap().params
    }

    #[test]
    fn each_store_starts_through_its_launcher() {
        let target = |id: &str| command_of(id, r"D:\Games\X").unwrap().unwrap().target;
        assert_eq!(target("steam:1203620"), "steam://rungameid/1203620");
        assert_eq!(target("epic:ns:item:App Name"), "com.epicgames.launcher://apps/ns%3Aitem%3AApp%20Name?action=launch&silent=true");
        assert_eq!(target("gog:1207"), r"C:\gog\GalaxyClient.exe");
        assert_eq!(params("gog:1207", r"D:\GOG Games\X\").unwrap(), r#"/command=runGame /gameId=1207 /path="D:\GOG Games\X""#);
        assert_eq!(params("uplay:635", "").unwrap(), "-upc_uplay_id 635");
        assert_eq!(target("uwp:Game.Name_8wekyb3d8bbwe"), r"shell:AppsFolder\Game.Name_8wekyb3d8bbwe!App", "no manifest: App");
        let package = |app| command_with("uwp:Halo_8w", r"D:\Games\X", Some(app)).unwrap().unwrap().target;
        assert_eq!(package("HaloMCCShippingNoEAC"), r"shell:AppsFolder\Halo_8w!HaloMCCShippingNoEAC", "the source's application");
        assert_eq!(package("a!b"), r"shell:AppsFolder\Halo_8w!App", "an odd one is not used");
        assert_eq!(command_of("rockstar:rdr2", "").unwrap(), None, "its launcher is not installed");
        assert_eq!(target("origin:DR:4"), "origin2://game/launch?offerIds=DR:4&autoDownload=1", "no installer data: its own id");
        assert_eq!(target("amazon:amzn1.adg.product.0b1f-2c"), "amazon-games://play/amzn1.adg.product.0b1f-2c");
        assert_eq!(command_of("standalone:gta", "").unwrap(), None, "the catalog's own launcher file is not run");
    }

    #[test]
    fn the_trainers_arguments_reach_the_launchers_that_pass_them_on() {
        let steam = passing("steam:7", "-dx11 -windowed").unwrap().unwrap();
        assert_eq!(steam.target, env::temp_dir().join(r"impulse-nowhere-steam\steam.exe").into_os_string());
        assert_eq!(steam.params.as_deref(), Some("-applaunch 7 -dx11 -windowed"));
        assert_eq!(passing("steam:7", "dialog").unwrap().unwrap().target, "steam://launch/7/dialog", "a word goes in Steam's route");
        assert!(passing("steam:7", "a/b").is_err(), "nothing else goes there");
        let uplay = passing("uplay:635", "-x 1").unwrap().unwrap().params;
        assert_eq!(uplay.as_deref(), Some("-upc_uplay_id 635 -upc_arguments LXggMQ=="), "base64");
        let latin = passing("uplay:635", "-é").unwrap().unwrap().params;
        assert_eq!(latin.as_deref(), Some("-upc_uplay_id 635 -upc_arguments Lek="), "a byte per character, as btoa");
        assert!(passing("uplay:635", "-ő").is_err(), "beyond what btoa takes");
        assert!(passing("steam:7", "-a\0b").is_err() && passing("steam:7", "-a\nb").is_err());
        assert_eq!(passing("epic:x", "-x\n").unwrap().unwrap().params, None, "Epic passes none on, and so checks none");
        let exe = PathBuf::from(r"D:\G\g.exe");
        let picked = command(&Origin::Picked(exe), Path::new(r"D:\G"), None, Some("-x"), |_| None).unwrap().unwrap();
        assert_eq!(picked.params.as_deref(), Some("-x"));
    }

    #[test]
    fn odd_ids_and_folders_are_refused() {
        for id in [
            "steam:",
            "steam:12 34",
            "steam:1&calc",
            "gog:1 2",
            "gog:abc",
            "uplay:6&x",
            "rockstar:a b",
            "uwp:a/b",
            "uwp:x!y",
            "amazon:a/b",
            "origin:1&x",
        ] {
            assert!(command_of(id, r"D:\Games").is_err(), "{id}");
        }
        assert!(command_of("gog:1", r#"D:\a" /x"#).is_err(), "a quote would end the path argument");
    }

    #[test]
    fn the_first_plain_application_of_a_manifest_is_started() {
        let dir = env::temp_dir().join(format!("impulse-manifest-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let started = |first: &str| {
            let manifest =
                format!(r#"<Package><Applications><Application Id="{first}"/><Application Id="Other"/></Applications></Package>"#);
            fs::write(dir.join(xbox::MANIFEST), manifest).unwrap();
            command_of("uwp:Halo_8w", dir.to_str().unwrap()).unwrap().unwrap().target
        };
        assert_eq!(started("HaloMCC"), r"shell:AppsFolder\Halo_8w!HaloMCC");
        assert_eq!(started("a&amp;b"), r"shell:AppsFolder\Halo_8w!App");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_picked_executable_of_an_unregistered_package_starts_itself() {
        let dir = env::temp_dir().join(format!("impulse-unregistered-{}", std::process::id()));
        let bin = dir.join(r"Game\Binaries");
        fs::create_dir_all(&bin).unwrap();
        fs::write(dir.join("AppxManifest.xml"), r#"<Identity Name="No.Such.Game" Publisher="CN=Impulse Test"/>"#).unwrap();
        let exe = bin.join("game.exe");
        let picked = command(&Origin::Picked(exe.clone()), &dir, None, None, |_| None).unwrap().unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(picked.target, exe.into_os_string());
    }

    #[test]
    fn invalid_start_arguments_mark_the_failure_as_launch_failed() {
        let origin = Origin::Launcher(StoreId::parse("steam:7").unwrap());
        let error = start_with(&origin, Path::new(""), None, Some("should launch"), |_| None).unwrap_err();
        assert_eq!(Failure::from(error).kind, FailureKind::LaunchFailed);
    }
}
