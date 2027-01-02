use std::{sync::Arc, time::Duration};

use futures::{FutureExt, StreamExt};
use model::{
    Installed, Mistake, Value, Wrong,
    extensions::{Slot, Told},
};

use super::host::{Fake, id, part, plugin};
use crate::{
    plugins::{Event, Plugins},
    storage::temp_paths,
};

fn running() -> (Arc<Fake>, Plugins) {
    let host = Fake::with(&["plugin-a"]);
    let plugins = Plugins::new(host.clone(), Arc::default(), &temp_paths());
    plugins.start(|_| {});
    (host, plugins)
}

fn tell(host: &Fake, told: Told) {
    let life = host.running.lock()[&id("plugin-a")].clone();
    life.tell(told);
}

fn fault(message: &str) -> Told {
    let mistake = Mistake { file: "main.js".into(), at: None, what: Wrong::Said(message.into()), around: Vec::new(), stack: Vec::new() };
    Told::Fault { part: "notes".into(), mistake }
}

#[test]
fn the_last_faults_are_kept_with_the_game_they_came_in() {
    let (host, plugins) = running();
    for n in 0..40 {
        plugins.playing((n == 39).then_some("Elden Ring"));
        tell(&host, fault(&format!("no {n}")));
    }
    let faults = plugins.health(&id("plugin-a")).faults;
    assert_eq!((faults.len(), faults[0].message.as_str(), faults[31].message.as_str()), (32, "no 39", "no 8"));
    assert_eq!((faults[0].game.as_deref(), faults[1].game.as_deref()), (Some("Elden Ring"), None));
    assert!(plugins.health(&id("plugin-b")).faults.is_empty());
}

#[test]
fn a_stop_is_told_marks_its_fault_and_ends_when_the_user_turns_it_on_again() {
    let (host, plugins) = running();
    let mut events = plugins.listen().unwrap();
    assert!(plugins.listen().is_none(), "there is one stream");
    tell(&host, fault("first"));
    tell(&host, fault("last"));
    host.running.lock()[&id("plugin-a")].stop();
    let health = plugins.health(&id("plugin-a"));
    assert!(health.stopped.is_some() && health.faults[0].stopped && !health.faults[1].stopped);
    assert_eq!(plugins.stopped(), [id("plugin-a")]);
    let mut told = Vec::new();
    while let Some(Some(event)) = events.next().now_or_never() {
        told.push(event);
    }
    assert!(told.ends_with(&[Event::Active, Event::Health(id("plugin-a"))]), "{told:?}");
    plugins.set_enabled(&id("plugin-a"), true).unwrap();
    let health = plugins.health(&id("plugin-a"));
    assert!(health.stopped.is_none() && health.faults.len() == 2, "what it did stays to be read");
}

#[test]
fn a_part_says_when_it_last_answered() {
    let (host, plugins) = running();
    tell(&host, Told::Ran { part: "notes".into(), drawn: Some((Duration::ZERO, Duration::ZERO)) });
    tell(&host, fault("no"));
    let good = plugins.health(&id("plugin-a")).good;
    assert!(good["notes"] > 0 && good.len() == 1);
}

#[test]
fn a_report_has_what_an_author_needs_and_nothing_of_the_users() {
    let (host, plugins) = running();
    plugins.playing(Some("Elden Ring"));
    tell(&host, fault("cannot reach ws://my-server"));
    let mut exception = fault(r"could not open C:\Users\maria\my notes");
    if let Told::Fault { mistake, .. } = &mut exception {
        mistake.file = r"C:\Users\maria\notes.js".into();
        mistake.at = Some((12, 7));
    }
    tell(&host, exception);
    tell(&host, fault("stopped in Elden Ring"));
    let own = Installed {
        parts: vec![part(Slot::Panel, "notes")],
        values: vec![Value::Text("my-server".into()), Value::Text(String::new()), Value::Switch(true)],
        folder: "C:\\Users\\maria\\plugins".into(),
        ..plugin("plugin-a")
    };
    let report = plugins.report(&own);
    assert!(report.starts_with("plugin-a 1.0.0 (a)\nImpulse "), "{report}");
    assert!(report.contains("- main.js: notes \"notes\": cannot reach ws://...\n"), "{report}");
    assert!(report.contains("notes.js:12:7"));
    for private in ["Elden", "maria", "my-server"] {
        assert!(!report.contains(private), "{report}");
    }
}

#[test]
fn a_removed_plugin_leaves_no_faults_to_one_installed_later() {
    let (host, plugins) = running();
    tell(&host, fault("no"));
    plugins.remove(&id("plugin-a"), false).unwrap();
    assert!(plugins.health(&id("plugin-a")).faults.is_empty());
}

#[test]
fn what_a_replaced_version_still_says_is_not_the_new_ones() {
    let (host, plugins) = running();
    let old = host.running.lock()[&id("plugin-a")].clone();
    plugins.set_enabled(&id("plugin-a"), true).unwrap();
    old.tell(Told::Stopped);
    old.tell(fault("late"));
    let health = plugins.health(&id("plugin-a"));
    assert!(health.stopped.is_none() && health.faults.is_empty());
}

#[test]
fn a_changed_text_setting_takes_the_faults_that_may_quote_the_old_one() {
    let (host, plugins) = running();
    tell(&host, fault("no such server: my-server"));
    plugins.set_value(&id("plugin-a"), "level", Value::Number(1.)).unwrap();
    assert_eq!(plugins.health(&id("plugin-a")).faults.len(), 1);
    plugins.set_value(&id("plugin-a"), "server", Value::Text("other".into())).unwrap();
    assert!(plugins.health(&id("plugin-a")).faults.is_empty());
}
