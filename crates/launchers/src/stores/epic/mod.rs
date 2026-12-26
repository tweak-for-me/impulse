mod newer;
#[cfg(test)]
mod tests;

use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use model::{AppKind, Install, StoreId, normalize_folder};
use serde_json::Value;

use super::{Store, found, store, ubisoft};
use crate::{
    command::{Ask, Command},
    paths::{inside, percent},
    registry::{LOCAL_MACHINE, View, value},
};

pub const STORE: Store = store!("epic", "EPIC");
/// The namespace of Unreal Engine and what is made for it.
const ENGINE: &str = "ue";

pub fn apps() -> Vec<Install> {
    let registered = |view| value(LOCAL_MACHINE, r"SOFTWARE\Epic Games\EpicGamesLauncher", "AppDataPath", view).map(PathBuf::from);
    let data = env::var_os("ProgramData").map(|dir| PathBuf::from(dir).join("Epic"));
    let default = data.as_ref().map(|dir| dir.join(r"EpicGamesLauncher\Data"));
    let mut records = manifests([registered(View::Wow32), registered(View::Wow64), default].into_iter().flatten());
    if let Some(data) = &data {
        // A manifest also says what an app is: the helper's record of one only repeats it.
        let place = |record: &Value| (normalize_folder(Path::new(text(record, "InstallLocation"))), text(record, "AppName").to_owned());
        let known: HashSet<_> = records.iter().map(place).collect();
        let helper = newer::helper(&data.join(r"EpicOnlineServicesShared\InstallHelper\InstalledItems"));
        records.extend(helper.into_iter().filter(|record| !known.contains(&place(record))));
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        records.extend(newer::log(&Path::new(&local).join("com.epicgames.eglv2")));
    }
    let installed = data.map(|dir| dir.join(r"UnrealEngineLauncher\LauncherInstalled.dat"));
    read(&records, installed.as_deref(), ubisoft::location)
}

/// Every manifest of the classic launcher's data folders, each folder once.
fn manifests(dirs: impl IntoIterator<Item = PathBuf>) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut manifests = Vec::new();
    for dir in dirs.into_iter().filter(|dir| dir.is_absolute() && seen.insert(normalize_folder(dir))) {
        let Ok(entries) = fs::read_dir(dir.join("Manifests")) else { continue };
        let mut files: Vec<_> =
            entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("item"))).collect();
        files.sort();
        manifests.extend(files.iter().filter_map(|path| json(path)));
    }
    manifests
}

fn read(records: &[Value], installed: Option<&Path>, uplay: impl Fn(&str) -> Option<PathBuf>) -> Vec<Install> {
    let recorded = Recorded::read(records, uplay);
    let list = installed.and_then(json).unwrap_or_default();
    let untold = recorded.untold(&list);
    let mut installs = recorded.installs;
    // Prefer the copy that identifies the game and its full ID, then the one with a start icon and a name.
    installs.sort_by_key(|i| (i.kind != AppKind::Game, i.aliases.is_empty(), i.exe.is_none(), i.label.is_none()));
    installs.extend(untold);
    let mut ids = HashSet::new();
    installs.retain(|install| ids.insert((install.origin.store_id().cloned(), normalize_folder(&install.location))));
    installs
}

/// What the launcher's records are, one per installed app.
#[derive(Default)]
struct Recorded {
    installs: Vec<Install>,
    /// The folders of `installs`.
    covered: HashSet<String>,
    /// The folder and the app of a record that is no install: a rejected DLC can share the missing base game's folder.
    claimed: HashSet<(String, String)>,
}

impl Recorded {
    fn read(records: &[Value], uplay: impl Fn(&str) -> Option<PathBuf>) -> Self {
        let mut read = Self::default();
        for item in records {
            let location = Path::new(text(item, "InstallLocation"));
            if let Some(install) = manifest(item, location, &uplay) {
                read.covered.extend([normalize_folder(location), normalize_folder(&install.location)]);
                read.installs.push(install);
            } else {
                read.claimed.insert((normalize_folder(location), text(item, "AppName").to_ascii_lowercase()));
            }
        }
        log::debug!("epic: {} installs of {} records", read.installs.len(), records.len());
        read
    }

