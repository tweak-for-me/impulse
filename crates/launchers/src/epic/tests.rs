use serde_json::json;

use super::*;

fn root(label: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("impulse-epic-{label}-{}", std::process::id()));
    fs::create_dir_all(root.join("Manifests")).unwrap();
    root
}

fn put(root: &Path, name: &str, item: Value) {
    fs::write(root.join("Manifests").join(name), format!("\u{feff}{item}")).unwrap();
}

#[test]
fn both_manifest_directories_contribute_even_with_bad_files_and_incomplete_fields() {
    let first = root("registered");
    let second = root("default");
    let item = json!({"AppName":"App", "InstallLocation":first, "CatalogNamespace":"ns", "CatalogItemId":"id",
                      "AppCategories":["Public", "GAMES"], "DisplayName":"Alpha", "LaunchExecutable":"bin/a.exe"});
    put(&first, "a.item", json!({"AppName":"App", "InstallLocation":first, "CatalogNamespace":"ns", "CatalogItemId":"id"}));
    put(&second, "a.item", item);
    fs::write(first.join("Manifests/b.item"), "{not json").unwrap();
    put(&second, "c.ITEM", json!({"AppName":"Solo", "MainGameAppName":"solo", "InstallLocation":second, "DisplayName":5}));
    let installs = read(&manifests([first.clone(), second.clone(), first.clone()]), None, |_| None);
    assert_eq!(installs.len(), 2);
    let one = &installs[0];
    assert_eq!(one.origin.store_id().unwrap().as_str(), "epic:ns:id:App");
    assert_eq!(one.aliases, [StoreId::parse("epic:App").unwrap()]);
    assert_eq!((one.label.as_deref(), one.kind, one.exe.as_deref()), (Some("Alpha"), AppKind::Game, Some(r"bin\a.exe")));
    assert_eq!(installs[1].origin.store_id().unwrap().as_str(), "epic:Solo");
    assert_eq!(installs[1].kind, AppKind::Game);
    assert!(installs[1].aliases.is_empty());
    fs::remove_dir_all(first).unwrap();
    fs::remove_dir_all(second).unwrap();
}

