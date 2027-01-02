use std::{
    env,
    io::{self, Read, Write},
    os::windows::process::CommandExt,
    process::{self, Command, Stdio},
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use overlay_shader::safe;
use windows::{
    Win32::System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject,
        },
        Threading::{CREATE_NO_WINDOW, GetCurrentProcess},
    },
    core::{Owned, PCWSTR},
};

const ARG: &str = "--compile-layer";
pub(super) const TIME: Duration = Duration::from_secs(3);

pub(super) fn run(text: &str, mode: u8) -> Result<Vec<u8>> {
    let mut child = Command::new(env::current_exe()?)
        .arg(ARG)
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("line 1: cannot start the shader compiler")?;
    if let Some(mut pipe) = child.stdin.take() {
        let _ = pipe.write_all(&[mode]).and_then(|()| pipe.write_all(text.as_bytes()));
    }
    let out = child.wait_with_output()?;
    if out.status.code() == Some(124) {
        bail!("line 1: compilation took over three seconds; simplify the shader");
    }
    if !out.status.success() {
        bail!("line 1: compiler stopped; reduce the size of the shader");
    }
    if out.stdout.is_empty() {
        let message = String::from_utf8_lossy(&out.stderr);
        bail!("{message}");
    }
    Ok(out.stdout)
}

/// Dispatch before opening the app or its data. Only the worker process ever loads untrusted text into the compilers.
#[expect(clippy::exit, reason = "only the disposable compiler process")]
pub fn serve(body: &str) -> bool {
    if env::args_os().nth(1).as_deref() != Some(ARG.as_ref()) {
        return false;
    }
    thread::spawn(|| {
        thread::sleep(TIME);
        process::exit(124);
    });
    if let Err(e) = worker(body) {
        let _ = write!(io::stderr(), "{e:.600}");
    }
    true
}

fn worker(body: &str) -> Result<()> {
    // SAFETY: an unnamed job owned by this compiler process.
    let job = unsafe { Owned::new(CreateJobObjectW(None, PCWSTR::null())?) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION { ProcessMemoryLimit: 256 << 20, ..Default::default() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
    // SAFETY: a live job and its corresponding structure and size.
    unsafe { SetInformationJobObject(*job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32)? };
    // SAFETY: the job and this process live through the assignment.
    unsafe { AssignProcessToJobObject(*job, GetCurrentProcess())? };
    let mut input = io::stdin().lock();
    let mut mode = [0];
    input.read_exact(&mut mode)?;
    let mut source = String::new();
    input.take(safe::MAX_TEXT as u64 + 1).read_to_string(&mut source)?;
    let code = if mode[0] == super::BODY {
        safe::marks(&source, body).map(|shader| shader.bytes().to_vec())
    } else {
        super::compile(&source, mode[0] != 0)
    };
    let code = code.map_err(anyhow::Error::msg)?;
    ensure!(code.len() <= super::MAX_CODE, "line 1: the compiled shader is over 1 MB; simplify it");
    Ok(io::stdout().write_all(&code)?)
}
