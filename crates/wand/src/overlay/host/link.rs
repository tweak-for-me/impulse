//! The link to each game's DLL: its dial-in answered, its frames read, what the canvases have for it sent.

use std::{cell::RefCell, ffi::c_void, io, mem};

use windows_sys::Win32::{
    Foundation::{ERROR_INVALID_WINDOW_HANDLE, GetLastError, HWND, LPARAM},
    System::{DataExchange::COPYDATASTRUCT, Threading::GetCurrentProcessId},
    UI::WindowsAndMessaging::{
        GetWindowThreadProcessId, PostMessageA, SMTO_ABORTIFHUNG, SendMessageTimeoutA, SetTimer, WM_APP, WM_COPYDATA,
    },
};

use super::{
    STATE, retire_if_gone,
    window::{rest, wake},
};
use crate::overlay::wire;

const IPC: u32 = WM_APP + 0x200;
pub(super) const CONNECT: u32 = IPC + 1;
const CONNECT_ACK: u32 = IPC + 2;
pub(super) const CLOSE: u32 = IPC + 3;
/// Timer id for retrying transient CONNECT_ACK failures (never collides with u32 game pids).
pub(super) const RETRY_CONNECT_TIMER: usize = usize::MAX;
const CONNECT_RETRY_MS: u32 = 50;
const CONNECT_RETRY_MAX: u8 = 20;
/// The DLL drops its frames about 50 ms after it reports a new size; a timed-out send is tried again as late.
const RESEND_MS: u32 = 250;
const SEND_WITHIN_MS: u32 = 200;

thread_local! {
    static CONNECT_RETRIES: RefCell<Vec<(isize, u32, u8)>> = const { RefCell::new(Vec::new()) };
}

/// Every dial is answered at once: one left unanswered stays connecting for good, even to a later host. A resting
/// host sends it back to retrying; frames go only to a canvas `bind` made.
pub(super) fn connect(window: HWND, client: isize) {
    if STATE.lock().dormant {
        return say_goodbye(client);
    }
    let Some(pid) = window_pid(client) else { return };
    retire_if_gone(pid);
    try_ack(window, client, pid, CONNECT_RETRY_MAX);
}

fn try_ack(window: HWND, client: isize, pid: u32, remaining: u8) {
    if window_pid(client) != Some(pid) {
        return;
    }
    if STATE.lock().dormant {
        return say_goodbye(client);
    }
    // SAFETY: a post to the window the DLL gave; our pid as tinyipc wants it.
    if unsafe { PostMessageA(client as HWND, CONNECT_ACK, GetCurrentProcessId() as usize, 0) } != 0 {
        // Resting starts on this thread too: it cannot have begun since the check above.
        let process = agent::of(pid);
        STATE.lock().linked(pid, process, client);
        log::debug!("overlay: the DLL in process {pid} linked");
        return;
    }
    let err = io::Error::last_os_error();
    if err.raw_os_error() == Some(ERROR_INVALID_WINDOW_HANDLE as i32) || remaining == 0 {
        return log::warn!("overlay: the DLL in process {pid} cannot be answered: {err}");
    }
    CONNECT_RETRIES.with(|retries| retries.borrow_mut().push((client, pid, remaining - 1)));
    // SAFETY: our own window; retry timer uses sentinel id `RETRY_CONNECT_TIMER`.
    unsafe { SetTimer(window, RETRY_CONNECT_TIMER, CONNECT_RETRY_MS, None) };
}

pub(super) fn retry_connects(window: HWND) {
    let pending = CONNECT_RETRIES.with(|retries| mem::take(&mut *retries.borrow_mut()));
    for (client, pid, remaining) in pending {
        try_ack(window, client, pid, remaining);
    }
}

fn window_pid(window: isize) -> Option<u32> {
    let mut pid = 0;
    // SAFETY: a query on a window handle; 0 means invalid.
    (unsafe { GetWindowThreadProcessId(window as HWND, &mut pid) } != 0).then_some(pid)
}

pub(super) fn say_goodbye(client: isize) {
    // SAFETY: a post to the DLL's window; our pid as tinyipc wants it.
    unsafe { PostMessageA(client as HWND, CLOSE, GetCurrentProcessId() as usize, 0) };
}

/// The DLL left (unloaded, or its game closes): the canvas there ends.
pub(super) fn closed(window: HWND, pid: u32) {
    let mut state = STATE.lock();
    if state.clients.contains_key(&pid) {
        state.forget(pid);
        drop(state);
        log::debug!("overlay: the DLL in process {pid} closed the link");
        retire_if_gone(pid);
        rest(window);
    }
}

pub(super) fn received(window: HWND, pid: u32, frame: &[u8]) {
    let Some((id, body)) = wire::unpack(frame) else { return };
    let mut state = STATE.lock();
    let Some(got) = state.received(pid, id, body) else { return };
    if got.resend {
        later(window as isize, pid);
    }
    if got.wake {
        wake(&mut state);
    }
}

fn later(window: isize, pid: u32) {
    // SAFETY: our own window; the timer's id is the game's pid, never 0.
    unsafe { SetTimer(window as HWND, pid as usize, RESEND_MS, None) };
}

/// Sends what each game's canvas has waiting, outside the lock: a hung game must not hold a `Layers` call.
pub(super) fn flush() {
    let (window, mut outbox) = {
        let mut state = STATE.lock();
        let mut outbox = mem::take(&mut state.outbox);
        state.pending(&mut outbox);
        (state.window, outbox)
    };
    let mut gone = None;
    for (pid, client, frame) in outbox.drain(..) {
        if gone == Some(client) {
            continue;
        }
        match deliver(client, &frame) {
            Delivery::Done => {}
            Delivery::Late => {
                STATE.lock().mark_unsure(pid, client);
                later(window, pid);
            }
            Delivery::Gone => {
                gone = Some(client);
                let mut state = STATE.lock();
                // Only this link: the pid may have a new process and link by now.
                if state.clients.get(&pid).is_some_and(|link| link.window() == client) {
                    state.forget(pid);
                }
                drop(state);
                log::debug!("overlay: the DLL in process {pid} is gone");
                retire_if_gone(pid);
            }
        }
    }
    STATE.lock().outbox = outbox;
    rest(window as HWND);
}

enum Delivery {
    Done,
    /// The game did not answer in time: the message may be lost.
    Late,
    Gone,
}

fn deliver(window: isize, frame: &[u8]) -> Delivery {
    // SAFETY: a query of our own pid.
    let ours = unsafe { GetCurrentProcessId() };
    let data = COPYDATASTRUCT { dwData: ours as usize, cbData: frame.len() as u32, lpData: frame.as_ptr() as *mut c_void };
    let mut answer = 0;
    // SAFETY: `data` and `frame` outlive the call; a hung game times out.
    let sent = unsafe {
        SendMessageTimeoutA(window as HWND, WM_COPYDATA, 0, &data as *const _ as LPARAM, SMTO_ABORTIFHUNG, SEND_WITHIN_MS, &mut answer)
    };
    match sent {
        // SAFETY: read right after the failed call, on this thread.
        0 if unsafe { GetLastError() } == ERROR_INVALID_WINDOW_HANDLE => Delivery::Gone,
        0 => Delivery::Late,
        _ => Delivery::Done,
    }
}
