//! A program on a desktop of its own: none of its windows reach the user's screen. It ends with its `Hidden`, and with
//! this process.

use std::{
    env,
    ffi::{OsStr, OsString, c_void},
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
        Foundation::{GENERIC_ALL, HANDLE, WAIT_OBJECT_0},
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JobObjectExtendedLimitInformation, SetInformationJobObject,
            },
            StationsAndDesktops::{CreateDesktopW, DESKTOP_CONTROL_FLAGS, HDESK},
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetExitCodeProcess, PROCESS_INFORMATION,
                ResumeThread, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
            },
        },
    },
    core::{Owned, PCWSTR, PWSTR},
};

pub struct Hidden {
    pid: u32,
    /// Held open, so Windows gives `pid` to no other process while `self` lives.
    process: Owned<HANDLE>,
    /// Kill on close: dropping it ends the program and what it started, as Windows does when this process goes.
    _job: Owned<HANDLE>,
    _desktop: Owned<HDESK>,
}

// SAFETY: its handles are valid from any thread, and only waited on and closed.
unsafe impl Send for Hidden {}
// SAFETY: as above.
unsafe impl Sync for Hidden {}

impl Hidden {
    /// Starts `exe` from its folder with this process's environment and `env` over it (blocking, a few ms). A console
    /// program gets its own console with no window: Windows Terminal would show one on the user's desktop.
    pub fn start(exe: &Path, env: &[(&str, &str)]) -> Result<Self> {
        let (desktop, mut name) = desktop()?;
        let job = job()?;
        let started = create(exe, env, &mut name).with_context(|| format!("start {}", exe.display()))?;
        // SAFETY: both come from the start above, and nobody else closes them.
        let (process, thread) = unsafe { (Owned::new(started.hProcess), Owned::new(started.hThread)) };
        // Suspended until it is in the job, so nothing it starts escapes it.
        // SAFETY: both handles are live and ours.
        if let Err(e) = unsafe { AssignProcessToJobObject(*job, *process) } {
            // SAFETY: the process handle is live; the program never ran.
            unsafe { TerminateProcess(*process, 1) }.ok();
            return Err(e).context("put the program in its job");
        }
        // SAFETY: the thread handle is live; the job ends the process if this fails.
        if unsafe { ResumeThread(*thread) } == u32::MAX {
            bail!("resume {}", exe.display());
        }
        Ok(Self { pid: started.dwProcessId, process, _job: job, _desktop: desktop })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// `None` while it runs.
    pub fn exit_code(&self) -> Option<u32> {
        // Asked first: 259 (`STILL_ACTIVE`) is also a code a program may end with.
        // SAFETY: the process handle is live and ours.
        if unsafe { WaitForSingleObject(*self.process, 0) } != WAIT_OBJECT_0 {
            return None;
        }
        let mut code = 0;
        // SAFETY: as above; `code` outlives the call.
        unsafe { GetExitCodeProcess(*self.process, &mut code) }.ok()?;
        Some(code)
    }
}

/// A desktop of its own and its name: an open of one in use, or of one an earlier process of this pid left dying, may be
/// denied.
fn desktop() -> Result<(Owned<HDESK>, Vec<u16>)> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let name = wide(OsStr::new(&format!("impulse-{}-{now}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
    // SAFETY: `name` is NUL-terminated and outlives the call; no device, mode or attributes.
    let desktop = unsafe { CreateDesktopW(PCWSTR(name.as_ptr()), PCWSTR::null(), None, DESKTOP_CONTROL_FLAGS(0), GENERIC_ALL.0, None) };
    // SAFETY: made above, and nobody else's; Windows removes the desktop once no process uses it.
    Ok((unsafe { Owned::new(desktop.context("create the hidden desktop")?) }, name))
}

/// A job that ends what is in it once its handle closes.
fn job() -> Result<Owned<HANDLE>> {
    // SAFETY: no attributes, no name; nobody else closes the handle.
    let job = unsafe { Owned::new(CreateJobObjectW(None, PCWSTR::null()).context("create a job")?) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let size = size_of_val(&limits) as u32;
    // SAFETY: `limits` is the structure the class names, `size` its size.
    unsafe { SetInformationJobObject(*job, JobObjectExtendedLimitInformation, (&raw const limits).cast::<c_void>(), size) }
        .context("make the job end with us")?;
    Ok(job)
}

/// Starts `exe` suspended, on `desktop` (its NUL-ended name).
fn create(exe: &Path, env: &[(&str, &str)], desktop: &mut [u16]) -> windows::core::Result<PROCESS_INFORMATION> {
    let startup = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, lpDesktop: PWSTR(desktop.as_mut_ptr()), ..Default::default() };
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
            CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW,
            Some(environment.as_ptr().cast()),
            folder.as_ref().map_or(PCWSTR::null(), |folder| PCWSTR(folder.as_ptr())),
            &startup,
            &mut started,
        )
    }
    .map(|()| started)
}

/// This process's variables with `env` over them, as `CreateProcessW` reads them: `KEY=value` NUL-ended, one more NUL
/// at the end.
fn environment(env: &[(&str, &str)]) -> Vec<u16> {
    let ours = env::vars_os().filter(|(key, _)| !env.iter().any(|(name, _)| key.eq_ignore_ascii_case(name)));
    let given = env.iter().map(|(key, value)| ((*key).into(), (*value).into()));
    let mut block = Vec::new();
    for (key, value) in ours.chain(given) {
        let pair: OsString = [key, "=".into(), value].into_iter().collect();
        block.extend(wide(&pair));
    }
    block.push(0);
    block
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use windows::Win32::{
        Foundation::WAIT_TIMEOUT,
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE},
    };

    use super::*;

    #[test]
    fn the_program_ends_with_its_value() {
        let shell = env::var("ComSpec").unwrap_or_else(|_| r"C:\Windows\System32\cmd.exe".into());
        let hidden = Hidden::start(Path::new(&shell), &[("IMPULSE_TEST", "1")]).unwrap();
        // SAFETY: a plain open by pid, and nobody else closes the handle.
        let process = unsafe { Owned::new(OpenProcess(PROCESS_SYNCHRONIZE, false, hidden.pid()).unwrap()) };
        // SAFETY: a live handle of ours.
        assert_eq!(unsafe { WaitForSingleObject(*process, 0) }, WAIT_TIMEOUT, "a console program waits on its own console");
        assert_eq!(hidden.exit_code(), None);
        drop(hidden);
        // SAFETY: a live handle of ours.
        assert_eq!(unsafe { WaitForSingleObject(*process, 5000) }, WAIT_OBJECT_0);
    }

    #[test]
    fn an_ended_program_has_its_exit_code() {
        let root = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let hidden = Hidden::start(&Path::new(&root).join(r"System32\whoami.exe"), &[]).unwrap();
        // SAFETY: a plain open by pid, and nobody else closes the handle.
        let process = unsafe { Owned::new(OpenProcess(PROCESS_SYNCHRONIZE, false, hidden.pid()).unwrap()) };
        // SAFETY: a live handle of ours.
        assert_eq!(unsafe { WaitForSingleObject(*process, 5000) }, WAIT_OBJECT_0);
        assert_eq!(hidden.exit_code(), Some(0));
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
