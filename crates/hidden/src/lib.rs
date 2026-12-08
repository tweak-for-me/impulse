//! A program on a desktop of its own: none of its windows reach the user's screen. It ends with its `Hidden`, and with
//! this process.

use std::{
    env,
    ffi::{OsStr, c_void},
    iter,
    os::windows::ffi::OsStrExt,
    path::Path,
    process,
    sync::atomic::{AtomicU32, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail};
use windows::{
    Win32::{
        Foundation::{CloseHandle, GENERIC_ALL, HANDLE, WAIT_TIMEOUT},
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JobObjectExtendedLimitInformation, SetInformationJobObject,
            },
            StationsAndDesktops::{CloseDesktop, CreateDesktopW, DESKTOP_CONTROL_FLAGS, HDESK},
            Threading::{
                CREATE_NEW_CONSOLE, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, PROCESS_INFORMATION, ResumeThread,
                STARTUPINFOW, TerminateProcess, WaitForSingleObject,
            },
        },
    },
    core::{PCWSTR, PWSTR},
};

pub struct Hidden {
    pid: u32,
    process: Owned,
    /// Kill on close: dropping it ends the program and what it started, as Windows does when this process goes.
    _job: Owned,
    _desktop: Desktop,
}

impl Hidden {
    /// Starts `exe` from its folder with this process's environment and `env` over it (blocking, a few ms). A console
    /// program gets its own console there, never ours.
    pub fn start(exe: &Path, env: &[(&str, &str)]) -> Result<Self> {
        // A desktop of its own: an open of one in use, or of one an earlier process of this pid left dying, may be denied.
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let mut name = wide(OsStr::new(&format!("impulse-{}-{now}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
        // SAFETY: `name` is NUL-terminated and outlives the call; no device, mode or attributes.
        let desktop = unsafe { CreateDesktopW(PCWSTR(name.as_ptr()), PCWSTR::null(), None, DESKTOP_CONTROL_FLAGS(0), GENERIC_ALL.0, None) };
        let desktop = Desktop(desktop.context("create the hidden desktop")?);
        // SAFETY: no attributes, no name.
        let job = Owned(unsafe { CreateJobObjectW(None, PCWSTR::null()) }.context("create a job")?);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = size_of_val(&limits) as u32;
        // SAFETY: `limits` is the structure the class names, `size` its size.
        unsafe { SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, (&raw const limits).cast::<c_void>(), size) }
            .context("make the job end with us")?;
        let startup = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, lpDesktop: PWSTR(name.as_mut_ptr()), ..Default::default() };
        let application = wide(exe.as_os_str());
        let mut command = wide(OsStr::new(&format!("\"{}\"", exe.display())));
        let environment = environment(env);
        let folder = exe.parent().map(|folder| wide(folder.as_os_str()));
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: every buffer is NUL-terminated (the environment block doubly) and outlives the call; the program
        // inherits no handle.
        unsafe {
            CreateProcessW(
                PCWSTR(application.as_ptr()),
                Some(PWSTR(command.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | CREATE_NEW_CONSOLE,
                Some(environment.as_ptr().cast()),
                folder.as_ref().map_or(PCWSTR::null(), |folder| PCWSTR(folder.as_ptr())),
                &startup,
                &mut started,
            )
        }
        .with_context(|| format!("start {}", exe.display()))?;
        let (process, thread) = (Owned(started.hProcess), Owned(started.hThread));
        // Suspended until it is in the job, so nothing it starts escapes it.
        // SAFETY: both handles are live and ours.
        if let Err(e) = unsafe { AssignProcessToJobObject(job.0, process.0) } {
            // SAFETY: the process handle is live; the program never ran.
            unsafe { TerminateProcess(process.0, 1) }.ok();
            return Err(e).context("put the program in its job");
        }
        // SAFETY: the thread handle is live; the job ends the process if this fails.
        if unsafe { ResumeThread(thread.0) } == u32::MAX {
            bail!("resume {}", exe.display());
        }
        Ok(Self { pid: started.dwProcessId, process, _job: job, _desktop: desktop })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    pub fn running(&self) -> bool {
        // SAFETY: the process handle is ours while `self` lives.
        unsafe { WaitForSingleObject(self.process.0, 0) == WAIT_TIMEOUT }
    }
}

/// This process's variables with `env` over them, as `CreateProcessW` reads them: `KEY=value` NUL-ended, one more NUL
/// at the end.
fn environment(env: &[(&str, &str)]) -> Vec<u16> {
    let ours = env::vars_os().filter(|(key, _)| !env.iter().any(|(name, _)| key.eq_ignore_ascii_case(name)));
    let given = env.iter().map(|(key, value)| ((*key).into(), (*value).into()));
    let mut block = Vec::new();
    for (key, value) in ours.chain(given) {
        let pair: std::ffi::OsString = [key, "=".into(), value].into_iter().collect();
        block.extend(wide(&pair));
    }
    block.push(0);
    block
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(iter::once(0)).collect()
}

struct Owned(HANDLE);

// SAFETY: a kernel handle is valid from any thread.
unsafe impl Send for Owned {}
// SAFETY: as above; only `WaitForSingleObject` reads it shared.
unsafe impl Sync for Owned {}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle came from the call that made it and is closed once.
        unsafe { CloseHandle(self.0) }.ok();
    }
}

struct Desktop(HDESK);

// SAFETY: a desktop handle is valid from any thread; it is only closed.
unsafe impl Send for Desktop {}
// SAFETY: as above.
unsafe impl Sync for Desktop {}

impl Drop for Desktop {
    fn drop(&mut self) {
        // SAFETY: from `CreateDesktopW`, closed once; Windows removes the desktop once no process uses it.
        unsafe { CloseDesktop(self.0) }.ok();
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::{
        Foundation::WAIT_OBJECT_0,
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE},
    };

    use super::*;

    #[test]
    fn the_program_ends_with_its_value() {
        let shell = env::var("ComSpec").unwrap_or_else(|_| r"C:\Windows\System32\cmd.exe".into());
        let hidden = Hidden::start(Path::new(&shell), &[("IMPULSE_TEST", "1")]).unwrap();
        assert!(hidden.running(), "a console program waits on its own console");
        // SAFETY: a plain open by pid; the handle is owned below.
        let process = Owned(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, hidden.pid()) }.unwrap());
        drop(hidden);
        // SAFETY: a live handle of ours.
        assert_eq!(unsafe { WaitForSingleObject(process.0, 5000) }, WAIT_OBJECT_0);
    }

    #[test]
    fn given_variables_replace_ours() {
        let path = env::var("PATH").unwrap();
        let block = String::from_utf16(&environment(&[("path", "x"), ("IMPULSE_CE_PORT", "1")])).unwrap();
        let pairs: Vec<&str> = block.split('\0').collect();
        assert!(pairs.contains(&"path=x") && pairs.contains(&"IMPULSE_CE_PORT=1"));
        assert!(!pairs.contains(&format!("PATH={path}").as_str()), "a name differing by case is the same variable");
        assert!(block.ends_with("\0\0"));
    }
}
