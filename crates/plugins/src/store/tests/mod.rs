//! The store over the real test guest: what install writes, what open trusts, what remove leaves.

mod layers;
mod versions;

use std::{fs, path::PathBuf};

use futures::{StreamExt, executor::block_on};
use model::{FailureKind, Locale, MapOffer, Ref, Snapshot, SourceId, Text, Value, market::Grant};
use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::tests::plugin;

struct Fixture {
    root: PathBuf,
    store: Store,
    _temp: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().to_owned();
        let store = Store::new(root.join("plugins"), root.join("plugins.lock"), root.join("cache"));
        Self { root, store, _temp: temp }
    }

    /// A copy of the test guest in `pick/<name>`, its manifest changed by `change`.
    fn pick(&self, name: &str, change: impl FnOnce(&mut serde_json::Value)) -> PathBuf {
        let dir = self.root.join("picks").join(name);
        for file in ["impulse_test_guest.wasm", "locales/en.ftl"] {
            fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
            fs::copy(plugin().join(file), dir.join(file)).unwrap();
        }
        let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(plugin().join("manifest.json")).unwrap()).unwrap();
        change(&mut manifest);
        fs::write(dir.join("manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        dir
    }

    fn install(&self, pick: &Path) {
        let approval = self.store.inspect(pick).unwrap();
        self.store.install(pick, &approval, &PluginOrigin::default(), None).unwrap();
    }

    fn folders(&self) -> Vec<String> {
        let mut names: Vec<_> =
            fs::read_dir(self.root.join("plugins")).into_iter().flatten().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

fn permission(name: &str) -> Grant {
    Grant::Permission(name.into())
}

fn id() -> SourceId {
    SourceId::new("plugin-test-guest").unwrap()
}

fn answer(plugin: &Capabilities) {
    let offer = MapOffer { id: Ref::new(&id(), "city"), name: String::new(), thumbnail: None, revision: Some("r1".into()) };
    let both = block_on(plugin.maps.as_ref().unwrap().map(&offer, &Locale::new("en")).collect::<Vec<_>>());
    // The guest's call needs no network for this map; the answer is kept.
    assert!(matches!(&both[..], [_, Snapshot::Fresh(Ok(_))]));
}

#[test]
fn an_alpha_install_needs_an_update_and_its_settings_follow_the_same_id() {
    let fixture = Fixture::new();
    let old = fixture.pick("alpha", |manifest| manifest["api"] = json!(1));
    let manifest = fs::read(old.join("manifest.json")).unwrap();
    let dir = fixture.root.join("plugins");
    fs::create_dir(&dir).unwrap();
    fs::rename(old, dir.join("alpha")).unwrap();
    let lock = fixture.root.join("plugins.lock");
    let alpha = json!({"version":2, "plugins":{"plugin-test-guest":{
        "dir":"alpha", "version":"1.0.0", "enabled":true, "values":{"level":7,"night":true},
        "files":{"manifest.json":bundle::hash(&manifest)}
    }}});
    fs::write(&lock, serde_json::to_vec(&alpha).unwrap()).unwrap();
    let store = Store::new(dir, lock, fixture.root.join("cache"));
    let old = &store.list()[0];
    assert_eq!((old.name.as_str(), old.failure.as_ref().unwrap().kind), ("Test guest", FailureKind::Unsupported));
    assert!(store.open(&id()).is_err());
    let approval = store.inspect(plugin()).unwrap();
    store.install(plugin(), &approval, &PluginOrigin::default(), None).unwrap();
    assert_eq!(store.list()[0].values, [Value::Number(7.), Value::Switch(true)]);
    answer(&store.open(&id()).unwrap().capabilities);
}

#[test]
fn only_a_disabled_install_can_clear_saved_data_and_it_keeps_the_install() {
    let fixture = Fixture::new();
    let pick = fixture.root.join("probe");
    fs::create_dir(&pick).unwrap();
    fs::write(pick.join("manifest.json"), include_bytes!("../../../tests/probe/manifest.json")).unwrap();
    fs::write(pick.join("main.js"), include_bytes!("../../../tests/probe/main.js")).unwrap();
    let store = &fixture.store;
    let approval = store.inspect(&pick).unwrap();
    store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    let id = &approval.id;
    let data = store.storage(id).join("values.json");
    disk::replace(&data, b"test").unwrap();
    assert_eq!(store.list()[0].storage_bytes, 4);
    assert!(store.clear_storage(id).is_err());
    store.set_enabled(id, false).unwrap();
    assert!(data.exists());
    store.clear_storage(id).unwrap();
    assert!(!data.exists());
    assert_eq!(store.list()[0].storage_bytes, 0);
    store.set_enabled(id, true).unwrap();
    assert!(store.open(id).is_ok());
    disk::replace(&data, b"test").unwrap();
    store.remove(id, false).unwrap();
    assert!(!data.exists());
}

#[test]
fn a_pack_runs_no_guest_and_pins_the_data_that_was_approved() {
    let fixture = Fixture::new();
    let pick = fixture.root.join("pack");
    fs::create_dir(&pick).unwrap();
    let file = pick.join("manifest.json");
    fs::write(&file, include_bytes!("../../../tests/pin-pack/manifest.json")).unwrap();
    let approval = fixture.store.inspect(&pick).unwrap();
    fixture.store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    let opened = fixture.store.open(&approval.id).unwrap();
    assert!(opened.capabilities.sources().next().is_none() && opened.active.guest.is_none());
    assert_eq!(opened.active.styles[0].id, "plugin-waypoints/trail");
    fs::write(file, include_bytes!("../../../tests/theme/manifest.json")).unwrap();
    assert!(fixture.store.install(&pick, &approval, &PluginOrigin::default(), None).is_err());
    assert!(opened.active.life.live());
}

#[test]
fn a_packs_file_is_served_as_approved_and_refused_once_it_changed() {
    let fixture = Fixture::new();
    let pick = fixture.root.join("art");
    fs::create_dir_all(pick.join("assets")).unwrap();
    fs::write(pick.join("manifest.json"), include_bytes!("../../../tests/theme/manifest.json")).unwrap();
    fs::write(pick.join("assets/a.png"), b"picture").unwrap();
    let approval = fixture.store.inspect(&pick).unwrap();
    fixture.store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    let opened = fixture.store.open(&approval.id).unwrap();
    let served = |name: &str| opened.capabilities.downloads.as_ref().unwrap().download(&opened.active.address(name).unwrap());
    assert_eq!(served("assets/a.png").unwrap(), b"picture");
    assert_eq!(served("assets/b.png").unwrap_err().kind, FailureKind::NotFound);
    assert_eq!(served("https://elsewhere.example.org/a.png").unwrap_err().kind, FailureKind::Refused);
    let dir = fixture.store.state.lock().lock.plugins[approval.id.as_str()].dir.clone();
    fs::write(fixture.root.join("plugins").join(dir).join("assets/a.png"), b"another").unwrap();
    assert!(fixture.store.open(&approval.id).is_ok(), "checked when it is read, not at every start");
    let changed = fixture.store.open(&approval.id).unwrap();
    let url = changed.active.address("assets/a.png").unwrap();
    assert_eq!(changed.capabilities.downloads.unwrap().download(&url).unwrap_err().kind, FailureKind::Refused);
    assert_eq!(served("assets/a.png").unwrap_err().kind, FailureKind::Refused, "a version replaced serves nothing");
}

#[test]
fn a_new_install_reads_nothing_an_earlier_one_of_its_id_left() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    let (data, answers) = (fixture.store.storage(&id()).join("values.json"), fixture.root.join("cache/plugin-test-guest/left.json"));
    let leave = || [&data, &answers].map(|file| disk::replace(file, b"left").unwrap());
    leave();
    fixture.install(&pick);
    assert!(!data.exists() && !answers.exists());
    leave();
    fixture.install(&pick);
    assert!(data.exists() && answers.exists(), "the same plugin keeps its own");
}

#[test]
fn a_script_is_checked_before_replacing_a_working_pick_and_cannot_widen_its_grants() {
    let fixture = Fixture::new();
    let pick = fixture.root.join("script");
    fs::create_dir(&pick).unwrap();
    let file = pick.join("manifest.json");
    let script = pick.join("main.js");
    fs::write(&file, include_bytes!("../../../tests/autofind-lab/manifest.json")).unwrap();
    fs::write(&script, include_bytes!("../../../tests/autofind-lab/main.js")).unwrap();
    let approval = fixture.store.inspect(&pick).unwrap();
    fixture.store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    let active = fixture.store.open(&approval.id).unwrap().active;
    assert!(active.rule.is_some());
    for invalid in ["function main(", "function notMain() {}"] {
        fs::write(&script, invalid).unwrap();
        assert!(fixture.store.inspect(&pick).is_err());
    }
    fs::write(script, "function main() {return []}").unwrap();
    let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    manifest["permissions"] = json!(["write.approval"]);
    fs::write(&file, manifest.to_string()).unwrap();
    assert!(fixture.store.inspect(&pick).is_err());
    manifest["permissions"] = json!(["read.game"]);
    fs::write(&file, manifest.to_string()).unwrap();
    assert_eq!(fixture.store.inspect(&pick).unwrap().replaces.unwrap().access.new, [permission("read.game")]);
    assert!(fixture.store.install(&pick, &approval, &PluginOrigin::default(), None).is_err());
    assert!(active.life.live());
    fixture.store.set_enabled(&approval.id, false).unwrap();
    assert!(!active.life.live());
}

#[test]
fn an_installed_plugin_opens_and_a_file_changed_after_install_makes_open_refuse() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("a", |_| {}));
    let plugin = fixture.store.open(&id()).unwrap().capabilities;
    assert!(plugin.maps.is_some() && plugin.titles.is_some() && plugin.downloads.is_some() && plugin.caches.is_some());
    assert_eq!(plugin.sources().map(|source| source.id()).collect::<Vec<_>>(), vec![id(); 4]);
    assert_eq!(fixture.store.enabled(), [id()]);
    let installed = &fixture.store.list()[0];
    assert_eq!((installed.name.as_str(), installed.version.as_str(), installed.enabled), ("Test guest", "1.0.0", true));
    assert_eq!(installed.access.hosts, ["*.tiles.example.com", "tiles.example.com"]);
    let folder = fixture.root.join("plugins").join(&fixture.store.state.lock().lock.plugins["plugin-test-guest"].dir);
    for (what, change) in [("a changed file", 0), ("a file added", 1), ("a file gone", 2)] {
        let file = folder.join("locales/en.ftl");
        let extra = folder.join("locales/fr.ftl");
        let original = fs::read(&file).unwrap();
        match change {
            0 => fs::write(&file, "level-label = Other").unwrap(),
            1 => fs::write(&extra, "a = A").unwrap(),
            _ => fs::remove_file(&file).unwrap(),
        }
        let failure = fixture.store.open(&id()).err().unwrap_or_else(|| panic!("{what} was opened"));
        assert_eq!(failure.kind, FailureKind::Refused, "{what}");
        assert!(failure.detail.contains("files changed since install: install it again"), "{what}: {}", failure.detail);
        assert!(fixture.store.list()[0].failure.is_some(), "{what}: the open failure is shown");
        let _ = fs::remove_file(&extra);
        fs::write(&file, original).unwrap();
    }
    assert!(fixture.store.open(&id()).is_ok() && fixture.store.list()[0].failure.is_none());
    fixture.store.set_enabled(&id(), false).unwrap();
    assert!(fixture.store.enabled().is_empty());
    assert_eq!(fixture.store.open(&id()).err().map(|e| e.kind), Some(FailureKind::Refused));
    assert_eq!(fixture.store.open(&SourceId::new("plugin-nobody").unwrap()).err().map(|e| e.kind), Some(FailureKind::NotFound));
}

