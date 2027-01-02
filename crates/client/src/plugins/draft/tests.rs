use std::time::Duration;

use model::{
    Mistake, Refusal, Value, Wrong,
    extensions::{Level, Slot, Told},
    market::{Access, Grant},
};
use tempfile::TempDir;

use super::*;
use crate::plugins::{
    file_name,
    tests::host::{self, Fake, approval, id, part},
};

static WATCHING: AtomicBool = AtomicBool::new(false);

struct Watching {
    dir: TempDir,
    host: Arc<Fake>,
    plugins: Arc<Plugins>,
    draft: Draft,
}

impl Watching {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let original = Approval {
            access: Access {
                hosts: vec!["a.test".into(), "b.test".into()],
                links: vec!["c.test".into()],
                permissions: vec!["games".into()],
            },
            parts: vec![part(Slot::Panel, "one")],
            digest: "first".into(),
            ..approval("plugin-demo", "1.0.0")
        };
        let host = Arc::<Fake>::default();
        host.picks.lock().insert(file_name(dir.path()), original.clone());
        let plugins = Arc::new(Plugins::new(host.clone(), Arc::default(), &crate::storage::temp_paths()));
        let draft = plugins.install_draft(dir.path().to_owned(), original).unwrap();
        Self { dir, host, plugins, draft }
    }

    fn save(&self, edit: impl FnOnce(&mut Approval)) {
        edit(self.host.picks.lock().get_mut(&file_name(self.dir.path())).unwrap());
    }

    fn save_as(&self, digest: &str) {
        self.save(|pick| pick.digest = digest.into());
    }

    fn reload(&mut self) -> Reload {
        self.plugins.reload_draft(&mut self.draft, &WATCHING)
    }

    fn during_inspect(&self, action: impl FnOnce(&Plugins) + Send + 'static) {
        let plugins = self.plugins.clone();
        *self.host.during_inspect.lock() = Some(Box::new(move || action(&plugins)));
    }

    fn commits(&self) -> Vec<String> {
        self.host.commits.lock().clone()
    }

    fn watched(&self) -> Watched {
        self.plugins.watched().unwrap()
    }

    fn told(&self, told: Told) {
        self.host.running.lock()[&id("plugin-demo")].tell(told);
    }

    fn log(&self) -> Vec<String> {
        self.watched().log.iter().map(|line| line.text.clone()).collect()
    }
}

#[test]
fn the_market_tracks_the_first_watched_install_and_each_loaded_save() {
    let mut w = Watching::new();
    let id = &id("plugin-demo");
    assert_eq!(w.plugins.refresh().row(id).unwrap().plugin.version, "1.0.0");
    w.save(|a| {
        a.version = "1.1.0".into();
        a.digest = "second".into();
        a.parts = vec![part(Slot::Tables, "finder")];
    });
    let folder = w.dir.path().to_owned();
    let next = w.plugins.inspect(&folder).unwrap();
    w.draft = w.plugins.install_draft(folder, next).unwrap();
    let overview = w.plugins.overview().unwrap();
    assert_eq!(overview.row(id).unwrap().plugin.parts, w.draft.original.parts);
    w.save(|a| {
        a.version = "1.2.0".into();
        a.digest = "third".into();
    });
    assert_eq!(w.reload(), Reload::Installed);
    assert_eq!(w.plugins.overview().unwrap().row(id).unwrap().plugin.version, "1.2.0");
}

#[test]
fn a_fault_after_admission_does_not_strand_a_committed_save() {
    let mut w = Watching::new();
    w.save_as("next");
    w.host.fault_at_commit.store(true, Ordering::Relaxed);
    assert_eq!(w.reload(), Reload::Installed);
    assert_eq!(w.draft.digest, "next");
    assert!(w.draft.live() && w.watched().ended.is_none());
}

#[test]
fn a_save_advances_only_the_digest_and_running_generation() {
    let mut w = Watching::new();
    let first = w.draft.expected.clone();
    assert_eq!(w.reload(), Reload::Unchanged);
    for digest in ["second", "first"] {
        w.save(|pick| {
            pick.digest = digest.into();
            pick.access.hosts.reverse();
            pick.parts[0].title = "Renamed".into();
            pick.version = "1.1.0".into();
        });
        assert_eq!(w.reload(), Reload::Installed);
        assert_eq!(w.draft.original.parts[0].title, "one");
    }
    assert!(!first.live() && w.draft.live());
    assert_eq!(w.commits(), ["first", "second", "first"]);
    let seen = w.watched();
    assert_eq!((seen.version.as_str(), seen.digest.as_str(), seen.count, seen.reloads.len()), ("1.1.0", "first", 2, 3));
}

