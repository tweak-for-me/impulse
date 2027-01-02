//! The application log. Slices write through the `log` macros; this keeps the
//! records in memory for the log view, appends them to a file and mirrors them to stderr.
//! Never log tokens, auth codes, request headers or bodies.

mod clock;
mod file;

use std::{
    collections::VecDeque,
    io::{self, Write},
    panic,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use chrono::{DateTime, FixedOffset, Utc};
pub use clock::local;
use futures::channel::mpsc::{self, Receiver, Sender};
pub use log::Level;
use log::{LevelFilter, Log, Metadata};
use parking_lot::Mutex;
use windows_registry::{Key, LOCAL_MACHINE};

pub const CAPACITY: usize = 5000;
const FILE_LIMIT: u64 = 2 << 20;
const APP: &str = "impulse";
/// Windows Security Center's list; Windows Server has none.
const ANTIVIRUS: &str = r"SOFTWARE\Microsoft\Security Center\Provider\Av";
/// A family gpui-component resolves once per start to learn the fallback's face: a probe, not a missing font.
const FONT_PROBE: &str = "gpui-kit-font-that-is-not-installed";
/// The workspace's crates: their records are kept from Debug up, the others' from Warn.
const OURS: [&str; 32] = [
    APP,
    "agent",
    "capture",
    "checks",
    "client",
    "disk",
    "drive",
    "fetch",
    "firewall",
    "foreground",
    "gamepad",
    "hidden",
    "i18n",
    "journal",
    "keyhook",
    "launchers",
    "logo",
    "model",
    "overlay",
    "pe",
    "plugins",
    "remote",
    "sdk",
    "shaders",
    "shell",
    "sound",
    "tables",
    "tray",
    "updater",
    "video",
    "wand",
    "wiki",
];

pub struct Record {
    /// Grows by one per record; unique within a run.
    pub seq: u64,
    pub time: DateTime<FixedOffset>,
    pub level: Level,
    /// The module that logged; the app's own without its crate name.
    pub source: String,
    pub message: String,
}

impl Record {
    pub fn line(&self) -> String {
        format!("{} {:<5} {} - {}", self.time.format("%Y-%m-%d %H:%M:%S%.3f"), self.level, self.source, self.message)
    }
}

struct Journal {
    dir: PathBuf,
    state: Mutex<State>,
}

struct State {
    records: VecDeque<Arc<Record>>,
    next_seq: u64,
    file: Option<file::Sink>,
    listener: Option<Sender<()>>,
}

static JOURNAL: OnceLock<Journal> = OnceLock::new();
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Installs the logger and the panic hook. Call once, before anything logs.
pub fn init(data_dir: &Path) {
    let dir = data_dir.join("logs");
    let file = file::Sink::open(&dir, FILE_LIMIT).inspect_err(|e| mirror(&format!("log file unavailable: {e}"))).ok();
    let journal = JOURNAL.get_or_init(|| Journal {
        dir,
        state: Mutex::new(State { records: VecDeque::with_capacity(CAPACITY), next_seq: 0, file, listener: None }),
    });
    if log::set_logger(journal).is_ok() {
        log::set_max_level(LevelFilter::Debug);
    }
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        log::error!(target: "impulse::panic", "{info}");
        previous(info);
    }));
    log::info!(
        target: APP,
        "Impulse {} ({}) on Windows {}, antivirus: {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        windows_build(),
        antivirus(LOCAL_MACHINE, ANTIVIRUS)
    );
}

/// Buffered records with `seq >= from`, oldest first.
pub fn since(from: u64) -> Vec<Arc<Record>> {
    let Some(journal) = JOURNAL.get() else {
        return Vec::new();
    };
    let state = journal.state.lock();
    let skip = state.records.partition_point(|record| record.seq < from);
    state.records.iter().skip(skip).cloned().collect()
}

/// Pings when records arrived since the last ping was taken. A new subscriber replaces the previous one.
pub fn subscribe() -> Receiver<()> {
    // One slot coalesces a burst into a single wake-up.
    let (sender, receiver) = mpsc::channel(1);
    if let Some(journal) = JOURNAL.get() {
        journal.state.lock().listener = Some(sender);
    }
    receiver
}

/// Call when the last window closes: GPUI logs invalid-handle errors while it tears
/// the window down, and they would end every log with false alarms.
pub fn closing() {
    // The flag first: another thread may already be logging the teardown.
    CLOSING.store(true, Ordering::Relaxed);
    log::info!("closing");
}

/// Empties the log files. The writer's lock is held, so no line lands in the middle.
pub fn clear() -> io::Result<()> {
    let Some(journal) = JOURNAL.get() else { return Ok(()) };
    let mut state = journal.state.lock();
    // No writer when the file could not be opened or a write failed: the files still go.
    state.file.as_mut().map_or_else(|| file::clear(&journal.dir), file::Sink::clear)
}

pub fn dir() -> Option<&'static Path> {
    JOURNAL.get().map(|journal| journal.dir.as_path())
}