#[test]
fn a_pick_changed_between_inspect_and_install_is_refused() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    let approval = fixture.store.inspect(&pick).unwrap();
    fs::write(pick.join("locales/en.ftl"), "level-label = Changed").unwrap();
    assert_eq!(fixture.store.install(&pick, &approval, &PluginOrigin::default(), None).err().map(|e| e.kind), Some(FailureKind::Refused));
    assert!(fixture.store.list().is_empty() && fixture.folders().is_empty());
}

#[test]
fn an_update_keeps_the_values_removes_the_old_folder_and_reports_what_it_widens() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("v1", |_| {}));
    fixture.store.set_value(&id(), "level", Value::Number(7.)).unwrap();
    let before = fixture.folders();
    let v2 = fixture.pick("v2", |manifest| {
        manifest["version"] = json!("2.0.0");
        manifest["hosts"] = json!(["tiles.example.com", "new.example.com"]);
        manifest["links"] = json!(["wiki.example.com", "docs.example.com"]);
    });
    let approval = fixture.store.inspect(&v2).unwrap();
    let replaces = approval.replaces.as_ref().unwrap();
    assert_eq!(replaces.version, "1.0.0");
    assert_eq!(replaces.access.new, [Grant::Host("new.example.com".into()), Grant::Link("docs.example.com".into())]);
    assert!(replaces.widens() && replaces.parts.new.is_empty());
    fixture.store.install(&v2, &approval, &PluginOrigin::default(), None).unwrap();
    let after = fixture.folders();
    assert_eq!((before.len(), after.len()), (1, 1));
    assert_ne!(before, after, "the old folder went");
    let installed = &fixture.store.list()[0];
    assert_eq!((installed.version.as_str(), installed.values[0].clone()), ("2.0.0", Value::Number(7.)));
    assert_eq!(installed.access.hosts, ["tiles.example.com", "new.example.com"]);
    assert!(fixture.store.open(&id()).is_ok());
    let fresh = Fixture::new();
    let approval = fresh.store.inspect(&v2).unwrap();
    assert_eq!(approval.replaces, None);
}