    /// The apps of `LauncherInstalled.dat` that no record tells of. It mixes games, tools and add-ons: only a catalog
    /// match makes a row.
    fn untold(&self, list: &Value) -> Vec<Install> {
        let entries = list["InstallationList"].as_array().into_iter().flatten();
        entries
            .filter_map(|entry| {
                let dir = Path::new(text(entry, "InstallLocation"));
                let (app, namespace, id) = (text(entry, "AppName"), text(entry, "NamespaceId"), text(entry, "ItemId"));
                if [app, namespace, id].contains(&"") || namespace.eq_ignore_ascii_case(ENGINE) || !dir.is_absolute() {
                    return None;
                }
                let folder = normalize_folder(dir);
                let told = self.covered.contains(&folder) || self.claimed.contains(&(folder, app.to_ascii_lowercase()));
                if told || !dir.join(".egstore").is_dir() {
                    return None;
                }
                install(app, namespace, id, dir.to_owned())
            })
            .collect()
    }
}

fn json(path: &Path) -> Option<Value> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).ok()
}

fn text<'a>(record: &'a Value, key: &str) -> &'a str {
    record[key].as_str().map_or("", str::trim)
}

fn install(app: &str, namespace: &str, id: &str, location: PathBuf) -> Option<Install> {
    let short = format!("epic:{app}");
    let mut install = if namespace.is_empty() || id.is_empty() {
        found(&short, location)?
    } else {
        let mut full = found(&format!("epic:{namespace}:{id}:{app}"), location)?;
        full.aliases.push(StoreId::parse(&short)?);
        full
    };
    install.kind = AppKind::Extra;
    Some(install)
}

fn manifest(item: &Value, location: &Path, uplay: &impl Fn(&str) -> Option<PathBuf>) -> Option<Install> {
    let app = text(item, "AppName");
    let main = text(item, "MainGameAppName");
    if app.is_empty()
        || !location.is_absolute()
        || item["bIsIncompleteInstall"] == true
        || (!main.is_empty() && !main.eq_ignore_ascii_case(app))
        || text(item, "CatalogNamespace").eq_ignore_ascii_case(ENGINE)
    {
        return None;
    }
    let categories = || item["AppCategories"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let listed = |name: &str| categories().any(|category| category.eq_ignore_ascii_case(name));
    if listed("dlc") || listed("addons") {
        return None;
    }
    let redirected = redirect(item, uplay);
    let exe = if redirected.is_some() { None } else { inside(text(item, "LaunchExecutable")) };
    let location = redirected.unwrap_or_else(|| location.to_owned());
    let mut install = install(app, text(item, "CatalogNamespace"), text(item, "CatalogItemId"), location)?;
    let start = || exe.as_ref().is_some_and(|exe| install.location.join(exe).is_file());
    if listed("games") || (categories().next().is_none() && (!main.is_empty() || start())) {
        install.kind = AppKind::Game;
    }
    install.label = Some(text(item, "DisplayName")).filter(|name| !name.is_empty()).map(str::to_owned);
    install.exe = exe;
    Some(install)
}

// Ubisoft games sold on Epic install through Ubisoft Connect, which owns the real folder.
fn redirect(item: &Value, uplay: &impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    if !text(item, "LaunchExecutable").eq_ignore_ascii_case("uplaylaunch.exe") {
        return None;
    }
    let command = text(item, "LaunchCommand").to_ascii_lowercase();
    let id = command.split_once("-uplayid=")?.1;
    let id: String = id.chars().take_while(char::is_ascii_digit).collect();
    uplay(&id)
}

pub fn command(ask: &Ask, _: Option<PathBuf>) -> Result<Option<Command>> {
    Ok(Some(Command::uri(format!("com.epicgames.launcher://apps/{}?action=launch&silent=true", percent(ask.id.id())))))
}