#[test]
fn a_changed_identity_or_authority_requires_fresh_review_even_when_it_asks_for_less() {
    let changes: [fn(&mut Approval); 8] = [
        |a| a.id = id("plugin-other"),
        |a| a.parts[0] = part(Slot::Home, "one"),
        |a| a.parts[0].id = "other".into(),
        |a| a.parts.clear(),
        |a| a.access.hosts.truncate(1),
        |a| a.access.permissions.push("sheet".into()),
        |a| a.access.hosts[0] = a.access.links[0].clone(),
        |a| a.access.links.push("d.test".into()),
    ];
    for change in changes {
        let mut w = Watching::new();
        w.save_as("other");
        w.save(change);
        assert_eq!(w.reload(), Reload::Review);
        assert_eq!(w.commits(), ["first"]);
        assert!(w.draft.live(), "the approved one runs on");
        assert!(matches!(w.watched().ended, Some((_, Ended::Asks { .. }))));
    }
}

#[test]
fn the_end_of_a_watch_says_what_the_save_asked_for() {
    let mut w = Watching::new();
    w.save(|pick| {
        pick.digest = "other".into();
        pick.access.hosts = vec!["a.test".into(), "x.test".into()];
        pick.parts.push(part(Slot::Dock, "friends"));
    });
    assert_eq!(w.reload(), Reload::Review);
    let Some((_, Ended::Asks { access, parts })) = w.watched().ended else { panic!() };
    assert_eq!((access.new, access.gone), (vec![Grant::Host("x.test".into())], vec![Grant::Host("b.test".into())]));
    assert_eq!(parts.new, [part(Slot::Dock, "friends")]);
    assert_eq!(w.log()[1..], ["access changed: + hosts x.test, - hosts b.test", "parts changed: + dock/friends", "watching stopped"]);
}

#[test]
fn a_save_that_does_not_load_or_changes_meanwhile_leaves_the_running_copy_alone() {
    let mut w = Watching::new();
    let good = w.host.picks.lock().remove(&file_name(w.dir.path())).unwrap();
    assert_eq!(w.reload(), Reload::Failed);
    assert!(matches!(w.watched().failed.unwrap().problem, Problem::Refused(_)));
    w.host.picks.lock().insert(file_name(w.dir.path()), Approval { digest: "second".into(), ..good });
    let (host, key) = (w.host.clone(), file_name(w.dir.path()));
    w.during_inspect(move |_| host.picks.lock().get_mut(&key).unwrap().digest = "third".into());
    assert_eq!(w.reload(), Reload::Failed);
    assert_eq!(w.commits(), ["first"]);
    assert!(w.draft.live() && w.watched().ended.is_none());
    assert_eq!(w.reload(), Reload::Installed);
    assert_eq!(w.commits(), ["first", "third"]);
    assert!(w.watched().failed.is_none());
}

#[test]
fn going_back_to_the_save_that_runs_clears_the_one_that_did_not_load() {
    let mut w = Watching::new();
    let good = w.host.picks.lock().remove(&file_name(w.dir.path())).unwrap();
    assert_eq!(w.reload(), Reload::Failed);
    w.host.picks.lock().insert(file_name(w.dir.path()), good);
    assert_eq!(w.reload(), Reload::Unchanged);
    assert!(w.watched().failed.is_none());
}

#[test]
fn a_manual_install_invalidates_the_watch_even_if_the_bytes_are_identical() {
    let mut w = Watching::new();
    let (path, approved) = (w.dir.path().to_owned(), w.draft.original.clone());
    w.during_inspect(move |plugins| plugins.install(&path, &approved).unwrap());
    assert_eq!(w.reload(), Reload::Stopped);
    assert!(!w.draft.live());
    assert_eq!(w.commits(), ["first", "first"]);
    assert!(matches!(w.watched().ended, Some((_, Ended::Replaced))));
}

#[test]
fn a_folder_edited_after_it_was_read_cannot_be_installed_as_read() {
    let w = Watching::new();
    w.save_as("changed");
    assert!(w.plugins.install_draft(w.dir.path().to_owned(), w.draft.original).is_err());
    assert_eq!(*w.host.commits.lock(), ["first"]);
    assert!(w.draft.expected.live());
}

#[test]
fn a_manual_change_or_fault_during_inspection_wins_over_the_save() {
    let changes: [fn(&Plugins, &SourceId); 4] = [
        |p, id| p.set_enabled(id, false).unwrap(),
        |p, id| p.remove(id, false).unwrap(),
        |p, id| p.set_value(id, "level", Value::Switch(true)).unwrap(),
        |p, id| p.running(id).unwrap().stop(),
    ];
    for change in changes {
        let mut w = Watching::new();
        w.save_as("second");
        w.during_inspect(move |plugins| change(plugins, &id("plugin-demo")));
        for _ in 0..2 {
            assert_eq!(w.reload(), Reload::Stopped);
        }
        assert_eq!(w.commits(), ["first"]);
    }
}

#[test]
fn a_change_elsewhere_ends_the_watch_without_waiting_for_a_save() {
    let w = Watching::new();
    w.plugins.set_enabled(&id("plugin-other"), true).unwrap_err();
    assert!(w.watched().ended.is_none(), "another plugin is none of its business");
    w.plugins.set_enabled(&id("plugin-demo"), false).unwrap();
    assert!(matches!(w.watched().ended, Some((_, Ended::Replaced))));
}