#[test]
fn installing_the_same_bytes_again_works() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    fixture.install(&pick);
    let folders = fixture.folders();
    fixture.install(&pick);
    assert_eq!(fixture.folders(), folders);
    assert!(fixture.store.open(&id()).is_ok());
    assert_eq!(fixture.store.list().len(), 1);
}

#[test]
fn installing_the_same_pick_again_repairs_a_damaged_folder() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    fixture.install(&pick);
    let folder = fixture.root.join("plugins").join(&fixture.store.state.lock().lock.plugins["plugin-test-guest"].dir);
    fs::write(folder.join("locales/en.ftl"), "level-label = Damaged").unwrap();
    assert!(fixture.store.open(&id()).is_err());
    fixture.install(&pick);
    assert!(fixture.store.open(&id()).is_ok());
    assert_eq!(fixture.folders().len(), 1);
}

#[test]
fn a_module_that_does_not_compile_is_refused_before_anything_is_installed() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    fs::write(pick.join("impulse_test_guest.wasm"), b"not a module").unwrap();
    assert_eq!(fixture.store.inspect(&pick).err().map(|e| e.failure.kind), Some(FailureKind::Refused));
    assert!(fixture.store.list().is_empty() && fixture.folders().is_empty());
}

#[test]
fn a_module_without_the_abi_is_refused_before_anything_is_installed() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    fs::write(pick.join("impulse_test_guest.wasm"), wat::parse_str("(module)").unwrap()).unwrap();
    let failure = fixture.store.inspect(&pick).err().unwrap().failure;
    assert_eq!(failure.kind, FailureKind::Refused);
    assert!(failure.detail.contains("does not export"), "{}", failure.detail);
    assert!(fixture.store.list().is_empty() && fixture.folders().is_empty());
}

