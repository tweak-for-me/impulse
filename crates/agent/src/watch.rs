//! Whether the game's process runs, told on each change. WinEvent hooks on windows shown or brought to the front and
//! the match's exit wake the thread. It polls only while another program of the install runs without the match: that
//! one may start with no window, as a game's own server does (V Rising).

use std::{
    cell::RefCell,
    io, mem,
    path::Path,
    ptr,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use model::{FailureKind, Process, Rule};
use windows_sys::Win32::{
    Foundation::{HWND, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::Threading::{CreateEventW, INFINITE, PROCESS_SYNCHRONIZE, SetEvent, WaitForSingleObject},
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        WindowsAndMessaging::{
            CHILDID_SELF, DispatchMessageW, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, GA_ROOT, GetAncestor, GetWindowThreadProcessId,
            MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, OBJID_WINDOW, PM_REMOVE, PeekMessageW, QS_ALLINPUT, TranslateMessage,
            WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
        },
    },
};

use crate::{handle::Handle, process};

/// A scan is due at most this long after the first window of a burst shows.
const SETTLE: Duration = Duration::from_millis(400);
/// Between scans while the install's other programs run.
const NEARBY: Duration = Duration::from_secs(2);

/// The stop event, shared by `Watch` and its thread.
struct Stop(Handle);

// SAFETY: an event handle may be set and waited on from any thread.
unsafe impl Send for Stop {}
// SAFETY: as above; the handle is only read.
unsafe impl Sync for Stop {}

/// Ends the thread on drop, without waiting for it.
pub struct Watch {
    stop: Arc<Stop>,
}

/// The hook callback has no context pointer: the thread's state is found here.
struct State {
    rule: Rule,
    current: Option<u32>,
    pending: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

struct Hook(HWINEVENTHOOK);

impl Hook {
    fn on(event: u32) -> Result<Self> {
        // SAFETY: `shown` has the callback's signature; out of context, it runs on this thread while it pumps messages.
        let hook =
            unsafe { SetWinEventHook(event, event, ptr::null_mut(), Some(shown), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) };
        ensure!(!hook.is_null(), "cannot hook window events: {}", io::Error::last_os_error());
        Ok(Self(hook))
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: a hook set by this thread, removed once.
        unsafe { UnhookWinEvent(self.0) };
    }
}

/// Watches for `rule`'s process: `seen` gets the one found now (or `None`), then each change, until it returns
/// false or the `Watch` drops. Starts a thread of its own.
pub fn watch(rule: Rule, seen: impl FnMut(Option<Process>) -> bool + Send + 'static) -> Result<Watch> {
    // SAFETY: no security attributes and no name.
    let event = unsafe { CreateEventW(ptr::null(), 1, 0, ptr::null()) };
    ensure!(!event.is_null(), "cannot make the watch's stop event: {}", io::Error::last_os_error());
    let stop = Arc::new(Stop(Handle(event)));
    let theirs = stop.clone();
    thread::Builder::new()
        .name("watch".into())
        .spawn(move || {
            if let Err(e) = serve(rule, &theirs, seen) {
                log::warn!("process watch stopped: {e:#}");
            }
        })
        .context("cannot start the watch thread")?;
    Ok(Watch { stop })
}

impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: a live event handle, kept open by this `Arc`.
        unsafe { SetEvent(self.stop.0.0) };
    }
}

fn serve(rule: Rule, stop: &Stop, mut seen: impl FnMut(Option<Process>) -> bool) -> Result<()> {
    STATE.replace(Some(State { rule: rule.clone(), current: None, pending: false }));
    // A window made visible by a change of its style, as some games do, only tells that it came to the front.
    let _hooks = [Hook::on(EVENT_OBJECT_SHOW)?, Hook::on(EVENT_SYSTEM_FOREGROUND)?];

    let mut told: Option<Option<Process>> = None;
    // Subscribed above, so a window shown during the first scan is not lost.
    let mut due = Some(Instant::now());
    let mut held: Option<Handle> = None;
    loop {
        if due.is_some_and(|at| at <= Instant::now()) {
            due = None;
            let process = match scan(&rule)? {
                Found::Running(handle, process) => {
                    held = Some(handle);
                    Some(process)
                }
                Found::Absent { nearby } => {
                    held = None;
                    due = nearby.then(|| Instant::now() + NEARBY);
                    None
                }
                // Told nothing yet: the next scan says whether another one runs.
                Found::Vanished => {
                    (held, due) = (None, Some(Instant::now() + SETTLE));
                    continue;
                }
            };
            STATE.with_borrow_mut(|state| state.as_mut().expect("set above").current = process.as_ref().map(|process| process.pid));
            if told.as_ref() != Some(&process) {
                told = Some(process.clone());
                if !seen(process) {
                    return Ok(());
                }
            }
        }
        match wait(stop, held.as_ref(), due)? {
            Woken::Stopped => return Ok(()),
            Woken::Exited => due = Some(Instant::now()),
            Woken::Messages => {
                pump();
                if STATE.with_borrow_mut(|state| mem::take(&mut state.as_mut().expect("set above").pending)) {
                    let soon = Instant::now() + SETTLE;
                    due = Some(due.map_or(soon, |at| at.min(soon)));
                }
            }
            Woken::Due => {}
        }
    }
}

