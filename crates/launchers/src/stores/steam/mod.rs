mod appinfo;
mod art;
mod vdf;

use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use model::{Install, StoreId, normalize_folder};

use super::{Store, found, store};
use crate::{
    command::{Ask, Command, passed, plain},
    paths::{inside, same_folder},
    registry::{CURRENT_USER, LOCAL_MACHINE, View, value},
};
pub use art::{cover, hero};
use vdf::Node;

pub const STORE: Store = store!("steam", "STEAM");
const KEY: &str = r"Software\Valve\Steam";
const CLIENT: &str = "steam.exe";
const FULLY_INSTALLED: u32 = 4;

pub fn apps(locations: &[(String, PathBuf)]) -> Vec<Install> {
    // Under Proton the registry may point to a stub client in the prefix.
    let proton = env::var("STEAM_COMPAT_CLIENT_INSTALL_PATH").ok().map(|p| from_unix(&p));
    let defaults = ["ProgramFiles(x86)", "ProgramFiles"].into_iter().filter_map(env::var_os).map(|dir| PathBuf::from(dir).join("Steam"));
    let exe = value(CURRENT_USER, KEY, "SteamExe", View::Wow64).map(PathBuf::from);
    let extra =
        [exe.and_then(|exe| exe.parent().map(Path::to_owned)), value(LOCAL_MACHINE, KEY, "InstallPath", View::Wow64).map(PathBuf::from)];
    let candidates =
        proton.into_iter().chain(registered_dirs()).chain(extra.into_iter().flatten()).chain(defaults).chain([PathBuf::from(r"C:\Steam")]);
    let mut seen = HashSet::new();
    let roots: Vec<_> = candidates.filter(|p| p.is_absolute() && seen.insert(normalize_folder(p)) && p.is_dir()).collect();
    let launched = env::var("STEAM_COMPAT_LIBRARY_PATHS").unwrap_or_default();
    scan(&roots, locations, &launched)
}

fn scan(roots: &[PathBuf], locations: &[(String, PathBuf)], launched: &str) -> Vec<Install> {
    // Reserve each client's own library before adding shared ones.
    let mut seen: HashSet<_> = roots.iter().map(|root| normalize_folder(root)).collect();
    let mut library = |path: &PathBuf| path.is_absolute() && seen.insert(normalize_folder(path));
    let mut groups = Vec::new();
    for root in roots {
        let mut installs = manifests(root);
        for path in listed(root).into_iter().filter(&mut library) {
            installs.extend(manifests(&path));
        }
        groups.push(installs);
    }
    let hints = locations.iter().filter_map(|(key, path)| library_hint(key, path));
    let extra = compat_libraries(launched).chain(hints).filter(library).flat_map(|path| manifests(&path));
    let Some(first) = groups.first_mut() else { return once(extra) };
    first.extend(extra);
    for (root, installs) in roots.iter().zip(&mut groups) {
        describe(root, installs);
    }
    once(groups.into_iter().flatten())
}

/// Keep the first spelling of each distinct install. Proton can list one library under both S: and Z:.
fn once(found: impl Iterator<Item = Install>) -> Vec<Install> {
    let mut copies = HashMap::<StoreId, Vec<usize>>::new();
    let mut installs = Vec::<Install>::new();
    for install in found {
        if let Some(id) = install.origin.store_id() {
            let seen = copies.entry(id.clone()).or_default();
            if let Some(&at) = seen.iter().find(|&&at| same_folder(&installs[at].location, &install.location)) {
                installs[at].alternates.push(install.location);
                continue;
            }
            seen.push(installs.len());
        }
        installs.push(install);
    }
    installs
}

// A stale uninstall entry is only a hint: the library must still have its own manifests.
fn library_hint(key: &str, path: &Path) -> Option<PathBuf> {
    key.strip_prefix("Steam App ")?.parse::<u32>().ok()?;
    let common = path.parent()?;
    let apps = common.parent()?;
    if !common.file_name()?.eq_ignore_ascii_case("common") || !apps.file_name()?.eq_ignore_ascii_case("steamapps") {
        return None;
    }
    Some(apps.parent()?.to_owned())
}

