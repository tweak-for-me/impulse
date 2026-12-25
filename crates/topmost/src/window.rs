//! Which window is in front and whose, and Impulse's own from the tray or the taskbar and back. Where a window goes near a game is
//! `overlay_window::place`'s. Call outside GPUI updates: our own window's messages run its callbacks at once.

use std::mem;

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, WPARAM},
        Graphics::{
            Dwm::{DWMWA_FORCE_ICONIC_REPRESENTATION, DwmSetWindowAttribute},
            Gdi::ClientToScreen,
        },
        UI::WindowsAndMessaging::{
            EnumWindows, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, PostMessageW, SW_HIDE,
            SW_RESTORE, SW_SHOW, SW_SHOWMINNOACTIVE, SW_SHOWNOACTIVATE, SetForegroundWindow, ShowWindow, WM_MOUSEFIRST, WM_MOUSEHWHEEL,
            WM_MOUSELAST, WM_MOUSEWHEEL,
        },
    },
    core::BOOL,
};

pub fn foreground() -> Option<HWND> {
    // SAFETY: no arguments.
    let window = unsafe { GetForegroundWindow() };
    (!window.is_invalid()).then_some(window)
}

pub fn is_window(window: HWND) -> bool {
    // SAFETY: any value is a valid question.
    unsafe { IsWindow(Some(window)) }.as_bool()
}

pub fn is_minimized(window: HWND) -> bool {
    // SAFETY: any value is a valid question.
    unsafe { IsIconic(window) }.as_bool()
}

/// The process that owns `window`; 0 for a gone one.
pub fn owner(window: HWND) -> u32 {
    let mut pid = 0;
    // SAFETY: `pid` outlives the call; a gone window fails it.
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    pid
}

/// The first visible top-level window of process `pid`, front to back, owned or not.
pub fn first_window_of(pid: u32) -> Option<HWND> {
    unsafe extern "system" fn each(window: HWND, found: LPARAM) -> BOOL {
        // SAFETY: `found` is the pair below, alive for the whole enumeration.
        let (pid, first) = unsafe { &mut *(found.0 as *mut (u32, Option<HWND>)) };
        // SAFETY: a plain query on a window Windows just named.
        if owner(window) == *pid && unsafe { IsWindowVisible(window) }.as_bool() {
            *first = Some(window);
        }
        first.is_none().into()
    }
    let mut found: (u32, Option<HWND>) = (pid, None);
    // SAFETY: `found` outlives the enumeration, which calls `each` synchronously. Ended early it reports a failure.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut found as isize)) };
    found.1
}

/// How a window was before `restore`, to be put back with `put_away`.
#[derive(Clone, Copy, PartialEq)]
pub enum Away {
    Shown,
    Minimized,
    Hidden,
}

/// Shows `window` again from the taskbar or the tray, without taking the input.
pub fn restore(window: HWND) -> Away {
    // SAFETY: a gone window fails them.
    unsafe {
        let away = match (IsWindowVisible(window).as_bool(), IsIconic(window).as_bool()) {
            (false, _) => Away::Hidden,
            (true, true) => Away::Minimized,
            (true, false) => return Away::Shown,
        };
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        away
    }
}

pub fn put_away(window: HWND, away: Away) {
    let show = match away {
        Away::Shown => return,
        Away::Minimized => SW_SHOWMINNOACTIVE,
        Away::Hidden => SW_HIDE,
    };
    // SAFETY: a gone window fails it.
    let _ = unsafe { ShowWindow(window, show) };
}

/// `window` in front, from the tray or minimized, when Windows allows it: it never waits on another app's window.
pub fn open(window: HWND) {
    // SAFETY: a gone window fails them.
    unsafe {
        let _ = ShowWindow(window, if is_minimized(window) { SW_RESTORE } else { SW_SHOW });
        let _ = SetForegroundWindow(window);
    }
}

/// The taskbar and Alt+Tab show Impulse's icon in place of what `window` draws.
pub fn icon_in_previews(window: HWND, on: bool) {
    let value = BOOL::from(on);
    // SAFETY: a local value of the told size; a gone window fails it.
    let _ = unsafe {
        DwmSetWindowAttribute(window, DWMWA_FORCE_ICONIC_REPRESENTATION, (&raw const value).cast(), mem::size_of::<BOOL>() as u32)
    };
}

/// Posts a mouse message to `window`; any other message is dropped (the HUD's keys come from the keyboard hook).
/// A wheel's point comes client-relative like the other mouse messages; Win32 wants it on the screen.
pub fn post_input(window: HWND, message: u32, wparam: usize, lparam: isize) {
    let lparam = match message {
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let mut point = POINT { x: i32::from(lparam as i16), y: i32::from((lparam >> 16) as i16) };
            // SAFETY: `point` outlives the call; a gone window fails it.
            let _ = unsafe { ClientToScreen(window, &mut point) };
            (point.x as u16 as isize) | ((point.y as u16 as isize) << 16)
        }
        WM_MOUSEFIRST..=WM_MOUSELAST => lparam,
        _ => return,
    };
    // SAFETY: a post; a gone window fails it.
    let _ = unsafe { PostMessageW(Some(window), message, WPARAM(wparam), LPARAM(lparam)) };
}
