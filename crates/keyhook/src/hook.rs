//! The keyboard and mouse on a thread of their own: `WH_KEYBOARD_LL`, `WH_MOUSE_LL` (on when asked) and
//! the message loop that runs them.

use std::{
    cell::{Cell, RefCell},
    io, mem, ptr,
    sync::mpsc,
    thread,
};

use model::mouse::BUTTONS;
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    System::{
        LibraryLoader::GetModuleHandleW,
        SystemInformation::GetTickCount,
        Threading::{
            GetCurrentThread, GetCurrentThreadId, SetThreadInformation, SetThreadPriority, THREAD_POWER_THROTTLING_CURRENT_VERSION,
            THREAD_POWER_THROTTLING_EXECUTION_SPEED, THREAD_POWER_THROTTLING_STATE, THREAD_PRIORITY_TIME_CRITICAL, ThreadPowerThrottling,
        },
    },
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState, VK_CAPITAL},
        WindowsAndMessaging::{
            CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, HC_ACTION, HHOOK, HOOKPROC, KBDLLHOOKSTRUCT, MSG,
            MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx,
            WH_KEYBOARD_LL, WH_MOUSE_LL, WINDOWS_HOOK_ID, WM_KEYDOWN, WM_MOUSEMOVE, WM_QUIT, WM_SYSKEYDOWN, WM_USER,
        },
    },
};

use crate::{
    keys::{Keys, Stroke},
    lag::Lag,
    mouse,
};

// Asks the hook thread to install (wParam 1) or remove (0) the mouse hook.
const SET_MOUSE: u32 = WM_USER + 1;
// The hook's first late key, its lag in wParam: logged from the loop, never inside the hook.
const LATE: u32 = WM_USER + 2;
/// How often the thread asks for a message under Wine, in milliseconds: there one that asked for none in 5 s and is busy with a
/// key counts as hung, and the keys pressed at once with that one (a controller's button, a macro) pass its hook by.
const BEAT: u32 = 3000;

thread_local! {
    static KEYS: RefCell<Option<Keys>> = const { RefCell::new(None) };
    static LAG: Cell<Lag> = Cell::new(Lag::default());
}

struct HookHandle(HHOOK);

impl HookHandle {
    fn new(kind: WINDOWS_HOOK_ID, procedure: HOOKPROC) -> io::Result<Self> {
        // SAFETY: `procedure` is a hook procedure of this module, run by this thread's message loop.
        let hook = unsafe { SetWindowsHookExW(kind, procedure, GetModuleHandleW(ptr::null()), 0) };
        if hook.is_null() { Err(io::Error::last_os_error()) } else { Ok(Self(hook)) }
    }
}

impl Drop for HookHandle {
    fn drop(&mut self) {
        // SAFETY: a live hook handle installed on this thread, unhooked once.
        unsafe { UnhookWindowsHookEx(self.0) };
    }
}

/// Not the tao thread: that one runs WebView2 work, and Windows removes a hook that stalls.
/// Dropping it ends the thread and the hook with it, without waiting for them. Hooks started later see keys first.
/// Windows skips it while this process is in front if the process registered raw keyboard input.
pub struct Hook {
    thread: u32,
}

impl Hook {
    /// `handler(stroke)` runs on the hook thread for every change and every repeat (`repeat`, its answer ignored).
    /// The keys down as it starts come first (`held`), then only at their release. Returning true on a down hides
    /// that key, its repeats and its release from every other app. It must return at once (Windows times it out):
    /// forward to a channel. With `mouse`, the buttons and wheel notches come too, in `mouse`'s codes; see
    /// `set_mouse`. `wine`: this process runs under it.
    pub fn start(mouse: bool, wine: bool, handler: impl FnMut(Stroke) -> bool + Send + 'static) -> io::Result<Self> {
        let (ready, started) = mpsc::sync_channel(1);
        thread::Builder::new().name("keyhook".into()).spawn(move || {
            KEYS.set(Some(Keys::new(handler)));
            hurry();
            let hooks = match Hooks::install(mouse) {
                Ok(hooks) => hooks,
                Err(e) => {
                    let _ = ready.send(Err(e));
                    return;
                }
            };
            // SAFETY: a plain query of this thread's id.
            let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
            if wine {
                // SAFETY: a timer of this thread's own, gone with it.
                unsafe { SetTimer(ptr::null_mut(), 0, BEAT, None) };
            }
            hooks.run();
            let lag = LAG.get();
            log::log!(if lag.any_late() { log::Level::Warn } else { log::Level::Debug }, "keyhook: {lag}");
        })?;
        let thread = started.recv().map_err(|_| io::Error::other("the hook thread ended"))??;
        Ok(Self { thread })
    }

