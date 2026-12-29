// A stand-in for a game: a plain window of a game's size that takes the front and stays.
#![windows_subsystem = "windows"]
use std::{ffi::c_void, ptr::null_mut};
#[repr(C)]
struct Class { style: u32, proc: unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize, a: i32, b: i32, instance: *mut c_void, icon: *mut c_void, cursor: *mut c_void, brush: *mut c_void, menu: *const u8, name: *const u8 }
#[repr(C)]
struct Msg { hwnd: *mut c_void, msg: u32, w: usize, l: isize, time: u32, x: i32, y: i32, z: u32 }
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassA(c: *const Class) -> u16;
    fn CreateWindowExA(ex: u32, class: *const u8, title: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, p: *mut c_void, m: *mut c_void, i: *mut c_void, l: *mut c_void) -> *mut c_void;
    fn DefWindowProcA(h: *mut c_void, m: u32, w: usize, l: isize) -> isize;
    fn GetMessageA(m: *mut Msg, h: *mut c_void, a: u32, b: u32) -> i32;
    fn DispatchMessageA(m: *const Msg) -> isize;
    fn SetForegroundWindow(h: *mut c_void) -> i32;
}
fn main() {
    let name = b"AuditGame\0".as_ptr();
    let class = Class { style: 0, proc: DefWindowProcA, a: 0, b: 0, instance: null_mut(), icon: null_mut(), cursor: null_mut(), brush: 5 as *mut c_void, menu: null_mut(), name };
    unsafe {
        RegisterClassA(&class);
        let window = CreateWindowExA(0, name, name, 0x9000_0000, 0, 0, 1600, 900, null_mut(), null_mut(), null_mut(), null_mut());
        SetForegroundWindow(window);
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageA(&mut msg, null_mut(), 0, 0) > 0 { DispatchMessageA(&msg); }
    }
}
