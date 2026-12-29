//! Under Wine one of the game's own threads makes the thread we start there, inside a signal. If that comes in the middle of its
//! `malloc`, it waits for itself, and the game stands for good. So a thread is held for it that has no lock.

use std::{
    ffi::CStr,
    fs, thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use windows_sys::Win32::{
    Foundation::INVALID_HANDLE_VALUE,
    System::{
        Diagnostics::{
            Debug::{CONTEXT, CONTEXT_CONTROL_AMD64, CONTEXT_CONTROL_X86, GetThreadContext, WOW64_CONTEXT, Wow64GetThreadContext},
            ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next},
        },
        ProcessStatus::LIST_MODULES_32BIT,
        Threading::{GetProcessId, OpenThread, ResumeThread, SuspendThread, THREAD_GET_CONTEXT, THREAD_SUSPEND_RESUME},
    },
};

use super as inject;
use crate::{handle::Handle, process, unhook, wine};

/// A game may be in its driver with all its threads.
const WITHIN: Duration = Duration::from_secs(1);
/// Calls that only wait.
const WAITS: [&CStr; 5] =
    [c"NtWaitForSingleObject", c"NtWaitForMultipleObjects", c"NtWaitForAlertByThreadId", c"NtDelayExecution", c"NtRemoveIoCompletion"];
/// `CONTEXT_EXCEPTION_REQUEST`: whether the thread is in a system call. Wine before 10 does not say.
const ASK: u32 = 0x4000_0000;
const SAID: u32 = 0x8000_0000;
const IN_CALL: u32 = 0x1000_0000;

/// A thread that goes on once this is gone.
pub(super) struct Held(Handle);

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: the thread we stopped.
        unsafe { ResumeThread(self.0.0) };
    }
}

/// `None` on Windows, and where no such thread came in time.
pub(super) fn hold(process: &Handle) -> Option<Held> {
    if !wine() {
        return None;
    }
    // SAFETY: a live process handle opened with query rights.
    let pid = unsafe { GetProcessId(process.0) };
    let wow64 = process::wow64(process, pid).ok()?;
    let waits = waits(process, pid, wow64).unwrap_or_default();
    let started = Instant::now();
    while started.elapsed() < WITHIN {
        let held = threads(pid).ok()?.into_iter().find_map(|thread| Held::of(thread).filter(|held| held.is_free(wow64, &waits)));
        if held.is_some() {
            return held;
        }
        thread::sleep(Duration::from_millis(1));
    }
    None
}

impl Held {
    fn of(thread: u32) -> Option<Self> {
        // SAFETY: a plain call; a thread that ended fails it.
        let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT, 0, thread) };
        let thread = (!thread.is_null()).then(|| Handle(thread))?;
        // SAFETY: a live thread handle; one more `ResumeThread` undoes it.
        (unsafe { SuspendThread(thread.0) } != u32::MAX).then(|| Self(thread))
    }

    /// It runs the game's own code, or waits.
    fn is_free(&self, wow64: bool, waits: &[usize]) -> bool {
        #[repr(align(16))]
        #[derive(Default)]
        struct Aligned(CONTEXT);
        let mut context = Aligned::default();
        let mut x86 = WOW64_CONTEXT { ContextFlags: CONTEXT_CONTROL_X86 | ASK, ..Default::default() };
        context.0.ContextFlags = CONTEXT_CONTROL_AMD64 | ASK;
        // SAFETY: a thread we stopped, and local outputs, the first aligned as the call asks.
        let (read, flags, at, stub) = unsafe {
            if wow64 {
                (Wow64GetThreadContext(self.0.0, &mut x86), x86.ContextFlags, x86.Eip as usize, 16)
            } else {
                (GetThreadContext(self.0.0, &mut context.0), context.0.ContextFlags, context.0.Rip as usize, 32)
            }
        };
        read != 0 && (flags & (SAID | IN_CALL) == SAID || waits.iter().any(|&wait| (wait..wait + stub).contains(&at)))
    }
}

/// Where `WAITS` lie in the process.
fn waits(process: &Handle, pid: u32, wow64: bool) -> Result<Vec<usize>> {
    if !wow64 {
        // As kernel32, ntdll lies at one address in every x64 process.
        return Ok(WAITS.iter().filter_map(|name| Some(unhook::ntdll_export(name)?.1 as usize)).collect());
    }
    let base = inject::module_named(process, pid, LIST_MODULES_32BIT, "ntdll.dll")?.context("no 32-bit ntdll")?;
    let file = fs::read(inject::system_file(true, "ntdll.dll")?)?;
    Ok(WAITS.iter().filter_map(|name| Some(base + pe::export_slot_of(&file, name.to_str().ok()?)?.1 as usize)).collect())
}

fn threads(pid: u32) -> Result<Vec<u32>> {
    // SAFETY: a plain call, its result checked.
    let snapshot = Handle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) });
    ensure!(snapshot.0 != INVALID_HANDLE_VALUE, "cannot list the threads of process {pid}");
    let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
    let mut found = Vec::new();
    // SAFETY: a live snapshot, and an entry that says its size.
    let mut more = unsafe { Thread32First(snapshot.0, &mut entry) };
    while more != 0 {
        if entry.th32OwnerProcessID == pid {
            found.push(entry.th32ThreadID);
        }
        // SAFETY: as above.
        more = unsafe { Thread32Next(snapshot.0, &mut entry) };
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    /// `ping` waits for nearly all of its time.
    #[test]
    fn a_thread_that_waits_is_held_under_wine_alone() {
        for system in ["System32", "SysWOW64"] {
            let ping = format!(r"C:\Windows\{system}\PING.EXE");
            let mut ping = Command::new(ping).args(["-n", "30", "127.0.0.1"]).stdout(Stdio::null()).spawn().unwrap();
            thread::sleep(Duration::from_millis(500));
            let held = inject::open(ping.id()).map(|process| hold(&process).is_some());
            ping.kill().unwrap();
            ping.wait().unwrap();
            assert_eq!(held.unwrap(), wine(), "{system}");
        }
    }
}
