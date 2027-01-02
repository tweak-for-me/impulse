use std::{fs, sync::Arc};

use model::{PluginHost, Value};

use super::host::{Fake, id};
use crate::{
    plugins::{Plugins, Suspended},
    storage::temp_paths,
};

#[test]
fn a_native_start_reads_no_layout_no_repositories_and_no_marker() {
    let paths = temp_paths();
    let plugins = Plugins::new(Fake::with(&[]), Arc::default(), &paths);
    assert!(plugins.boot(false).is_none());
    assert!(plugins.layout.get().is_none());
    assert!(!paths.plugin_start().exists() && fs::read_dir(paths.root()).unwrap().next().is_none());
}

#[test]
fn a_crashed_start_suspends_execution_and_names_the_plugin_that_was_starting() {
    for (left, named) in [
        ("plugin-a\n", Some("plugin-a")),
        ("plugin-a\nplugin-ui\n", Some("plugin-ui")),
        ("plugin-a\nplugin-ui\n\n", None),
        ("{}", None),
        ("", None),
        ("..\\evil\n", None),
    ] {
        let paths = temp_paths();
        let host = Fake::with(&["plugin-ui"]);
        let plugins = Plugins::new(host.clone(), Arc::default(), &paths);
        fs::write(paths.plugin_start(), left).unwrap();
        let start = plugins.boot(false);
        plugins.set_value(&id("plugin-ui"), "option", Value::Switch(true)).unwrap();
        assert!(plugins.safe_mode() && plugins.active().is_empty());
        assert_eq!(plugins.suspended(), Some(Suspended { plugin: named.map(id) }), "{left:?}");
        drop(start);
        assert!(!paths.plugin_start().exists());
        assert_eq!(host.enabled(), [id("plugin-ui")]);
    }
}

#[test]
fn the_marker_names_each_plugin_as_it_starts_and_goes_once_the_start_held() {
    let paths = temp_paths();
    let plugins = Plugins::new(Fake::with(&["plugin-a", "plugin-ui"]), Arc::default(), &paths);
    let start = plugins.boot(false).unwrap();
    assert_eq!(fs::read_to_string(paths.plugin_start()).unwrap(), "plugin-a\nplugin-ui\n\n");
    drop(start);
    assert!(!paths.plugin_start().exists() && plugins.suspended().is_none());
}

#[test]
fn a_suspended_start_goes_on_without_the_one_that_was_starting() {
    let paths = temp_paths();
    let host = Fake::with(&["plugin-a", "plugin-ui"]);
    let plugins = Plugins::new(host.clone(), Arc::default(), &paths);
    fs::write(paths.plugin_start(), "plugin-a\n").unwrap();
    let start = plugins.boot(false);
    let again = plugins.resume(Some(&id("plugin-a"))).unwrap();
    assert!(!plugins.safe_mode() && plugins.suspended().is_none());
    assert_eq!(plugins.active().iter().map(|active| active.id.clone()).collect::<Vec<_>>(), [id("plugin-ui")]);
    assert_eq!(host.enabled(), [id("plugin-ui")], "it is off for good");
    drop(start);
    assert!(paths.plugin_start().exists(), "the marker is the new start's now");
    drop(again);
    assert!(!paths.plugin_start().exists());
}

#[test]
fn a_start_without_plugins_ends_the_suspension() {
    let paths = temp_paths();
    let plugins = Plugins::new(Fake::with(&["plugin-a"]), Arc::default(), &paths);
    assert!(plugins.boot(true).is_none(), "nothing to end");
    fs::write(paths.plugin_start(), "plugin-a\n").unwrap();
    drop(plugins.boot(true));
    assert!(!paths.plugin_start().exists() && plugins.safe_mode() && plugins.suspended().is_none());
}
