//! Temporarily strips 8-byte `E9 .. CC CC CC` inline hooks on `ntdll.dll` stubs during remote writes and threads.

use std::{
    ffi::{CStr, OsString, c_void},
    io,
    mem::transmute,
    os::windows::ffi::OsStringExt,
    path::PathBuf,
    ptr,
};

use anyhow::{Result, anyhow, ensure};
use parking_lot::Mutex;
use windows_sys::Win32::{
    Foundation::{ERROR_MR_MID_NOT_FOUND, HANDLE, HMODULE, NTSTATUS, RtlNtStatusToDosError},
    System::{
        Diagnostics::Debug::{FlushInstructionCache, WriteProcessMemory},
        LibraryLoader::{GetModuleFileNameW, GetModuleHandleW, GetProcAddress},
        Memory::{PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS, VirtualProtect},
        Threading::{CreateRemoteThread, GetCurrentProcess, THREAD_ALL_ACCESS},
    },
};

use crate::{handle::Handle, process};

const STUB_LEN: usize = 8;

pub(crate) type ThreadStart = unsafe extern "system" fn(*mut c_void) -> u32;

// Serializes our own remote calls during temporary stub swaps; arbitrary host threads stay running to avoid loader-lock deadlocks.
static LOCK: Mutex<()> = Mutex::new(());

type NtCreateThreadEx = unsafe extern "system" fn(
    *mut HANDLE,
    u32,
    *const c_void,
    HANDLE,
    *const c_void,
    *mut c_void,
    u32,
    usize,
    usize,
    usize,
    *const c_void,
) -> NTSTATUS;

enum Prep {
    Clean,
    Unhooked(Restore),
    Failed,
}

struct Restore {
    addr: *mut c_void,
    original: [u8; STUB_LEN],
    protect: PAGE_PROTECTION_FLAGS,
}

impl Restore {
    fn patch(addr: *mut c_void, original: [u8; STUB_LEN], clean: [u8; STUB_LEN]) -> Option<Self> {
        let mut protect = 0;
        // SAFETY: `addr` points to an 8-byte code stub in this process; `protect` outlives the call.
        if unsafe { VirtualProtect(addr, STUB_LEN, PAGE_EXECUTE_READWRITE, &mut protect) } == 0 {
            return None;
        }
        // SAFETY: `addr` is writable (`PAGE_EXECUTE_READWRITE`) for `STUB_LEN` bytes.
        unsafe { addr.cast::<u64>().write_unaligned(u64::from_ne_bytes(clean)) };
        // SAFETY: `GetCurrentProcess()` is this process's pseudo-handle and `addr` is valid for `STUB_LEN` bytes.
        unsafe { FlushInstructionCache(GetCurrentProcess(), addr, STUB_LEN) };
        Some(Self { addr, original, protect })
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        // SAFETY: `self.addr` remains writable (`PAGE_EXECUTE_READWRITE`) until protection is restored below.
        unsafe { self.addr.cast::<u64>().write_unaligned(u64::from_ne_bytes(self.original)) };
        // SAFETY: `GetCurrentProcess()` is this process's pseudo-handle and `self.addr` is valid for `STUB_LEN` bytes.
        unsafe { FlushInstructionCache(GetCurrentProcess(), self.addr, STUB_LEN) };
        let mut unused = 0;
        // SAFETY: restores the original protection returned by `VirtualProtect` on `self.addr`.
        unsafe { VirtualProtect(self.addr, STUB_LEN, self.protect, &mut unused) };
    }
}

/// Writes `data` into `process` at `dst`, stripping an inline hook on `ntdll!NtWriteVirtualMemory` around the call.
pub(crate) fn write_memory(process: HANDLE, dst: *mut c_void, data: &[u8]) -> Result<()> {
    let _lock = LOCK.lock();
    let guard = match ntdll_export(c"NtWriteVirtualMemory") {
        Some((module, addr)) => match prepare(module, addr, "NtWriteVirtualMemory") {
            Prep::Unhooked(restore) => Some(restore),
            Prep::Clean | Prep::Failed => None,
        },
        None => None,
    };
    let mut written = 0;
    // SAFETY: `process` is a live handle with `PROCESS_VM_WRITE`, `data` is readable for `data.len()` bytes,
    // and `dst` points to a target allocation sized for `data.len()`.
    let copied = unsafe { WriteProcessMemory(process, dst, data.as_ptr().cast(), data.len(), &mut written) } != 0;
    // Capture `last_os_error` before `guard` drops: restoring protection overwrites `GetLastError`.
    let result = if copied && written == data.len() { Ok(()) } else { Err(io::Error::last_os_error()) };
    drop(guard);
    result.map_err(|error| process::mark_os_error("cannot write to the process", error))
}

