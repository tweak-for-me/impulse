//! The host's hidden window: its title, its messages and the thread they come on.

use std::{
    io,
    mem::transmute,
    ptr,
    sync::{
        atomic::{AtomicBool, AtomicIsize, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
};

use anyhow::{Context, Result, anyhow};
use futures::channel::mpsc::UnboundedSender;
use model::{CanvasEvent, Failure, FailureKind, Process};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::DataExchange::COPYDATASTRUCT,
    UI::WindowsAndMessaging::{
        CallWindowProcA, ChangeWindowMessageFilterEx, CreateWindowExA, DispatchMessageA, FindWindowExA, GWLP_WNDPROC, GetMessageA,
        KillTimer, MSG, MSGFLT_ALLOW, PostMessageA, SetWindowLongPtrA, SetWindowTextA, TranslateMessage, WM_APP, WM_COPYDATA, WM_TIMER,
        WNDPROC, WS_POPUP,
    },
};

use super::{
    STATE,
    link::{self, CLOSE, CONNECT, RETRY_CONNECT_TIMER},
};
use crate::overlay::{state::State, wire};

/// The DLL finds its host by this title, fixed in Wand's build.
const TITLE: &[u8] = b"x-node-FB3795FA-AE8E-4138-B7D8-621E1DEDB721\0";
const IDLE_TITLE: &[u8] = b"impulse-overlay-host-resting\0";
const CLASS: &[u8] = b"STATIC\0";
// There is something to send.
const WAKE: u32 = WM_APP + 0x300;
// A canvas is asked for: `lparam` holds its `Ask`.
const BIND: u32 = WM_APP + 0x301;

static ORIGINAL: AtomicIsize = AtomicIsize::new(0);
static TITLED_IDLE: AtomicBool = AtomicBool::new(false);

/// `Refused` while another host (Wand's own) holds the title.
pub(super) fn alone(ours: isize) -> Result<()> {
    let mut after = ptr::null_mut();
    loop {
        // SAFETY: a lookup by a static class and title, after a window handle it returned.
        after = unsafe { FindWindowExA(ptr::null_mut(), after, CLASS.as_ptr(), TITLE.as_ptr()) };
        if after.is_null() {
            return Ok(());
        }
        if after as isize != ours {
            return Err(anyhow!("another overlay host runs (Wand's own)").context(Failure::new(FailureKind::Refused)));
        }
    }
}

/// Starts resting: the first `bind` gives it the title the DLL looks for.
pub(super) fn run(ready: &SyncSender<Result<()>>) {
    STATE.lock().dormant = true;
    TITLED_IDLE.store(true, Ordering::Relaxed);
    let window = match create() {
        Ok(window) => window,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    STATE.lock().window = window as isize;
    let _ = ready.send(Ok(()));
    let mut msg = MSG::default();
    // SAFETY: a plain message loop on the window's own thread; `msg` outlives each call.
    unsafe {
        while GetMessageA(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
    }
}

/// A hidden window, subclassed before anything can find it.
fn create() -> Result<HWND> {
    let (title, none) = (IDLE_TITLE.as_ptr(), ptr::null_mut());
    // SAFETY: a system class and a title that are terminated and static; nothing else is passed.
    let window = unsafe { CreateWindowExA(0, CLASS.as_ptr(), title, WS_POPUP, 0, 0, 0, 0, none, none, none, ptr::null()) };
    if window.is_null() {
        return Err(anyhow!("cannot make the overlay host's window: {}", io::Error::last_os_error()));
    }
    // SAFETY: our own window, on its own thread; `proc` is a window procedure.
    let original = unsafe { SetWindowLongPtrA(window, GWLP_WNDPROC, proc as *const () as isize) };
    ORIGINAL.store(original, Ordering::Relaxed);
    // An Impulse run as administrator still hears the DLL in a plain game.
    for message in [CONNECT, CLOSE, WM_COPYDATA] {
        // SAFETY: our own window; the answer is not asked for.
        unsafe { ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, ptr::null_mut()) };
    }
    Ok(window)
}

struct Ask {
    process: Process,
    events: UnboundedSender<CanvasEvent>,
    reply: SyncSender<Result<u64>>,
}

/// A canvas for `process` on the host's thread, which alone sets the title; its serial.
pub(super) fn bind(process: &Process, events: UnboundedSender<CanvasEvent>) -> Result<u64> {
    let window = STATE.lock().window;
    if window == 0 {
        return Err(anyhow!("overlay host not started"));
    }
    let (reply, answer) = sync_channel(1);
    let ask = Box::into_raw(Box::new(Ask { process: process.clone(), events, reply }));
    // SAFETY: `window` is our live host window; `ask` is the message's once it is queued.
    if unsafe { PostMessageA(window as HWND, BIND, 0, ask as LPARAM) } == 0 {
        // SAFETY: it was not queued, so it is still ours.
        drop(unsafe { Box::from_raw(ask) });
        return Err(anyhow!("overlay host is unavailable"));
    }
    answer.recv().context("overlay host ended")?
}

pub(super) fn wake(state: &mut State) {
    // SAFETY: a post to our own window.
    if !state.woken && state.window != 0 && unsafe { PostMessageA(state.window as HWND, WAKE, 0, 0) } != 0 {
        state.woken = true;
    }
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        CONNECT => link::connect(window, wparam as isize),
        CLOSE => link::closed(window, wparam as u32),
        WM_COPYDATA => {
            // SAFETY: WM_COPYDATA's lparam is a COPYDATASTRUCT valid for this call.
            let data = unsafe { &*(lparam as *const COPYDATASTRUCT) };
            if !data.lpData.is_null() && data.cbData as usize <= wire::MAX_FRAME {
                // SAFETY: the sender's buffer of `cbData` bytes, valid for this call.
                let frame = unsafe { std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) };
                link::received(window, data.dwData as u32, frame);
            }
            return 1;
        }
        BIND => {
            // SAFETY: `bind` leaves the box to this one delivery.
            let ask = unsafe { Box::from_raw(lparam as *mut Ask) };
            bound(window, *ask);
            return 0;
        }
        WAKE => {
            STATE.lock().woken = false;
            entitle(window);
            link::flush();
        }
        WM_TIMER if wparam == RETRY_CONNECT_TIMER => {
            // SAFETY: our own host-thread retry timer.
            unsafe { KillTimer(window, RETRY_CONNECT_TIMER) };
            link::retry_connects(window);
        }
        WM_TIMER => {
            // SAFETY: our own window's timer; its id is a game's pid.
            unsafe { KillTimer(window, wparam) };
            STATE.lock().resend(wparam as u32);
            link::flush();
        }
        _ => {}
    }
    // SAFETY: ORIGINAL holds STATIC's window procedure, stored before the window could get a message of ours.
    unsafe { CallWindowProcA(transmute::<isize, WNDPROC>(ORIGINAL.load(Ordering::Relaxed)), window, msg, wparam, lparam) }
}