#[test]
fn a_failed_save_leaves_the_settings_registration_and_files_intact() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("a", |_| {}));
    let plugin = fixture.store.open(&id()).unwrap().capabilities;
    answer(&plugin);
    // A folder where the lock file goes: the save fails.
    fs::remove_file(fixture.root.join("plugins.lock")).unwrap();
    fs::create_dir(fixture.root.join("plugins.lock")).unwrap();
    assert!(fixture.store.set_value(&id(), "level", Value::Number(7.)).is_err());
    assert!(fixture.store.set_enabled(&id(), false).is_err());
    assert_eq!(fixture.store.enabled(), [id()]);
    assert_eq!(fixture.store.list()[0].values[0], Value::Number(5.));
    assert!(fixture.store.remove(&id(), false).is_err());
    assert_eq!(fixture.folders().len(), 1);
    assert!(fixture.root.join("cache/plugin-test-guest").is_dir() && fixture.store.list().len() == 1);
    fs::remove_dir(fixture.root.join("plugins.lock")).unwrap();
    let caches = plugin.caches.unwrap();
    block_on(caches.clear(&block_on(caches.stores())[0].id));
    assert_eq!(fixture.store.list()[0].bytes, 0, "the retire flag stayed unset");
}

#[test]
fn a_file_where_the_folder_goes_is_replaced_and_a_matching_folder_is_kept_untouched() {
    let fixture = Fixture::new();
    let pick = fixture.pick("a", |_| {});
    fixture.install(&pick);
    let name = fixture.store.state.lock().lock.plugins["plugin-test-guest"].dir.clone();
    let target = fixture.root.join("plugins").join(&name);
    fixture.store.set_enabled(&id(), false).unwrap();
    assert!(fixture.store.enabled().is_empty());
    let bundle = Bundle::read(&pick).unwrap();
    install::write(&fixture.root.join("plugins"), &name, &bundle).unwrap();
    assert_eq!(fixture.folders(), std::slice::from_ref(&name), "a matching folder needs no staging");
    fs::remove_dir_all(&target).unwrap();
    fs::write(&target, b"stray").unwrap();
    install::write(&fixture.root.join("plugins"), &name, &bundle).unwrap();
    assert!(target.is_dir() && Bundle::read(&target).is_ok());
}