/// Starts `start(arg)` in `process` directly via `ntdll!NtCreateThreadEx` (unhooking it if hooked), falling back to
/// `CreateRemoteThread` only if `NtCreateThreadEx` cannot be resolved or the unhook machinery fails.
pub(crate) fn create_thread(process: HANDLE, start: ThreadStart, arg: *mut c_void) -> Result<Handle> {
    let lock = LOCK.lock();
    if let Some((module, addr)) = ntdll_export(c"NtCreateThreadEx") {
        let guard = match prepare(module, addr, "NtCreateThreadEx") {
            Prep::Clean => None,
            Prep::Unhooked(restore) => Some(restore),
            Prep::Failed => {
                drop(lock);
                return create_remote_thread(process, start, arg);
            }
        };
        // SAFETY: `addr` was resolved from `ntdll!NtCreateThreadEx` in this process.
        let stub: NtCreateThreadEx = unsafe { transmute::<*mut c_void, NtCreateThreadEx>(addr) };
        let mut thread = ptr::null_mut();
        // SAFETY: `process` is a live handle with `PROCESS_CREATE_THREAD`, `start` is the target routine,
        // `arg` points into the target, and `thread` outlives the call.
        let status =
            unsafe { stub(&mut thread, THREAD_ALL_ACCESS, ptr::null(), process, start as *const c_void, arg, 0, 0, 0, 0, ptr::null()) };
        drop(guard);
        if status < 0 {
            return Err(ntstatus_error("cannot start a thread in the process", status));
        }
        ensure!(!thread.is_null(), "cannot start a thread in the process: null thread handle");
        return Ok(Handle(thread));
    }
    drop(lock);
    create_remote_thread(process, start, arg)
}

fn create_remote_thread(process: HANDLE, start: ThreadStart, arg: *mut c_void) -> Result<Handle> {
    // SAFETY: `start` is a target routine taking one pointer and `arg` points into the target.
    let thread = unsafe { CreateRemoteThread(process, ptr::null(), 0, Some(start), arg, 0, ptr::null_mut()) };
    if thread.is_null() {
        return Err(process::guarded_os_error("cannot start a thread in the process"));
    }
    Ok(Handle(thread))
}

fn prepare(module: HMODULE, addr: *mut c_void, name: &str) -> Prep {
    prepare_with(addr, || {
        let path = module_path(module)?;
        pe::code(&path, name, STUB_LEN)?.try_into().ok()
    })
}

fn prepare_with(addr: *mut c_void, clean_bytes: impl FnOnce() -> Option<[u8; STUB_LEN]>) -> Prep {
    // SAFETY: `addr` points to a readable 8-byte stub in this process.
    let current = unsafe { addr.cast::<[u8; STUB_LEN]>().read_unaligned() };
    if !is_inline_hook(&current) {
        return Prep::Clean;
    }
    let Some(clean) = clean_bytes() else { return Prep::Failed };
    if is_inline_hook(&clean) {
        return Prep::Failed;
    }
    match Restore::patch(addr, current, clean) {
        Some(restore) => Prep::Unhooked(restore),
        None => Prep::Failed,
    }
}

fn is_inline_hook(bytes: &[u8; STUB_LEN]) -> bool {
    bytes[0] == 0xE9 && bytes[5..8] == [0xCC, 0xCC, 0xCC]
}

pub(crate) fn ntdll_export(name: &CStr) -> Option<(HMODULE, *mut c_void)> {
    const NTDLL: [u16; 10] =
        [b'n' as u16, b't' as u16, b'd' as u16, b'l' as u16, b'l' as u16, b'.' as u16, b'd' as u16, b'l' as u16, b'l' as u16, 0];
    // SAFETY: `NTDLL` is NUL-terminated.
    let module = unsafe { GetModuleHandleW(NTDLL.as_ptr()) };
    if module.is_null() {
        return None;
    }
    // SAFETY: `module` is loaded and `name` is NUL-terminated.
    let proc = unsafe { GetProcAddress(module, name.as_ptr().cast()) }?;
    Some((module, proc as usize as *mut c_void))
}

fn module_path(module: HMODULE) -> Option<PathBuf> {
    let mut buf = vec![0u16; 32_768];
    // SAFETY: `module` is a loaded module and `buf` is valid for `buf.len()` UTF-16 units.
    let len = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(&buf[..len])))
}