impl Log for Journal {
    // Dependencies are chatty below Warn.
    fn enabled(&self, metadata: &Metadata) -> bool {
        let ours = OURS.contains(&crate_of(metadata.target()));
        if !ours && CLOSING.load(Ordering::Relaxed) {
            return false;
        }
        metadata.level() <= if ours { Level::Debug } else { Level::Warn }
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        // Some dependencies log with an empty target; their file still says who it was.
        let located;
        let target = match record.target() {
            "" => {
                located = location(record);
                located.as_str()
            }
            target => target,
        };
        let source = match target.strip_prefix(APP) {
            Some("") => "app",
            Some(module) if module.starts_with("::") => &module[2..],
            _ => target,
        };
        // Formatted before the lock: a `Display` impl may log too.
        let message = scrub(&record.args().to_string());
        if probe(target, &message) {
            return;
        }
        let time = local(Utc::now());
        let mut state = self.state.lock();
        let record = Arc::new(Record { seq: state.next_seq, time, level: record.level(), source: source.to_owned(), message });
        state.next_seq += 1;
        let line = record.line();
        if let Some(file) = &mut state.file
            && let Err(e) = file.write(&line)
        {
            mirror(&format!("log file write failed: {e}"));
            state.file = None;
        }
        if state.records.len() == CAPACITY {
            state.records.pop_front();
        }
        state.records.push_back(record);
        // A full slot means a ping is already pending.
        if let Some(listener) = &mut state.listener
            && listener.try_send(()).is_err_and(|e| e.is_disconnected())
        {
            state.listener = None;
        }
        drop(state);
        mirror(&line);
    }

    fn flush(&self) {}
}

fn probe(target: &str, message: &str) -> bool {
    target == "gpui::text_system" && message.contains(FONT_PROBE)
}

fn crate_of(target: &str) -> &str {
    target.split("::").next().unwrap_or_default()
}

// Not `eprintln!`: it panics when stderr is a closed pipe, and a panic here re-enters the logger.
fn mirror(line: &str) {
    let _ = writeln!(io::stderr(), "{line}");
}

// `crate/src/file.rs:line`, without the build machine's directories.
fn location(record: &log::Record) -> String {
    let file = record.file().unwrap_or("?");
    let mut tail: Vec<&str> = file.rsplit(['\\', '/']).take(3).collect();
    tail.reverse();
    format!("{}:{}", tail.join("/"), record.line().unwrap_or(0))
}

// One line per record, and no Windows user name from paths under the profile.
fn scrub(message: &str) -> String {
    static HOME: OnceLock<Option<String>> = OnceLock::new();
    let home = HOME.get_or_init(|| std::env::var("USERPROFILE").ok().filter(|home| !home.is_empty()));
    let line = message.replace(['\r', '\n'], " ");
    match home {
        Some(home) => nameless(&line, home),
        None => line,
    }
}

// A path inside a quoted text has its backslashes doubled, one in a URL has slashes.
fn nameless(line: &str, home: &str) -> String {
    [home, &home.replace('\\', r"\\"), &home.replace('\\', "/")]
        .into_iter()
        .fold(line.to_owned(), |line, home| line.replace(home, "%USERPROFILE%"))
}

fn windows_build() -> String {
    let version = LOCAL_MACHINE.open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let value = |name| version.as_ref().ok().and_then(|key| key.get_string(name).ok()).unwrap_or_else(|| "?".to_owned());
    format!("{} build {}", value("DisplayVersion"), value("CurrentBuild"))
}

/// Some block a game's saves or our requests and tell nobody, so a report needs their names.
fn antivirus(root: &Key, path: &str) -> String {
    let named = |list: Key| {
        let product = |id: String| {
            let product = list.open(id).ok()?;
            let state = match product.get_u32("STATE").map(|state| state & 0xF000) {
                Ok(0x1000) => "on",
                Ok(_) => "off",
                Err(_) => "?",
            };
            Some(format!("{} ({state})", product.get_string("DISPLAYNAME").ok()?))
        };
        Some(list.keys().ok()?.filter_map(product).collect::<Vec<_>>().join(", "))
    };
    root.open(path).ok().and_then(named).filter(|names| !names.is_empty()).unwrap_or_else(|| "unknown".to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn the_antiviruses_are_named_with_their_state() {
        let user = windows_registry::CURRENT_USER;
        let path = format!(r"Software\impulse-journal-test-{}", std::process::id());
        for (id, name, state) in [("{1}", "AVG Antivirus", 0x41000), ("{2}", "Windows Defender", 0x60100)] {
            let product = user.create(format!(r"{path}\{id}")).unwrap();
            product.set_string("DISPLAYNAME", name).unwrap();
            product.set_u32("STATE", state).unwrap();
        }
        user.create(format!(r"{path}\{{3}}")).unwrap().set_string("DISPLAYNAME", "Other").unwrap();
        user.create(format!(r"{path}\{{4}}")).unwrap();
        let named = antivirus(user, &path);
        user.remove_tree(&path).unwrap();
        assert_eq!(named, "AVG Antivirus (on), Windows Defender (off), Other (?)");
        assert_eq!(antivirus(user, &path), "unknown");
    }

    #[test]
    fn every_workspace_crate_is_ours() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for dir in fs::read_dir(root.join("crates")).unwrap() {
            let manifest = fs::read_to_string(dir.unwrap().path().join("Cargo.toml")).unwrap();
            let name = manifest.lines().find_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"')).unwrap();
            assert!(OURS.contains(&name.replace('-', "_").as_str()), "{name} is missing from OURS");
        }
        assert_eq!(crate_of("wand::catalog"), "wand");
    }

    #[test]
    fn a_profile_path_loses_its_user_name_however_it_is_written() {
        for path in [r"C:\Users\ann\AppData", r"C:\\Users\\ann\\AppData", "C:/Users/ann/AppData"] {
            let line = nameless(path, r"C:\Users\ann");
            assert!(line.starts_with("%USERPROFILE%") && line.ends_with("AppData"), "{line}");
        }
    }

    #[test]
    fn only_the_font_probe_is_dropped() {
        let failed = |family: &str| format!("failed to load font Font {{ family: \"{family}\", features: FontFeatures }}");
        assert!(probe("gpui::text_system", &failed(FONT_PROBE)));
        assert!(!probe("gpui::text_system", &failed("Exo 2")));
        assert!(!probe("shell", &failed(FONT_PROBE)));
    }
}