    /// Installs or removes the mouse hook, on the hook thread and without waiting for it; it runs on every
    /// move, so keep it off unless a binding uses the mouse. A button held when it goes off is released.
    pub fn set_mouse(&self, on: bool) -> io::Result<()> {
        // SAFETY: posts to the hook thread's queue, made before `start` returned.
        if unsafe { PostThreadMessageW(self.thread, SET_MOUSE, usize::from(on), 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// What the hook thread holds: the keyboard's hook, and the mouse's while it is asked for.
struct Hooks {
    pointer: Option<HookHandle>,
    _keyboard: HookHandle,
}

impl Hooks {
    fn install(mouse: bool) -> io::Result<Self> {
        let mut msg = MSG::default();
        // Creates the queue `Hook` posts to.
        // SAFETY: `msg` outlives the call.
        unsafe { PeekMessageW(&mut msg, ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE) };
        let mut hooks = Self { pointer: None, _keyboard: HookHandle::new(WH_KEYBOARD_LL, Some(keyboard))? };
        // After the hook and before the loop that runs it: a release from now on reaches it.
        seed((1..=0xFE).filter(|&vk| !model::mouse::is_mouse(vk) && !model::is_generic(vk)));
        hooks.set_pointer(mouse)?;
        Ok(hooks)
    }

    /// The message loop that runs them, until the `Hook` is dropped.
    fn run(mut self) {
        let mut msg = MSG::default();
        // SAFETY: `msg` outlives the calls.
        while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
            match msg.message {
                SET_MOUSE => {
                    let on = msg.wParam != 0;
                    // A mouse hook refused leaves the buttons unseen: their chords do not fire.
                    let _ = self.set_pointer(on);
                    if !on {
                        release_buttons();
                    }
                }
                LATE => log::warn!("keyhook: a key came {} ms late; every app's keys wait for the hook", msg.wParam),
                _ => {}
            }
        }
    }

    /// Idempotent.
    fn set_pointer(&mut self, on: bool) -> io::Result<()> {
        if on != self.pointer.is_some() {
            self.pointer = on.then(|| HookHandle::new(WH_MOUSE_LL, Some(pointer))).transpose()?;
            if on {
                seed(BUTTONS);
            }
        }
        Ok(())
    }
}

/// Windows holds every app's keys until the hook answers: its thread must run at once, on a busy or throttled CPU too.
fn hurry() {
    let state = THREAD_POWER_THROTTLING_STATE {
        Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: 0,
    };
    // SAFETY: plain calls on this thread's pseudo-handle; `state` outlives them.
    unsafe {
        let me = GetCurrentThread();
        if SetThreadPriority(me, THREAD_PRIORITY_TIME_CRITICAL) == 0 {
            log::debug!("keyhook: the priority stays: {}", io::Error::last_os_error());
        }
        if SetThreadInformation(me, ThreadPowerThrottling, ptr::from_ref(&state).cast(), mem::size_of_val(&state) as u32) == 0 {
            log::debug!("keyhook: power throttling stays: {}", io::Error::last_os_error());
        }
    }
}

/// Notes how late a key came; the first late one is told to the loop.
fn time(at: u32) {
    // SAFETY: a plain read of the tick count.
    let now = unsafe { GetTickCount() };
    let first = LAG.with(|cell| {
        let mut lag = cell.get();
        let first = lag.note(at, now);
        cell.set(lag);
        first
    });
    if let Some(ms) = first {
        // SAFETY: posts to this thread's own queue.
        unsafe { PostThreadMessageW(GetCurrentThreadId(), LATE, ms as usize, 0) };
    }
}

// A shortcut can become active after the player has pressed one of its keys or buttons.
fn seed(codes: impl IntoIterator<Item = u8>) {
    for vk in codes {
        // SAFETY: a plain query of the system's key state.
        if unsafe { GetAsyncKeyState(i32::from(vk)) } < 0 {
            KEYS.with_borrow_mut(|keys| keys.as_mut().map(|keys| keys.seed(vk)));
        }
    }
}

/// Whether Caps Lock is on, as the system has it; read on a thread that takes no keyboard messages (the hook's).
pub fn caps_lock() -> bool {
    // SAFETY: a plain query of this thread's key state.
    unsafe { GetKeyState(i32::from(VK_CAPITAL)) & 1 != 0 }
}

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: posts to the hook thread's queue, made before `start` returned.
        unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
    }
}

/// The process that owns the foreground window; 0 for none.
pub fn foreground_pid() -> u32 {
    let mut pid = 0;
    // SAFETY: plain Win32 calls; `pid` outlives them.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid
}

// A button held when the mouse hook goes off would never be seen up.
fn release_buttons() {
    for vk in BUTTONS {
        feed(vk, false, 0);
    }
}

unsafe extern "system" fn keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, `lparam` points to the event.
        let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        time(info.time);
        let down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        // Injected input can put anything in `vkCode`.
        if let Ok(vk @ 1..) = u8::try_from(info.vkCode)
            && feed(vk, down, info.scanCode as u16)
        {
            return 1;
        }
    }
    // SAFETY: passes the event on unchanged.
    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