#[test]
fn a_stale_manifest_does_not_hide_a_reinstall_or_another_full_id() {
    let root = root("moved");
    for (name, path, id) in [("a", "gone", "one"), ("b", "here", "one"), ("c", "other", "two")] {
        let dir = root.join(path);
        if path != "gone" {
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("game.exe"), []).unwrap();
        }
        put(
            &root,
            &format!("{name}.item"),
            json!({"AppName":"Same", "CatalogNamespace":"ns", "CatalogItemId":id,
            "InstallLocation":dir, "LaunchExecutable":"game.exe"}),
        );
    }
    let mut installs = read(&manifests([root.clone()]), None, |_| None);
    installs.retain(crate::installed);
    assert_eq!(installs.len(), 2);
    assert!(installs.iter().all(|install| install.kind == AppKind::Game));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_backup_list_cannot_restore_incomplete_installs_dlc_or_redirected_stubs() {
    let root = root("fallback");
    let mut entries = Vec::new();
    for app in ["Partial", "DLC", "Addon", "Redirect", "Moved", "New", "Engine", "Bare"] {
        let dir = root.join(app);
        if app != "Bare" {
            fs::create_dir_all(dir.join(".egstore")).unwrap();
        }
        let ns = if app == "Engine" { "ue" } else { "ns" };
        entries.push(json!({"InstallLocation":dir,"NamespaceId":ns,"ItemId":"id","AppName":app}));
    }
    put(&root, "1.item", json!({"AppName":"Partial","InstallLocation":root.join("Partial"),"bIsIncompleteInstall":true}));
    put(&root, "2.item", json!({"AppName":"DLC","InstallLocation":root.join("DLC"),"MainGameAppName":"Base","AppCategories":["games"]}));
    put(&root, "3.item", json!({"AppName":"Addon","InstallLocation":root.join("Addon"),"AppCategories":["addons"]}));
    put(
        &root,
        "4.item",
        json!({"AppName":"Redirect","InstallLocation":root.join("Redirect"),"AppCategories":["games"],
        "LaunchExecutable":"UplayLaunch.exe", "LaunchCommand":"-uplayid=7 -x"}),
    );
    put(&root, "5.item", json!({"AppName":"Relative","InstallLocation":"bad","AppCategories":["games"]}));
    put(&root, "6.item", json!({"AppName":"Expansion","InstallLocation":root.join("New"),"MainGameAppName":"New"}));
    let list = root.join("LauncherInstalled.dat");
    fs::write(&list, json!({"InstallationList":entries}).to_string()).unwrap();
    let installs = read(&manifests([root.clone()]), Some(&list), |id| (id == "7").then(|| root.join("Moved")));
    assert_eq!(installs.len(), 2);
    assert_eq!(installs[0].location, root.join("Moved"));
    assert_eq!(installs[0].exe, None);
    assert_eq!(installs[0].kind, AppKind::Game);
    assert_eq!(installs[1].origin.store_id().unwrap().as_str(), "epic:ns:id:New");
    assert_eq!(installs[1].kind, AppKind::Extra);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_newer_launchers_log_lists_by_its_last_word_with_its_caches_titles() {
    let root = root("eglv2");
    let dir = |name: &str| {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("game.exe"), []).unwrap();
        dir
    };
    let record = |id: &str, more: Value| {
        let mut record = json!({"installationId":id, "complete":true, "dir":dir(id), "platform":"Windows", "namespace":"ns", "itemId":id,
                                "artifactId":format!("App{id}"), "launchCommand":"", "launchExecutable":"game.exe"});
        record.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        record.to_string()
    };
    let lines = [
        json!({"version":1, "entries":0}).to_string(),
        record("a", json!({"complete":false, "pendingVersion":"1"})),
        record("a", json!({})),
        record("b", json!({})),
        record("c", json!({})),
        json!({"installationId":"c", "deleted":true}).to_string(),
        record("d", json!({"complete":false})),
        record("e", json!({"parentInstallationId":"a"})),
        record("f", json!({"namespace":"ue"})),
        record("g", json!({})),
        record("h", json!({}))[..40].to_owned(),
    ];
    fs::write(root.join("installations.jsonl"), lines.join("\n")).unwrap();
    fs::create_dir_all(root.join(r"cache\prod")).unwrap();
    let cache = json!({"items": {
        "a": {"item": {"title":"Alpha", "categories":[{"path":"games"}, {"path":"applications"}], "mainGameItem":null}},
        "g": {"item": {"title":"Tool", "categories":[{"path":"software"}]}},
        "x": {"item": null},
    }});
    fs::write(root.join(r"cache\prod\catalog-cache.json"), cache.to_string()).unwrap();
    let installs = read(&newer::log(&root), None, |_| None);
    let told: Vec<_> = installs.iter().map(|i| (i.origin.store_id().unwrap().as_str(), i.label.as_deref(), i.kind)).collect();
    assert_eq!(
        told,
        [
            ("epic:ns:a:Appa", Some("Alpha"), AppKind::Game),
            ("epic:ns:b:Appb", None, AppKind::Game),
            ("epic:ns:g:Appg", Some("Tool"), AppKind::Extra)
        ]
    );
    assert_eq!((installs[0].location.clone(), installs[0].exe.as_deref()), (root.join("a"), Some("game.exe")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_helpers_records_are_finished_games_not_the_launchers_own_parts() {
    let root = root("helper");
    fs::write(root.join("game.exe"), []).unwrap();
    let id = "8A2BA84300000000000000000000000F";
    let item = |id: &str, app: &str, state: &str| {
        json!({"v4": {"installationId":id, "state":state, "dir":root, "sandboxId":"ns", "itemId":"item", "artifactId":app,
                      "manifestData":{"launchExe":"game.exe"}}})
    };
    let files = [item(id, "App", "Installed"), item(id, "Pending", "Installing"), item("overlay", "Overlay", "Installed"), json!(["odd"])];
    for (at, file) in files.iter().enumerate() {
        fs::write(root.join(format!("{at}.egi")), file.to_string()).unwrap();
    }
    let installs = read(&newer::helper(&root), None, |_| None);
    let told: Vec<_> = installs.iter().map(|i| (i.origin.store_id().unwrap().as_str(), i.exe.as_deref(), i.kind)).collect();
    assert_eq!(told, [("epic:ns:item:App", Some("game.exe"), AppKind::Game)]);
    fs::remove_dir_all(root).unwrap();
}
