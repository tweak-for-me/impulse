//! Impulse's icon in the notification area and its menu, and the one Impulse of a session. Windows only.
//! The icon lives on a hidden window of the thread that makes it, whose message loop runs its events.

mod icon;

use std::{
    cell::{Cell, RefCell},
    io, mem,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr, thread,
    time::Duration,
};

use windows_sys::{
    Win32::{
        Foundation::{ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::{
            LibraryLoader::GetModuleHandleW,
            Threading::{CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
        },
        UI::{
            Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW},
            WindowsAndMessaging::{
                AllowSetForegroundWindow, AppendMenuW, ChangeWindowMessageFilterEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
                DestroyMenu, DestroyWindow, FindWindowW, GWLP_USERDATA, GetCursorPos, GetSystemMetrics, GetWindowLongPtrW,
                GetWindowThreadProcessId, IMAGE_ICON, LR_SHARED, LoadImageW, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, MSGFLT_ALLOW,
                PostMessageW, RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, SetMenuDefaultItem,
                SetWindowLongPtrW, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
            },
        },
    },
    core::{PCWSTR, w},
};

use icon::Drawn;
pub use icon::{Draw, WindowIcon, window_icon};

/// The hidden window's class: a second Impulse finds the first by it.
const CLASS: PCWSTR = w!("ImpulseTray");
const CALLBACK: u32 = WM_APP + 1;
const WAKE: u32 = WM_APP + 2;
const END: u32 = WM_APP + 3;
// An Impulse started by an update waits this long at most for the one it replaces to end.
const HANDOVER_WAIT: u32 = 15_000;
// Menu ids; 0 is no pick.
const OPEN: usize = 1;
const STOP: usize = 2;
const OVERLAY: usize = 3;
const QUIT: usize = 4;

pub enum Event {
    Open,
    Stop,
    Overlay,
    Quit,
}

/// What the menu shows, read when it opens.
#[derive(Clone, Default)]
pub struct Menu {
    /// The game a trainer runs in.
    pub playing: Option<String>,
    pub over: bool,
    pub words: Words,
}

#[derive(Clone, Default)]
pub struct Words {
    pub open: String,
    pub stop: String,
    pub overlay: String,
    pub quit: String,
}

struct Inner {
    on_event: Box<dyn Fn(Event)>,
    menu: RefCell<Menu>,
    icon: Cell<NOTIFYICONDATAW>,
    // Explorer's restart drops every icon and says so.
    taskbar_created: u32,
}

pub struct Tray {
    window: HWND,
    inner: *mut Inner,
    // Drawn over the executable's; it goes after the icon is removed.
    drawn: Option<Drawn>,
}

impl Tray {
    /// Adds the icon, the executable's icon resource 1; `on_event` runs on this thread.
    pub fn new(tip: &str, on_event: impl Fn(Event) + 'static) -> io::Result<Self> {
        let window = hidden_window()?;
        let icon = own_icon(window, tip);
        // SAFETY: the icon's data is whole.
        if unsafe { Shell_NotifyIconW(NIM_ADD, &icon) } == 0 {
            // SAFETY: made above, and nothing holds it yet.
            unsafe { DestroyWindow(window) };
            return Err(io::Error::other("the notification area refused the icon"));
        }
        // SAFETY: the name is NUL-terminated.
        let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        // An elevated Impulse still hears Explorer and a second, plain Impulse.
        for message in [taskbar_created, WAKE] {
            // SAFETY: a plain call on our own window.
            unsafe { ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, ptr::null_mut()) };
        }
        let inner = Inner { on_event: Box::new(on_event), menu: RefCell::default(), icon: Cell::new(icon), taskbar_created };
        let inner = Box::into_raw(Box::new(inner));
        // SAFETY: `inner` is freed only in `drop`, after the window.
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, inner as isize) };
        Ok(Self { window, inner, drawn: None })
    }

    pub fn set_menu(&self, menu: Menu) {
        // SAFETY: `inner` lives as long as `self`, on this thread.
        unsafe { &*self.inner }.menu.replace(menu);
    }

    /// The icon as `draw` makes it at the notification area's size, in place of the executable's.
    pub fn set_icon(&mut self, draw: Draw) -> io::Result<()> {
        // SAFETY: a plain call.
        let drawn = Drawn::new(unsafe { GetSystemMetrics(SM_CXSMICON) }, draw)?;
        // SAFETY: `inner` lives as long as `self`, on this thread.
        let inner = unsafe { &*self.inner };
        let mut icon = inner.icon.get();
        icon.hIcon = drawn.0;
        // SAFETY: the icon's data is whole; the shell keeps its own copy of the picture.
        let refused = unsafe { Shell_NotifyIconW(NIM_MODIFY, &icon) } == 0;
        // Kept even then: Explorer's restart adds the icon back with it.
        inner.icon.set(icon);
        self.drawn = Some(drawn);
        match refused {
            true => Err(io::Error::other("the notification area refused the icon")),
            false => Ok(()),
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // SAFETY: the window goes first, so no message reaches `inner` once it is freed.
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &(*self.inner).icon.get());
            DestroyWindow(self.window);
            drop(Box::from_raw(self.inner));
        }
    }
}

/// The window the icon's messages go to, never shown.
fn hidden_window() -> io::Result<HWND> {
    // SAFETY: plain Win32 calls with static strings.
    let window = unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class = WNDCLASSW { lpfnWndProc: Some(procedure), hInstance: instance, lpszClassName: CLASS, ..Default::default() };
        // Fails harmlessly once the class exists.
        RegisterClassW(&class);
        CreateWindowExW(0, CLASS, CLASS, 0, 0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), instance, ptr::null())
    };
    if window.is_null() { Err(io::Error::last_os_error()) } else { Ok(window) }
}