#[test]
fn a_lock_that_cannot_be_saved_fails_the_install_and_leaves_no_new_folder() {
    let fixture = Fixture::new();
    fs::write(fixture.root.join("plugins.lock"), r#"{"version":3}"#).unwrap();
    let store = Store::new(fixture.root.join("plugins"), fixture.root.join("plugins.lock"), fixture.root.join("cache"));
    let pick = fixture.pick("a", |_| {});
    let approval = store.inspect(&pick).unwrap();
    assert!(store.install(&pick, &approval, &PluginOrigin::default(), None).is_err());
    assert!(fixture.folders().is_empty() && store.list().is_empty());
}

#[test]
fn a_manifest_that_differs_from_the_lock_is_refused_by_list_and_set_value() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("a", |_| {}));
    let folder = fixture.root.join("plugins").join(&fixture.store.state.lock().lock.plugins["plugin-test-guest"].dir);
    let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(folder.join("manifest.json")).unwrap()).unwrap();
    manifest["name"] = json!("Other");
    fs::write(folder.join("manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let listed = &fixture.store.list()[0];
    assert_eq!(listed.failure.as_ref().map(|failure| failure.kind), Some(FailureKind::Refused));
    assert_ne!(listed.name, "Other");
    assert_eq!(fixture.store.set_value(&id(), "level", Value::Number(7.)).err().map(|e| e.kind), Some(FailureKind::Refused));
}

#[test]
fn remove_leaves_no_folder_lock_entry_values_or_answers_and_a_call_in_flight_does_not_bring_them_back() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("a", |_| {}));
    fixture.store.set_value(&id(), "night", Value::Switch(true)).unwrap();
    let plugin = fixture.store.open(&id()).unwrap().capabilities;
    answer(&plugin);
    let answers = fixture.root.join("cache/plugin-test-guest");
    assert!(answers.is_dir() && fixture.store.list()[0].bytes > 0);
    // The stream holds the plugin's inside, not the `Plugin`: the store cannot reach it through a `Weak`.
    let offer = MapOffer { id: Ref::new(&id(), "city"), name: String::new(), thumbnail: None, revision: Some("r9".into()) };
    let in_flight = plugin.maps.as_ref().unwrap().map(&offer, &Locale::new("en"));
    drop(plugin);
    fixture.store.remove(&id(), false).unwrap();
    assert!(fixture.folders().is_empty() && !answers.exists() && fixture.store.list().is_empty());
    let lock = fs::read_to_string(fixture.root.join("plugins.lock")).unwrap();
    assert!(!lock.contains("night") && !lock.contains("test-guest"), "{lock}");
    let both = block_on(in_flight.collect::<Vec<_>>());
    assert!(matches!(&both[..], [Snapshot::Cached(None)]), "retirement denied a fresh call");
    assert!(!answers.exists(), "and kept nothing");
    // A later install starts a fresh flag.
    fixture.install(&fixture.pick("b", |_| {}));
    answer(&fixture.store.open(&id()).unwrap().capabilities);
    assert!(answers.is_dir());
}

