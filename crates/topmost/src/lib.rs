//! Impulse's window and the one in front: the foreground's changes, whose window it is, and what a key or a click made for the
//! game means to ours. The keys come from the app's keyboard hook, not from here.

mod typed;
mod window;

use std::{cell::RefCell, io, sync::mpsc, thread};

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    System::Threading::GetCurrentThreadId,
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        WindowsAndMessaging::{
            EVENT_SYSTEM_FOREGROUND, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WINEVENT_OUTOFCONTEXT, WM_QUIT,
            WM_USER,
        },
    },
};

pub use typed::{Held, key_state, layout};
pub use window::{
    Away, first_window_of, foreground, icon_in_previews, is_minimized, is_window, open, owner, post_input, put_away, restore,
};

type Sink = Box<dyn FnMut()>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
}

struct EventHook(HWINEVENTHOOK);

impl EventHook {
    fn on_foreground() -> Option<Self> {
        let (event, changed) = (EVENT_SYSTEM_FOREGROUND, Some(foreground_changed as _));
        // SAFETY: `foreground_changed` is an event procedure, run by this thread's message loop.
        let hook = unsafe { SetWinEventHook(event, event, None, changed, 0, 0, WINEVENT_OUTOFCONTEXT) };
        (!hook.is_invalid()).then_some(Self(hook))
    }
}

impl Drop for EventHook {
    fn drop(&mut self) {
        // SAFETY: an event hook registered on this thread, unhooked once.
        let _ = unsafe { UnhookWinEvent(self.0) };
    }
}

/// Dropping it stops the watch, without waiting for its thread.
pub struct Watch {
    thread: u32,
}

impl Watch {
    /// Watches the foreground window. `on_change` runs on the watch's thread on every change: forward it to a
    /// channel, and read which window with `foreground`, as the event may be late.
    pub fn start(on_change: impl FnMut() + Send + 'static) -> io::Result<Self> {
        let (ready, started) = mpsc::sync_channel(1);
        thread::Builder::new().name("topmost".into()).spawn(move || {
            SINK.set(Some(Box::new(on_change)));
            let mut msg = MSG::default();
            // Creates the queue `Drop` posts to.
            // SAFETY: `msg` outlives the call.
            let _ = unsafe { PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE) };
            let Some(_hook) = EventHook::on_foreground() else {
                let _ = ready.send(Err(io::Error::other("cannot watch the foreground window")));
                return;
            };
            // SAFETY: a plain query of this thread's id.
            let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
            // The hook is called from inside this loop.
            // SAFETY: `msg` outlives the calls.
            while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {}
        })?;
        let thread = started.recv().map_err(|_| io::Error::other("the topmost thread ended"))??;
        Ok(Self { thread })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: posts to the watch thread's queue, made before `start` returned.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

// Out of context: Windows calls it on the watch's thread, from its message loop.
unsafe extern "system" fn foreground_changed(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    SINK.with_borrow_mut(|sink| {
        if let Some(sink) = sink {
            sink();
        }
    });
}