fn describe(root: &Path, installs: &mut [Install]) {
    if installs.is_empty() {
        return;
    }
    let app = |install: &Install| install.origin.store_id().and_then(StoreId::steam_app);
    let ids = installs.iter().filter_map(app).collect::<HashSet<_>>();
    let described = appinfo::describe(root, &ids);
    log::debug!("steam: metadata for {}/{} apps in {}", described.len(), ids.len(), root.display());
    for install in installs {
        let Some(app) = app(install) else { continue };
        let about = described.get(&app);
        if let Some(about) = about {
            (install.kind, install.exe) = (about.kind, about.exe.clone());
            install.anti_cheat.clone_from(&about.anti_cheat);
        }
        install.art = art::pictures(root, app, about.map_or(&art::Assets::default(), |about| &about.assets));
    }
}

fn registered_dirs() -> impl Iterator<Item = PathBuf> {
    [value(LOCAL_MACHINE, KEY, "InstallPath", View::Wow32), value(CURRENT_USER, KEY, "SteamPath", View::Wow64)]
        .into_iter()
        .flatten()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

/// Steam's folder from its registry entries, when `steam.exe` is there.
pub(crate) fn launcher() -> Option<PathBuf> {
    registered_dirs().find(|p| p.join(CLIENT).is_file())
}

pub fn command(ask: &Ask, launcher: Option<PathBuf>) -> Result<Option<Command>> {
    // The id comes from a remote catalog: only a number reaches the URI.
    let app = ask.id.steam_app().with_context(|| format!("unexpected Steam app id '{}'", ask.id.id()))?;
    // The launch option without anti-cheat, when Steam lists one, wins over the trainer's arguments.
    if let Some(kind) = launcher.as_deref().and_then(|steam| appinfo::anti_cheat_off(steam, app)) {
        return Ok(Some(Command::uri(format!("steam://launch/{app}/{kind}"))));
    }
    Ok(match ask.arguments {
        None => Some(Command::uri(format!("steam://rungameid/{app}"))),
        Some(arguments) if arguments.starts_with(['-', '/']) => {
            let arguments = passed(arguments)?;
            launcher.map(|dir| Command::launcher(dir, CLIENT, format!("-applaunch {app} {arguments}")))
        }
        // Else they go in Steam's route as a launch type: only a plain word does.
        Some(kind) => {
            ensure!(plain(kind, b""), "unexpected Steam start arguments");
            Some(Command::uri(format!("steam://launch/{app}/{kind}")))
        }
    })
}

pub fn page(app: u32) -> String {
    format!("steam://nav/games/details/{app}")
}

/// A Linux path as Wine sees it, under its `Z:` drive; a Windows path stays.
fn from_unix(path: &str) -> PathBuf {
    match path.strip_prefix('/') {
        Some(rest) => PathBuf::from(format!(r"Z:\{}", rest.replace('/', r"\"))),
        None => PathBuf::from(path),
    }
}

/// Either copy may list a library the other is missing.
fn listed(root: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for rel in [r"steamapps\libraryfolders.vdf", r"config\libraryfolders.vdf"] {
        let path = root.join(rel);
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let file = vdf::parse(&text);
        let Some(folders) = file.as_ref().and_then(|file| file.get("libraryfolders")) else {
            log::debug!("steam: invalid {}", path.display());
            continue;
        };
        for (key, folder) in folders.entries() {
            if key.parse::<u32>().is_err() {
                continue;
            }
            let path = match folder {
                Node::Str(path) => Some(path.as_str()),
                Node::Map(_) => folder.str("path"),
            };
            paths.extend(path.map(from_unix));
        }
    }
    paths
}

/// `STEAM_COMPAT_LIBRARY_PATHS`: the `steamapps` of the libraries of the game Steam launched, set even when its files do
/// not list them.
fn compat_libraries(list: &str) -> impl Iterator<Item = PathBuf> {
    list.split(':').filter(|path| !path.is_empty()).map(|path| from_unix(path.strip_suffix("/steamapps").unwrap_or(path)))
}

fn manifests(lib: &Path) -> Vec<Install> {
    let apps = lib.join("steamapps");
    let Ok(dir) = fs::read_dir(&apps) else {
        log::debug!("steam: cannot read {}", apps.display());
        return Vec::new();
    };
    let mut installs = Vec::new();
    let mut count = 0;
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        let Some(id) = name.strip_prefix("appmanifest_").and_then(|name| name.strip_suffix(".acf")).and_then(|id| id.parse().ok()) else {
            continue;
        };
        count += 1;
        installs.extend(manifest(&apps, &entry.path(), id));
    }
    log::debug!("steam: {} installed of {count} manifests in {}", installs.len(), apps.display());
    installs
}

fn manifest(apps: &Path, file: &Path, id: u32) -> Option<Install> {
    let root = vdf::parse(&fs::read_to_string(file).ok()?)?;
    let state = root.get("AppState")?;
    let flags: u32 = state.str("StateFlags")?.trim().parse().ok()?;
    if flags & FULLY_INSTALLED == 0 {
        return None;
    }
    if id == 0 || state.str("appid").is_some_and(|app| app.trim().parse() != Ok(id)) {
        return None;
    }
    // `installdir` is usually relative to steamapps\common; join keeps an absolute one.
    let dir = state.str("installdir")?.trim();
    if dir.is_empty() || (!Path::new(dir).is_absolute() && inside(dir).is_none()) {
        return None;
    }
    let install = found(&format!("steam:{id}"), apps.join("common").join(dir))?;
    Some(Install { label: state.str("name").filter(|name| !name.is_empty()).map(str::to_owned), ..install })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_starts_through_its_option_without_anti_cheat() {
        let steam = tempfile::tempdir().unwrap();
        appinfo::tests::launch_options(steam.path(), 976730, &[("0", "Play without EAC", Some("option1"))]);
        let id = StoreId::parse("steam:976730").unwrap();
        let ask = Ask { id: &id, location: Path::new(""), app: None, arguments: Some("-dx11") };
        let target = command(&ask, Some(steam.path().to_owned())).unwrap().unwrap().target;
        assert_eq!(target, "steam://launch/976730/option1", "over the trainer's arguments");
    }

    #[test]
    fn a_linux_path_goes_under_the_z_drive() {
        assert_eq!(from_unix("/var/home/me/.steam"), PathBuf::from(r"Z:\var\home\me\.steam"));
        assert_eq!(from_unix(r"D:\Games\Steam"), PathBuf::from(r"D:\Games\Steam"));
    }

    #[test]
    fn the_libraries_steam_launched_with_are_read_as_z_drive_paths() {
        let libs: Vec<_> = compat_libraries("/run/media/me/Games/steamapps::/home/me/.local/share/Steam").collect();
        assert_eq!(libs, [PathBuf::from(r"Z:\run\media\me\Games"), PathBuf::from(r"Z:\home\me\.local\share\Steam")]);
        assert_eq!(compat_libraries("").count(), 0);
    }

    fn write_manifest(lib: &Path, id: u32, flags: u32) -> PathBuf {
        let apps = lib.join("steamapps");
        let game = apps.join("common").join(format!("Game{id}"));
        fs::create_dir_all(&game).unwrap();
        let acf = format!(r#""AppState" {{ "StateFlags" "{flags}" "installdir" "Game{id}" }}"#);
        fs::write(apps.join(format!("appmanifest_{id}.acf")), acf).unwrap();
        game
    }

    #[test]
    fn both_library_lists_and_registry_hints_supplement_the_clients_without_duplicates() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let second = root.join("second");
        let third = root.join("third");
        let hint = write_manifest(&third, 30, 4);
        let also = write_manifest(&second, 20, 6);
        write_manifest(root, 10, 4);
        write_manifest(root, 99, 2);
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join(r"steamapps\libraryfolders.vdf"), r#""libraryfolders" {}"#).unwrap();
        let vdf =
            format!("\u{feff}\"LibraryFolders\" {{ \"1\" {{ \"path\" \"{}\" }} }}", second.display().to_string().replace('\\', "\\\\"));
        fs::write(root.join(r"config\libraryfolders.vdf"), vdf).unwrap();
        let hints = [("Steam App 20".into(), also), ("Steam App 30".into(), hint)];
        let installs = scan(&[root.to_owned()], &hints, "");
        assert_eq!(
            installs.iter().map(|i| i.origin.store_id().unwrap().as_str()).collect::<Vec<_>>(),
            ["steam:10", "steam:20", "steam:30"]
        );
        assert_eq!(scan(&[], &hints, "").len(), 2);
    }

    #[test]
    fn aliases_merge_with_their_own_copy_even_when_two_installs_have_identical_times() {
        use std::os::windows::fs::{FileTimesExt, OpenOptionsExt};

        use windows::Win32::Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_WRITE_ATTRIBUTES};

        let temp = tempfile::tempdir().unwrap();
        let base = temp.path();
        let (steam, drive, stub, copy) = (base.join("steam"), base.join("drive"), base.join("stub"), base.join("copy"));
        let game = write_manifest(&steam, 1, 4);
        let copied = write_manifest(&copy, 1, 4);
        let same_time = std::time::SystemTime::now();
        for folder in [&game, &copied] {
            let file =
                fs::File::options().access_mode(FILE_WRITE_ATTRIBUTES.0).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0).open(folder).unwrap();
            file.set_times(fs::FileTimes::new().set_created(same_time).set_modified(same_time)).unwrap();
        }
        let alias = base.join("alias");
        crate::tests::junction(&drive, &steam);
        crate::tests::junction(&alias, &copy);
        fs::create_dir_all(stub.join("steamapps")).unwrap();
        let [drive_path, copy_path, alias_path] = [&drive, &copy, &alias].map(|path| path.display().to_string().replace('\\', r"\\"));
        let list = format!(
            r#""LibraryFolders" {{ "0" {{ "path" "{drive_path}" }} "1" {{ "path" "{copy_path}" }} "2" {{ "path" "{alias_path}" }} }}"#
        );
        fs::write(stub.join(r"steamapps\libraryfolders.vdf"), list).unwrap();
        let installs = scan(&[steam, stub], &[], "");
        let folders: Vec<_> = installs.iter().map(|install| (&install.location, install.alternates.as_slice())).collect();
        assert_eq!(
            folders,
            [(&game, &[drive.join(r"steamapps\common\Game1")][..]), (&copied, &[alias.join(r"steamapps\common\Game1")][..])]
        );
    }

    #[test]
    fn a_second_client_uses_its_own_metadata_even_if_the_first_root_still_exists() {
        use appinfo::tests::{cache, text, tree};
        let temp = tempfile::tempdir().unwrap();
        let (first, second) = (temp.path().join("first"), temp.path().join("second"));
        let tool = tree(vec![("common", tree(vec![("type", text("Tool"))]))]);
        cache(&second, vec![(42, tool)]);
        write_manifest(&second, 42, 4);
        fs::create_dir_all(first.join("steamapps")).unwrap();
        let path = second.display().to_string().replace('\\', "\\\\");
        fs::write(first.join(r"steamapps\libraryfolders.vdf"), format!(r#""libraryfolders" {{ "2" "{path}" }}"#)).unwrap();
        let installs = scan(&[first, second], &[], "");
        assert_eq!(installs.len(), 1);
        assert_eq!(installs[0].kind, model::AppKind::Extra);
    }
}
