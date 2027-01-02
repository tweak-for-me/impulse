mod health;
pub mod host;
mod places;
mod start;

use std::sync::{Arc, atomic::Ordering};

use model::{PluginHost, Value};
use parking_lot::Mutex;

use self::host::{Fake, id};
use super::*;

#[test]
fn start_adds_the_enabled_plugins_that_open_and_disabling_or_removing_takes_them_out() {
    let fake = Fake::with(&["plugin-a", "plugin-b", "plugin-c"]);
    fake.set_enabled(&id("plugin-b"), false).unwrap();
    fake.broken.lock().push(id("plugin-c"));
    let registry = Arc::new(Registry::default());
    let plugins = Plugins::new(fake.clone(), registry.clone(), &crate::storage::temp_paths());
    plugins.start(|_| {});
    let there = || ["plugin-a", "plugin-b", "plugin-c"].map(|name| registry.has(&id(name)));
    assert_eq!(there(), [true, false, false]);
    plugins.set_enabled(&id("plugin-b"), true).unwrap();
    assert_eq!(there(), [true, true, false]);
    assert!(plugins.set_enabled(&id("plugin-c"), true).is_err(), "a broken plugin stays out");
    plugins.set_enabled(&id("plugin-a"), false).unwrap();
    plugins.remove(&id("plugin-b"), false).unwrap();
    assert_eq!(there(), [false, false, false]);
    assert!(fake.installed.lock().iter().all(|plugin| plugin.id != id("plugin-b")));
    assert_eq!(fake.lists.load(Ordering::Relaxed), 0, "no cache is measured for it");
}

#[test]
fn a_refused_save_never_interrupts_the_registration() {
    let plugin = id("plugin-a");
    let fake = Fake { stuck: true, installed: Mutex::new(vec![host::plugin("plugin-a")]), ..Fake::default() };
    let registry = Arc::new(Registry::default());
    let plugins = Plugins::new(Arc::new(fake), registry.clone(), &crate::storage::temp_paths());
    plugins.start(|_| {});
    let mut changes = registry.changes();
    assert!(plugins.set_enabled(&plugin, false).is_err());
    assert!(plugins.set_value(&plugin, "level", Value::Number(2.)).is_err());
    assert!(plugins.remove(&plugin, false).is_err());
    assert!(registry.has(&plugin));
    assert!(matches!(changes.try_recv(), Err(futures::channel::mpsc::TryRecvError::Empty)));
}

#[test]
fn a_failed_reopen_retires_the_old_instance_and_the_next_edit_retries() {
    let plugin = id("plugin-a");
    let host = Fake::with(&["plugin-a"]);
    let registry = Arc::new(Registry::default());
    let plugins = Plugins::new(host.clone(), registry.clone(), &crate::storage::temp_paths());
    plugins.start(|_| {});
    host.broken.lock().push(plugin.clone());
    assert!(plugins.set_value(&plugin, "level", Value::Number(2.)).is_err());
    assert!(!registry.has(&plugin));
    host.broken.lock().clear();
    plugins.set_value(&plugin, "level", Value::Number(3.)).unwrap();
    assert!(registry.has(&plugin));
}

#[test]
fn a_value_replaces_a_running_plugin_and_leaves_a_stopped_one_out() {
    let fake = Fake::with(&["plugin-a", "plugin-b"]);
    fake.set_enabled(&id("plugin-b"), false).unwrap();
    let registry = Arc::new(Registry::default());
    let plugins = Plugins::new(fake, registry.clone(), &crate::storage::temp_paths());
    plugins.start(|_| {});
    let mut changes = registry.changes();
    plugins.set_value(&id("plugin-a"), "level", Value::Number(2.)).unwrap();
    plugins.set_value(&id("plugin-b"), "level", Value::Number(2.)).unwrap();
    let told = [(); 2].map(|_| changes.try_recv().unwrap());
    assert_eq!(told.map(|c| (c.source, c.added)), [(id("plugin-a"), false), (id("plugin-a"), true)]);
    assert!(!registry.has(&id("plugin-b")));
}

#[test]
fn ui_only_activation_replaces_its_catalog_without_registering_a_source() {
    let id = id("plugin-ui");
    let host = Fake::with(&["plugin-ui"]);
    let registry = Arc::new(Registry::default());
    let paths = crate::storage::temp_paths();
    let plugins = Plugins::new(host, registry.clone(), &paths);
    let mut changes = registry.changes();
    plugins.start(|_| {});
    let old = plugins.active().pop().unwrap();
    assert!(!registry.has(&id));
    assert_eq!(old.texts[0].0.as_ref(), "en");
    plugins.set_value(&id, "option", Value::Switch(true)).unwrap();
    assert!(!old.life.live());
    assert_ne!(old.life.generation, plugins.active()[0].life.generation);
    plugins.set_enabled(&id, false).unwrap();
    assert!(plugins.active().is_empty());
    assert!(changes.try_recv().is_err());
}
