//! The records that came after the classic launcher's manifests, each worded as one (`manifest` reads them all).

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::Path,
};

use serde::Deserialize;
use serde_json::{Value, json};

use super::{json, text};

/// The installs of the launcher that replaces the classic one: its log's last word on each. A line may be cut short, and
/// titles are only in its cache.
pub fn log(data: &Path) -> Vec<Value> {
    let Ok(lines) = fs::read(data.join("installations.jsonl")) else { return Vec::new() };
    let mut last = BTreeMap::new();
    for record in lines.split(|&b| b == b'\n').filter_map(|line| serde_json::from_slice::<Value>(line).ok()) {
        last.insert(text(&record, "installationId").to_owned(), record);
    }
    last.retain(|id, record| !id.is_empty() && record["deleted"] != true);
    if last.is_empty() {
        return Vec::new();
    }
    let cache = fs::read(data.join(r"cache\prod\catalog-cache.json")).unwrap_or_default();
    let catalog = serde_json::from_slice::<Catalog>(&cache).unwrap_or_default().items;
    last.values()
        .map(|record| {
            let item = catalog.get(text(record, "itemId")).and_then(|entry| entry.item.as_ref());
            let categories = item.and_then(|item| item.categories.as_deref()).unwrap_or_default();
            json!({
                "AppName": record["artifactId"],
                "MainGameAppName": record["parentInstallationId"],
                "CatalogNamespace": record["namespace"],
                "CatalogItemId": record["itemId"],
                "InstallLocation": record["dir"],
                "LaunchExecutable": record["launchExecutable"],
                "LaunchCommand": record["launchCommand"],
                "bIsIncompleteInstall": record["complete"] != true,
                "DisplayName": item.and_then(|item| item.title.as_deref()),
                "AppCategories": categories.iter().filter_map(|category| category.path.as_deref()).collect::<Vec<_>>(),
            })
        })
        .collect()
}

#[derive(Default, Deserialize)]
struct Catalog {
    items: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    item: Option<Item>,
}

#[derive(Deserialize)]
struct Item {
    title: Option<String>,
    categories: Option<Vec<Category>>,
}

#[derive(Deserialize)]
struct Category {
    path: Option<String>,
}

/// The installs only the classic launcher's helper records, as its latest builds may. No title, and the launcher's own
/// parts are here too, named by a word where a game has a GUID.
pub fn helper(dir: &Path) -> Vec<Value> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let files = entries.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "egi"));
    let game = |item: &Value| {
        let id = text(item, "installationId");
        id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
    };
    let items = files.filter_map(|path| json(&path)?.get_mut("v4").map(Value::take)).filter(game);
    items
        .map(|item| {
            json!({
                "AppName": item["artifactId"],
                "CatalogNamespace": item["sandboxId"],
                "CatalogItemId": item["itemId"],
                "InstallLocation": item["dir"],
                "LaunchExecutable": item["manifestData"]["launchExe"],
                "bIsIncompleteInstall": item["state"] != "Installed",
            })
        })
        .collect()
}