#[test]
fn safe_mode_and_an_explicit_stop_cannot_install_a_save() {
    let mut w = Watching::new();
    w.save_as("second");
    let stopped = Arc::new(AtomicBool::new(false));
    let flag = stopped.clone();
    w.during_inspect(move |_| flag.store(true, Ordering::Release));
    assert_eq!(w.plugins.reload_draft(&mut w.draft, &stopped), Reload::Stopped);
    let safe = Plugins::new(w.host.clone(), Arc::default(), &crate::storage::temp_paths());
    assert!(safe.boot(true).is_none());
    let pick = w.host.picks.lock()[&file_name(w.dir.path())].clone();
    assert!(safe.install_draft(w.dir.path().to_owned(), pick).is_err());
    assert_eq!(safe.reload_draft(&mut w.draft, &WATCHING), Reload::Stopped);
    assert_eq!(w.commits(), ["first"]);
}

#[test]
fn the_log_has_the_plugins_words_its_calls_and_its_exception_until_the_next_save() {
    let mut w = Watching::new();
    let thrown = Mistake {
        file: "main.js".into(),
        at: Some((3, 7)),
        what: Wrong::Said("x is not defined".into()),
        around: Vec::new(),
        stack: Vec::new(),
    };
    w.told(Told::Said(Level::Warn, "odd\u{202e}\n".into()));
    for took in [9, 30, 12] {
        w.told(Told::Ran { part: "one".into(), drawn: Some((Duration::from_millis(took), Duration::from_millis(100))) });
    }
    w.told(Told::Ran { part: "maps".into(), drawn: None });
    w.told(Told::Fault { part: "one".into(), mistake: thrown.clone() });
    assert_eq!(w.log()[1..], ["odd", "one: 9 ms", "one: 30 ms", "one: 12 ms", "main.js:3:7: one: x is not defined"]);
    let seen = w.watched();
    assert_eq!(seen.slowest.unwrap().took, Duration::from_millis(30));
    assert_eq!(seen.fault, Some(thrown));
    w.save_as("second");
    assert_eq!(w.reload(), Reload::Installed);
    let seen = w.watched();
    assert!(seen.slowest.is_none() && seen.fault.is_none());
    w.plugins.clear_watched_log();
    assert!(w.log().is_empty());
}

#[test]
fn what_an_older_version_still_says_is_not_the_drafts() {
    let mut w = Watching::new();
    let old = w.draft.expected.clone();
    w.save_as("second");
    w.reload();
    let lines = w.log().len();
    old.tell(Told::Said(Level::Info, "late".into()));
    assert_eq!(w.log().len(), lines);
}

#[test]
fn the_log_is_a_ring() {
    let w = Watching::new();
    for line in 0..600 {
        w.told(Told::Said(Level::Info, line.to_string()));
    }
    let log = w.log();
    assert_eq!((log.len(), log[0].as_str(), log[499].as_str()), (500, "100", "599"));
}

#[test]
fn a_watch_the_user_ends_stays_to_be_read_until_it_is_closed() {
    let w = Watching::new();
    w.plugins.close_watched();
    assert!(w.plugins.watched().is_some(), "it is still watched");
    w.plugins.stop_watching();
    assert!(matches!(w.watched().ended, Some((_, Ended::ByUser))));
    assert!(w.draft.live(), "the plugin runs on");
    w.plugins.close_watched();
    assert!(w.plugins.watched().is_none());
}

#[test]
fn an_installed_copy_becomes_a_draft_only_in_a_new_folder() {
    let w = Watching::new();
    let plugin = host::plugin("plugin-demo");
    let plugin = Installed { folder: w.dir.path().join("files"), ..plugin };
    fs::create_dir_all(plugin.folder.join("textures")).unwrap();
    fs::write(plugin.folder.join("textures/a.png"), "png").unwrap();
    let to = w.dir.path().join("mine");
    w.plugins.copy_to_draft(&plugin, &to).unwrap();
    assert_eq!(fs::read(to.join("textures/a.png")).unwrap(), b"png");
    assert!(w.plugins.copy_to_draft(&plugin, &to).is_err(), "nothing of the user's is overwritten");
}

#[test]
fn a_refusal_counts_its_mistakes_in_the_log() {
    let w = Watching::new();
    let wrong =
        || Mistake { file: "manifest.json".into(), at: None, what: Wrong::Said("no".into()), around: Vec::new(), stack: Vec::new() };
    let refusal = Refusal { failure: Box::new(Failure::new(FailureKind::Refused)), mistakes: vec![wrong(), wrong()] };
    w.plugins.note(|draft| draft.not_loaded(Problem::Refused(refusal)));
    assert_eq!(w.log().last().unwrap(), "not loaded: 2 mistakes");
}
