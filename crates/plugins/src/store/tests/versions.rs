//! One version after another: what an unattended install may do, what the lock keeps of each, what a removal leaves.

use model::market::{Access, Change};

use super::*;

fn version(fixture: &Fixture, version: &str, change: impl FnOnce(&mut serde_json::Value)) -> PathBuf {
    fixture.pick(version, |manifest| {
        manifest["version"] = json!(version);
        change(manifest);
    })
}

fn unattended(store: &Store, pick: &Path, over: &Installed) -> Result<bool, Failure> {
    store.install(pick, &store.inspect(pick).unwrap(), &PluginOrigin::default(), Some(over))
}

#[test]
fn an_unattended_install_never_widens_and_leaves_a_plugin_that_is_off_as_it_is() {
    let fixture = Fixture::new();
    let store = &fixture.store;
    let first = version(&fixture, "1.0.0", |_| {});
    let elsewhere = Fixture::new();
    elsewhere.install(&first);
    assert!(unattended(store, &first, &elsewhere.store.list()[0]).is_err(), "the first install is always approved");
    assert!(store.list().is_empty() && fixture.folders().is_empty());
    fixture.install(&first);
    store.set_enabled(&id(), false).unwrap();
    let over = &store.list()[0];
    let approved = over.approved;
    let wider = version(&fixture, "1.1.0", |manifest| manifest["hosts"] = json!(["*.example.com"]));
    assert_eq!(unattended(store, &wider, over).err().map(|e| e.kind), Some(FailureKind::Refused));
    assert_eq!((store.list()[0].version.as_str(), fixture.folders().len()), ("1.0.0", 1));
    let narrower = version(&fixture, "1.2.0", |manifest| manifest["hosts"] = json!(["a.tiles.example.com"]));
    assert!(!unattended(store, &narrower, over).unwrap());
    let row = &store.list()[0];
    assert_eq!((row.version.as_str(), row.enabled, row.approved), ("1.2.0", false, approved));
    assert_eq!(row.access.hosts, ["a.tiles.example.com"], "what it gave up is asked for again");
    assert!(unattended(store, &first, row).is_err());
}

#[test]
fn an_update_never_lands_on_what_took_the_place_of_the_version_it_was_chosen_for() {
    let fixture = Fixture::new();
    let store = &fixture.store;
    let [first, next] = ["1.0.0", "1.1.0"].map(|number| version(&fixture, number, |_| {}));
    fixture.install(&first);
    let over = &store.list()[0];
    let origin = PluginOrigin::Repository { address: "https://two.test/index.json".into() };
    store.install(&first, &store.inspect(&first).unwrap(), &origin, None).unwrap();
    assert_eq!(unattended(store, &next, over).err().map(|e| e.kind), Some(FailureKind::Refused), "the same files from another place");
    assert_eq!((store.list()[0].origin.clone(), fixture.folders().len()), (origin, 1));
}

#[test]
fn a_part_that_listens_needs_the_user_even_without_a_permission() {
    let part = |slot: &str| Change {
        new: vec![serde_json::from_value(json!({"id": "a", "slot": slot, "title": "A"})).unwrap()],
        same: vec![],
        gone: vec![],
    };
    let replaced = |slot| Replaced { version: String::new(), access: Access::default().since(&Access::default()), parts: part(slot) };
    assert!(replaced("search").widens() && replaced("tables").widens());
    assert!(!replaced("home").widens());
}

#[test]
fn a_removal_that_keeps_gives_settings_and_saved_data_to_the_next_install_only() {
    let fixture = Fixture::new();
    let store = &fixture.store;
    let pick = fixture.pick("a", |_| {});
    let data = store.storage(&id()).join("values.json");
    fixture.install(&pick);
    store.set_value(&id(), "level", Value::Number(7.)).unwrap();
    disk::replace(&data, b"saved").unwrap();
    store.remove(&id(), true).unwrap();
    assert!(store.list().is_empty() && fixture.folders() == [".data"] && data.exists());
    fixture.install(&pick);
    assert_eq!((store.list()[0].values[0].clone(), store.list()[0].storage_bytes), (Value::Number(7.), 5));
    store.remove(&id(), false).unwrap();
    assert!(!data.exists());
    fixture.install(&pick);
    assert_eq!(store.list()[0].values[0], Value::Number(5.));
}

#[test]
fn the_lock_remembers_where_a_version_came_from() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    let approval = fixture.store.inspect(&pick).unwrap();
    let origin = PluginOrigin::Repository { address: "https://example.com/index.json".into() };
    fixture.store.install(&pick, &approval, &origin, None).unwrap();
    let reopened = Store::new(fixture.root.join("plugins"), fixture.root.join("plugins.lock"), fixture.root.join("cache"));
    let row = &reopened.list()[0];
    assert_eq!((&row.origin, row.digest.as_str()), (&origin, approval.digest.as_str()));
    assert!(row.installed > 0 && row.approved > 0 && row.file_bytes == approval.size);
}

#[test]
fn a_page_file_is_served_as_approved_and_what_changed_is_named() {
    let fixture = Fixture::new();
    let store = &fixture.store;
    let pick = fixture.pick("a", |manifest| manifest["icon"] = json!("icon.png"));
    fs::write(pick.join("README.md"), "# Guest").unwrap();
    fs::write(pick.join("icon.png"), b"png").unwrap();
    fixture.install(&pick);
    store.set_enabled(&id(), false).unwrap();
    assert_eq!(store.file(&id(), "README.md").unwrap(), b"# Guest", "a plugin that is off has its page too");
    assert_eq!(store.file(&id(), "icon.png").unwrap(), b"png");
    assert_eq!(store.file(&id(), "manifest.json").unwrap_err().kind, FailureKind::NotFound);
    assert!(store.changed(&id()).is_empty());
    let folder = store.list()[0].folder.clone();
    fs::write(folder.join("README.md"), "# Other").unwrap();
    fs::remove_file(folder.join("locales/en.ftl")).unwrap();
    assert_eq!(store.file(&id(), "README.md").unwrap_err().kind, FailureKind::Refused);
    assert_eq!(store.changed(&id()), ["README.md", "locales/en.ftl"]);
}