/// The executable's icon for `window`, `tip` its tooltip.
fn own_icon(window: HWND, tip: &str) -> NOTIFYICONDATAW {
    let mut icon = NOTIFYICONDATAW {
        cbSize: mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: CALLBACK,
        ..Default::default()
    };
    // SAFETY: plain calls; a shared icon is the system's to free.
    icon.hIcon = unsafe {
        // The small size the icon draws for itself, not the large one shrunk by the shell.
        let (width, height) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        LoadImageW(GetModuleHandleW(ptr::null()), 1 as _, IMAGE_ICON, width, height, LR_SHARED)
    };
    for (at, unit) in tip.encode_utf16().take(icon.szTip.len() - 1).enumerate() {
        icon.szTip[at] = unit;
    }
    icon
}

/// Claims the one Impulse of this session. `false`: another runs, and was asked to show its window.
/// `after` is the pid of an Impulse that is ending (an update's restart): it is waited for, not woken.
pub fn claim(after: Option<u32>) -> bool {
    if let Some(pid) = after {
        wait_for_exit(pid);
    }
    // SAFETY: a plain call with a NUL-terminated name. The handle stays open for the process's life.
    let other = unsafe {
        let mutex = CreateMutexW(ptr::null(), 0, w!("Local\\Impulse"));
        // An elevated Impulse's mutex is there but closed to a plain one.
        let error = GetLastError();
        error == ERROR_ALREADY_EXISTS || mutex.is_null() && error == ERROR_ACCESS_DENIED
    };
    if other {
        // Its icon's window may not be there yet.
        for _ in 0..50 {
            if ask(WAKE) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    !other
}

fn wait_for_exit(pid: u32) {
    // SAFETY: a plain call; a pid that is gone only fails it.
    let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if process.is_null() {
        return;
    }
    // SAFETY: opened above, and nobody else's.
    let process = unsafe { OwnedHandle::from_raw_handle(process) };
    // SAFETY: a live process handle.
    unsafe { WaitForSingleObject(process.as_raw_handle(), HANDOVER_WAIT) };
}

/// Asks the Impulse running to quit, as its menu's Quit does.
pub fn quit() {
    ask(END);
}

/// Sends `message` to the Impulse running. `false`: no icon of one yet.
fn ask(message: u32) -> bool {
    // SAFETY: plain Win32 calls with a NUL-terminated class name.
    unsafe {
        let running = FindWindowW(CLASS, ptr::null());
        if running.is_null() {
            return false;
        }
        // The one the user just started may hand it the foreground.
        let mut pid = 0;
        GetWindowThreadProcessId(running, &mut pid);
        AllowSetForegroundWindow(pid);
        PostMessageW(running, message, 0, 0) != 0
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: the pointer is set right after the window is made and the window goes before it is freed.
    let Some(inner) = (unsafe { (GetWindowLongPtrW(window, GWLP_USERDATA) as *const Inner).as_ref() }) else {
        // SAFETY: forwards the arguments Windows gave this procedure, for the window it is running for.
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    match message {
        CALLBACK if lparam as u32 == WM_LBUTTONUP => (inner.on_event)(Event::Open),
        CALLBACK if lparam as u32 == WM_RBUTTONUP => {
            // A copy: the menu's loop runs GPUI, which may set the next one meanwhile.
            let menu = inner.menu.borrow().clone();
            if let Some(event) = pick(window, &menu) {
                (inner.on_event)(event);
            }
        }
        CALLBACK => {}
        WAKE => (inner.on_event)(Event::Open),
        END => (inner.on_event)(Event::Quit),
        // SAFETY: the icon's data is whole.
        _ if message == inner.taskbar_created => drop(unsafe { Shell_NotifyIconW(NIM_ADD, &inner.icon.get()) }),
        // SAFETY: forwards the arguments Windows gave this procedure, for the window it is running for.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

/// Shows the menu at the cursor and waits for a pick.
fn pick(window: HWND, menu: &Menu) -> Option<Event> {
    // SAFETY: a plain call; the menu is destroyed below.
    let popup = unsafe { CreatePopupMenu() };
    // SAFETY: the menu is live, and copies the NUL-terminated text.
    let item = |flags, id, text: &str| unsafe { AppendMenuW(popup, flags, id, wide(text).as_ptr()) };
    let Words { open, stop, overlay, quit } = &menu.words;
    item(MF_STRING, OPEN, open);
    if let Some(game) = &menu.playing {
        item(MF_SEPARATOR, 0, "");
        item(MF_STRING | MF_GRAYED, 0, game);
        item(MF_STRING, STOP, stop);
        item(MF_STRING | if menu.over { MF_CHECKED } else { 0 }, OVERLAY, overlay);
    }
    item(MF_SEPARATOR, 0, "");
    item(MF_STRING, QUIT, quit);
    let mut at = POINT { x: 0, y: 0 };
    // SAFETY: plain Win32 calls on our own window and menu.
    let id = unsafe {
        SetMenuDefaultItem(popup, OPEN as u32, 0);
        GetCursorPos(&mut at);
        // Without the foreground the menu would not close on a click beside it.
        SetForegroundWindow(window);
        let id = TrackPopupMenu(popup, TPM_RETURNCMD | TPM_RIGHTBUTTON, at.x, at.y, 0, window, ptr::null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(popup);
        id as usize
    };
    match id {
        OPEN => Some(Event::Open),
        STOP => Some(Event::Stop),
        OVERLAY => Some(Event::Overlay),
        QUIT => Some(Event::Quit),
        _ => None,
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