unsafe extern "system" fn pointer(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Moves are most of the traffic: they leave first.
    if code == HC_ACTION as i32 && wparam as u32 != WM_MOUSEMOVE {
        // SAFETY: for HC_ACTION, `lparam` points to the event.
        let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        if let Some((vk, down)) = mouse::input(wparam as u32, info.mouseData) {
            let hide = feed(vk, down, 0);
            if model::mouse::is_notch(vk) {
                feed(vk, false, 0);
            }
            if hide {
                return 1;
            }
        }
    }
    // SAFETY: passes the event on unchanged.
    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

fn feed(vk: u8, down: bool, scan: u16) -> bool {
    KEYS.with_borrow_mut(|keys| keys.as_mut().is_some_and(|keys| keys.key(vk, down, scan)))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_dropped_hook_ends_its_thread() {
        for wine in [false, true] {
            // The thread owns the handler, so its end closes the channel.
            let (held, ended) = mpsc::channel::<()>();
            let hook = Hook::start(false, wine, move |_| {
                let _held = &held;
                false
            })
            .unwrap();
            for on in [true, true, false, false] {
                hook.set_mouse(on).unwrap();
            }
            drop(hook);
            assert_eq!(ended.recv_timeout(Duration::from_secs(5)), Err(mpsc::RecvTimeoutError::Disconnected));
        }
    }

    /// Injects F24 and a wheel notch up; the hook hides the press and the notch, and the lone F24 release
    /// reaches nothing bound to it. Run with `cargo test -p keyhook -- --ignored`.
    #[test]
    #[ignore = "injects input"]
    fn the_hook_sees_injected_keys_and_notches() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput, VK_F24,
        };

        const OURS: [u8; 2] = [VK_F24 as u8, 0x0A];
        let (tx, seen) = mpsc::channel();
        let hook = Hook::start(true, false, move |Stroke { vk, down, .. }| {
            let ours = OURS.contains(&vk);
            if ours {
                let _ = tx.send((vk, down));
            }
            ours
        })
        .unwrap();
        let key = |flags| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_F24, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        };
        let notch = MOUSEINPUT { dx: 0, dy: 0, mouseData: 120, dwFlags: MOUSEEVENTF_WHEEL, time: 0, dwExtraInfo: 0 };
        let inputs = [key(0), key(KEYEVENTF_KEYUP), INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: notch } }];
        // SAFETY: a valid array of `INPUT`.
        assert_eq!(unsafe { SendInput(3, inputs.as_ptr(), mem::size_of::<INPUT>() as i32) }, 3);
        let seen: Vec<_> = (0..4).map_while(|_| seen.recv_timeout(Duration::from_secs(2)).ok()).collect();
        assert_eq!(seen, [(OURS[0], true), (OURS[0], false), (OURS[1], true), (OURS[1], false)]);
        drop(hook);
    }
}