enum Woken {
    Stopped,
    /// The match exited.
    Exited,
    Messages,
    Due,
}

/// Waits for the stop event, the exit of `held`, this thread's messages or the time `due`.
fn wait(stop: &Stop, held: Option<&Handle>, due: Option<Instant>) -> Result<Woken> {
    let handles = [stop.0.0, held.map_or(ptr::null_mut(), |handle| handle.0)];
    let count = if held.is_some() { 2 } else { 1 };
    let timeout = due.map_or(INFINITE, |at| {
        u32::try_from(at.saturating_duration_since(Instant::now()).as_millis().saturating_add(1)).unwrap_or(INFINITE - 1)
    });
    // SAFETY: `handles` holds `count` live handles: the stop event and the match's process, both borrowed for the call.
    let woken = unsafe { MsgWaitForMultipleObjectsEx(count, handles.as_ptr(), timeout, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
    Ok(match woken {
        WAIT_OBJECT_0 => Woken::Stopped,
        woken if woken == WAIT_OBJECT_0 + count => Woken::Messages,
        woken if woken == WAIT_OBJECT_0 + 1 => Woken::Exited,
        WAIT_TIMEOUT => Woken::Due,
        _ => bail!("cannot wait for windows or the process: {}", io::Error::last_os_error()),
    })
}

enum Found {
    /// The match, and a handle to wait for its exit.
    Running(Handle, Process),
    /// `nearby`: another program of the install runs.
    Absent { nearby: bool },
    /// The match exited between the list and its open.
    Vanished,
}

/// The process the rule names; age is not asked, the run waits for that itself. A match whose exit cannot be waited
/// for (an elevated or protected game) is an error: the watch cannot follow it, and Attach finds out on press.
fn scan(rule: &Rule) -> Result<Found> {
    let running = process::running()?;
    let nearby = running.iter().any(|other| rule.holds(&other.process.path));
    let Some(found) = process::named(running, rule) else { return Ok(Found::Absent { nearby }) };
    let handle = match process::open(&found.process, PROCESS_SYNCHRONIZE) {
        Ok(handle) => handle,
        Err(e) if process::marked(&e, FailureKind::Protected) => return Err(e),
        Err(_) => return Ok(Found::Vanished),
    };
    // SAFETY: a live process handle.
    let exited = unsafe { WaitForSingleObject(handle.0, 0) } == WAIT_OBJECT_0;
    Ok(if exited { Found::Vanished } else { Found::Running(handle, found.process) })
}

fn pump() {
    let mut message = MSG::default();
    // SAFETY: `message` outlives the call; no window filter.
    while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
        // SAFETY: `message` was filled by `PeekMessageW`.
        unsafe { TranslateMessage(&message) };
        // SAFETY: as above; this dispatches the hook callbacks.
        unsafe { DispatchMessageW(&message) };
    }
}

/// Marks a scan pending when a top-level window of another matching process shows or comes to the front, or of any
/// program of the install while there is no match. Cheap: no scan here.
unsafe extern "system" fn shown(_hook: HWINEVENTHOOK, _event: u32, window: HWND, object: i32, child: i32, _thread: u32, _time: u32) {
    if object != OBJID_WINDOW || child != CHILDID_SELF as i32 {
        return;
    }
    // SAFETY: any window handle may be asked, even one destroyed since the event.
    if unsafe { GetAncestor(window, GA_ROOT) } != window {
        return;
    }
    let mut pid = 0;
    // SAFETY: `pid` outlives the call.
    if unsafe { GetWindowThreadProcessId(window, &mut pid) } == 0 {
        return;
    }
    STATE.with_borrow_mut(|state| {
        let Some(state) = state.as_mut().filter(|state| !state.pending && state.current != Some(pid)) else {
            return;
        };
        let named = |path: &Path| state.rule.matches(path) || (state.current.is_none() && state.rule.holds(path));
        state.pending = process::of(pid).is_some_and(|process| named(&process.path));
    });
}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        path::PathBuf,
        process::{Command, Stdio},
        sync::mpsc::{self, RecvTimeoutError},
    };

    use model::{Pick, Target};
    use windows_sys::Win32::UI::{Accessibility::NotifyWinEvent, WindowsAndMessaging::CreateWindowExW};

    use super::*;

    const WITHIN: Duration = Duration::from_secs(5);

    /// An age no ping reaches in the test: the watch must ignore it.
    fn rule(image: &str) -> Rule {
        let target = Target { image: Some(image.into()), minimum_age: Duration::from_secs(8), pick: Pick::Biggest, arguments: None };
        Rule { target, location: PathBuf::from(r"C:\Windows\System32"), alternates: Vec::new(), except: Vec::new() }
    }

    /// A throwaway `ping`, never a game.
    #[test]
    fn a_running_process_is_seen_at_once_and_its_exit_told() {
        let mut ping = Command::new(r"C:\Windows\System32\PING.EXE").args(["-n", "30", "127.0.0.1"]).stdout(Stdio::null()).spawn().unwrap();
        let target = crate::of(ping.id()).unwrap();
        let (tx, rx) = mpsc::channel();
        let _watch = watch(rule("PING.EXE"), move |process| tx.send(process).is_ok()).unwrap();
        assert_eq!(rx.recv_timeout(WITHIN).unwrap(), Some(target), "younger than minimum_age, still seen");
        ping.kill().unwrap();
        assert_eq!(rx.recv_timeout(WITHIN).unwrap(), None);
        ping.wait().unwrap();
    }

    /// Told as in front without being so: nothing takes the user's focus.
    #[test]
    #[ignore = "the program the next test watches"]
    fn a_window_that_only_comes_to_the_front() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a system class and no parent, menu or data; the window is this process's and dies with it.
        unsafe {
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                ptr::null(),
                0,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            );
            assert!(!window.is_null());
            NotifyWinEvent(EVENT_SYSTEM_FOREGROUND, window, OBJID_WINDOW, CHILDID_SELF as i32);
        }
        thread::sleep(WITHIN);
    }

    #[test]
    fn a_program_whose_window_is_never_told_shown_is_seen_in_front() {
        let own = env::current_exe().unwrap();
        // A copy: this process must not match the rule.
        let name = format!("watched-{}.exe", std::process::id());
        let copy = own.with_file_name(&name);
        fs::copy(&own, &copy).unwrap();
        let (tx, rx) = mpsc::channel();
        let _watch = watch(rule(&name), move |process| tx.send(process).is_ok()).unwrap();
        let before = rx.recv_timeout(WITHIN);
        let mut game = Command::new(&copy)
            .args(["--ignored", "--exact", "watch::tests::a_window_that_only_comes_to_the_front"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let seen = rx.recv_timeout(WITHIN);
        game.kill().unwrap();
        game.wait().unwrap();
        fs::remove_file(&copy).unwrap();
        assert_eq!(before.unwrap(), None);
        assert_eq!(seen.unwrap().unwrap().pid, game.id());
    }

    #[test]
    #[ignore = "a program the next test runs"]
    fn a_program_with_no_window() {
        thread::sleep(WITHIN * 2);
    }

    #[test]
    fn a_program_with_no_window_is_seen_while_another_of_its_install_runs() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let start = |name: &str| {
            let exe = dir.join(name);
            fs::copy(env::current_exe().unwrap(), &exe).unwrap();
            Command::new(exe)
                .args(["--ignored", "--exact", "watch::tests::a_program_with_no_window"])
                .stdout(Stdio::null())
                .spawn()
                .unwrap()
        };
        let mut client = start("client.exe");
        let (tx, rx) = mpsc::channel();
        let watching = watch(Rule { location: dir.to_owned(), ..rule("server.exe") }, move |process| tx.send(process).is_ok()).unwrap();
        let before = rx.recv_timeout(WITHIN);
        let mut server = start("server.exe");
        let seen = rx.recv_timeout(WITHIN);
        for program in [&mut client, &mut server] {
            program.kill().unwrap();
            program.wait().unwrap();
        }
        let gone = rx.recv_timeout(WITHIN);
        drop(watching);
        assert_eq!(before.unwrap(), None);
        assert_eq!(seen.unwrap().unwrap().pid, server.id());
        assert_eq!(gone.unwrap(), None);
    }

    #[test]
    fn nothing_matching_is_told_once_and_dropping_the_watch_ends_the_thread() {
        let (tx, rx) = mpsc::channel();
        let watching = watch(rule("no-such-impulse-proc-xyz.exe"), move |process| tx.send(process).is_ok()).unwrap();
        assert_eq!(rx.recv_timeout(WITHIN).unwrap(), None);
        drop(watching);
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Err(RecvTimeoutError::Disconnected));
    }
}