fn bound(window: HWND, ask: Ask) {
    if TITLED_IDLE.load(Ordering::Relaxed)
        && let Err(taken) = alone(window as isize)
    {
        let _ = ask.reply.send(Err(taken));
        return;
    }
    let serial = {
        let mut state = STATE.lock();
        state.dormant = false;
        state.bind(&ask.process, ask.events)
    };
    set_title(window, false);
    let _ = ask.reply.send(Ok(serial));
    link::flush();
}

/// Only the host thread sets the window's title.
fn set_title(window: HWND, idle: bool) {
    if TITLED_IDLE.swap(idle, Ordering::Relaxed) != idle {
        let title = if idle { IDLE_TITLE } else { TITLE };
        // SAFETY: our own window, on its own thread, with a terminated title.
        unsafe { SetWindowTextA(window, title.as_ptr()) };
    }
}

/// The window's title follows `dormant`; only this thread sets it, so the last word stands.
fn entitle(window: HWND) {
    let dormant = STATE.lock().dormant;
    set_title(window, dormant);
}

/// Without a canvas left: unfindable first, then the goodbye, so the DLL retries until a host is back. Said the
/// other way round it dials in again at once, and a CONNECT lost to our exit leaves it connecting for good.
pub(super) fn rest(window: HWND) {
    let Some(clients) = STATE.lock().idle() else { return };
    // Apply the idle title directly before goodbyes so a concurrent bind cannot leave TITLE visible.
    set_title(window, true);
    for client in clients {
        link::say_goodbye(client);
    }
    log::debug!("overlay: no canvas left, the host rests");
}