fn ntstatus_error(what: &str, status: NTSTATUS) -> anyhow::Error {
    // SAFETY: pure lookup converting an NTSTATUS to a Win32 error code.
    let code = unsafe { RtlNtStatusToDosError(status) };
    if code != 0 && code != ERROR_MR_MID_NOT_FOUND {
        process::mark_os_error(what, io::Error::from_raw_os_error(code as i32))
    } else {
        anyhow!("{what}: NTSTATUS {:#x}", status as u32)
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use model::FailureKind;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_READWRITE, VirtualAlloc, VirtualFree,
        VirtualQuery,
    };

    use super::*;

    struct CodePage(*mut c_void);

    impl CodePage {
        fn new() -> Self {
            // SAFETY: allocates one private page in this process; checked non-null.
            let ptr = unsafe { VirtualAlloc(ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
            assert!(!ptr.is_null());
            Self(ptr)
        }
    }

    impl Drop for CodePage {
        fn drop(&mut self) {
            // SAFETY: `self.0` came from `VirtualAlloc(..., MEM_COMMIT | MEM_RESERVE, ...)` and is freed once.
            unsafe { VirtualFree(self.0, 0, MEM_RELEASE) };
        }
    }

    fn protection(addr: *const c_void) -> PAGE_PROTECTION_FLAGS {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        // SAFETY: `info` outlives the call and matches its size.
        let queried = unsafe { VirtualQuery(addr, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) };
        assert_ne!(queried, 0);
        info.Protect
    }

    #[test]
    fn detects_only_jmp_int3_inline_hooks() {
        assert!(is_inline_hook(&[0xE9, 0x11, 0x22, 0x33, 0x44, 0xCC, 0xCC, 0xCC]));
        assert!(!is_inline_hook(&[0x4C, 0x8B, 0xD1, 0xB8, 0xC2, 0x00, 0x00, 0x00]));
        assert!(!is_inline_hook(&[0xE9, 0x11, 0x22, 0x33, 0x44, 0x90, 0x90, 0x90]));
        assert!(!is_inline_hook(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]));
    }

    #[test]
    fn strips_inline_hook_and_restores_bytes_and_protection() {
        let page = CodePage::new();
        let stub = page.0;
        let detour_offset = 64isize;
        // Clean 8-byte stub: `mov eax, 42; ret; nop; nop`.
        let clean: [u8; 8] = [0xB8, 42, 0, 0, 0, 0xC3, 0x90, 0x90];
        // Detour at +64: `mov eax, 99; ret`.
        let detour: [u8; 6] = [0xB8, 99, 0, 0, 0, 0xC3];
        let rel32 = (detour_offset - 5) as i32;
        let mut hooked = [0xCC_u8; 8];
        hooked[0] = 0xE9;
        hooked[1..5].copy_from_slice(&rel32.to_le_bytes());

        // SAFETY: `page` is 4096 bytes of RW memory; `stub` (+0..8) and `detour` (+64..70) do not overlap.
        unsafe {
            ptr::copy_nonoverlapping(hooked.as_ptr(), stub.cast::<u8>(), hooked.len());
            ptr::copy_nonoverlapping(detour.as_ptr(), stub.byte_offset(detour_offset).cast::<u8>(), detour.len());
        }
        let mut old = 0;
        // SAFETY: sets RX on the test page before executing from it.
        assert_ne!(unsafe { VirtualProtect(stub, 4096, PAGE_EXECUTE_READ, &mut old) }, 0);
        assert_eq!(protection(stub), PAGE_EXECUTE_READ);

        // SAFETY: `stub` is RX executable code returning `u32` with no arguments and stays mapped for `page`'s lifetime.
        let run = || unsafe { transmute::<*mut c_void, unsafe extern "system" fn() -> u32>(stub)() };
        assert_eq!(run(), 99, "hooked detour runs first");

        {
            let Prep::Unhooked(restore) = prepare_with(stub, || Some(clean)) else {
                panic!("expected Prep::Unhooked");
            };
            assert_eq!(run(), 42, "clean stub runs while unhooked");
            drop(restore);
        }
        assert_eq!(run(), 99, "detour restored on drop");
        assert_eq!(protection(stub), PAGE_EXECUTE_READ);

        // Panic safety: restoring happens on unwind too.
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            let Prep::Unhooked(_restore) = prepare_with(stub, || Some(clean)) else {
                panic!("expected Prep::Unhooked");
            };
            panic!("boom");
        }));
        assert!(panicked.is_err());
        assert_eq!(run(), 99, "detour restored after panic");
        assert_eq!(protection(stub), PAGE_EXECUTE_READ);

        // Failed clean-bytes lookup reports `Prep::Failed` without modifying the stub.
        assert!(matches!(prepare_with(stub, || None), Prep::Failed));
        assert!(matches!(prepare_with(stub, || Some(hooked)), Prep::Failed));
    }

    #[test]
    fn resolves_ntdll_exports_and_marks_write_denials() {
        assert!(ntdll_export(c"NtCreateThreadEx").is_some());
        assert!(ntdll_export(c"NtWriteVirtualMemory").is_some());
        assert!(ntdll_export(c"NoSuchExport").is_none());
        let marked = process::mark_os_error("cannot write to the process", io::Error::from_raw_os_error(5));
        assert!(process::marked(&marked, FailureKind::Protected), "{marked}");
    }

    #[test]
    fn ntstatus_access_denied_marks_protected() {
        let error = ntstatus_error("cannot start a thread in the process", 0xC0000022_u32 as i32);
        assert!(process::marked(&error, FailureKind::Protected), "{error}");
    }
}