#[test]
fn a_value_is_saved_only_for_a_known_setting_it_fits_and_reaches_the_list() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("a", |_| {}));
    let refused = |setting: &str, value: Value| fixture.store.set_value(&id(), setting, value).err().map(|e| e.kind);
    assert_eq!(refused("nope", Value::Number(1.)), Some(FailureKind::Refused));
    assert_eq!(refused("level", Value::Number(10.)), Some(FailureKind::Refused));
    assert_eq!(refused("level", Value::Number(2.5)), Some(FailureKind::Refused));
    assert_eq!(refused("level", Value::Text("3".into())), Some(FailureKind::Refused));
    assert_eq!(refused("night", Value::Number(1.)), Some(FailureKind::Refused));
    assert_eq!(refused("level", Value::Number(f64::NAN)), Some(FailureKind::Refused));
    assert_eq!(fixture.store.list()[0].values, [Value::Number(5.), Value::Switch(false)]);
    assert_eq!(refused("level", Value::Number(5.)), None, "a whole number from the UI");
    assert_eq!(refused("level", Value::Number(8.)), None);
    assert_eq!(refused("night", Value::Switch(true)), None);
    let installed = &fixture.store.list()[0];
    assert_eq!(installed.values, [Value::Number(8.), Value::Switch(true)]);
    assert_eq!(installed.settings[0].label, Text::key(&id(), "level-label"));
    assert_eq!(installed.settings[0].hint, Some(Text::key(&id(), "level-hint")));
    let reopened = Store::new(fixture.root.join("plugins"), fixture.root.join("plugins.lock"), fixture.root.join("cache"));
    assert_eq!(reopened.list()[0].values, installed.values, "kept beside the lock entry");
}

#[test]
fn a_plugin_that_kept_answers_lists_their_size_and_clears_them() {
    let fixture = Fixture::new();
    fixture.install(&fixture.pick("a", |_| {}));
    let plugin = fixture.store.open(&id()).unwrap().capabilities;
    answer(&plugin);
    let caches = plugin.caches.unwrap();
    let [store] = &block_on(caches.stores())[..] else { panic!("one store") };
    assert_eq!(store.bytes, fixture.store.list()[0].bytes);
    block_on(caches.clear(&store.id));
    assert_eq!(fixture.store.list()[0].bytes, 0);
}
