//! What takes the user: an elevated PowerShell that lets a program in, and the page where the network's profile is
//! chosen.

use std::{
    mem,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use windows::{
    Win32::{
        Foundation::{ERROR_CANCELLED, WAIT_OBJECT_0},
        System::{
            SystemInformation::GetSystemDirectoryW,
            Threading::{GetExitCodeProcess, WaitForSingleObject},
        },
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW, ShellExecuteW},
            WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL},
        },
    },
    core::{HRESULT, HSTRING, Owned, PCWSTR, w},
};

/// The rule's name, as Windows Security lists it.
const RULE: &str = "Impulse remote panel";
/// UAC's prompt waits on the user; the script itself takes a few seconds.
const PATIENCE: Duration = Duration::from_secs(120);

/// Asks UAC to drop the inbound rules for `program` (a dismissed prompt's Block) and allow it in over TCP on private
/// and domain networks, never public ones; waits for it. `false`: the user declined.
pub fn allow(program: &Path) -> Result<bool> {
    let shell = HSTRING::from(system_dir()?.join(r"WindowsPowerShell\v1.0\powershell.exe").as_os_str());
    let parameters = HSTRING::from(format!("-NoProfile -NonInteractive -EncodedCommand {}", encoded(&script(program))));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(shell.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: the strings outlive the call; `info` carries its own size.
    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
            return Ok(false);
        }
        return Err(e).context("start PowerShell as administrator");
    }
    // SAFETY: the call's own handle, and nobody else's.
    let process = unsafe { Owned::new(info.hProcess) };
    // SAFETY: a live process handle, owned by `process`.
    if unsafe { WaitForSingleObject(*process, PATIENCE.as_millis() as u32) } != WAIT_OBJECT_0 {
        bail!("the firewall rule took too long");
    }
    let mut code = 0;
    // SAFETY: as above; the process has ended.
    unsafe { GetExitCodeProcess(*process, &mut code) }.context("read PowerShell's exit")?;
    match code {
        0 => Ok(true),
        code => bail!("the firewall rule was not added (exit {code})"),
    }
}

/// Windows' network page, where a network is made Private.
pub fn open_network_settings() -> Result<()> {
    // SAFETY: static NUL-terminated strings; no window owns the call.
    let opened = unsafe { ShellExecuteW(None, w!("open"), w!("ms-settings:network-status"), None, None, SW_SHOWNORMAL) };
    // Success is any value over 32.
    match opened.0 as usize > 32 {
        true => Ok(()),
        false => bail!("the network settings did not open"),
    }
}

/// The path comes in base64, so no character of it ends PowerShell's string.
fn script(program: &Path) -> String {
    let path = encoded(&program.to_string_lossy());
    format!(
        "$ErrorActionPreference = 'Stop'
$program = [Text.Encoding]::Unicode.GetString([Convert]::FromBase64String('{path}'))
Get-NetFirewallApplicationFilter | Where-Object {{ [Environment]::ExpandEnvironmentVariables($_.Program) -eq $program }} |
    Get-NetFirewallRule | Where-Object {{ $_.Direction -eq 'Inbound' }} | Remove-NetFirewallRule
New-NetFirewallRule -DisplayName '{RULE}' -Direction Inbound -Action Allow -Program $program -Protocol TCP -Profile Private,Domain | Out-Null"
    )
}

/// UTF-16LE in base64: what `-EncodedCommand` and `FromBase64String` read.
fn encoded(text: &str) -> String {
    STANDARD.encode(text.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>())
}

fn system_dir() -> Result<PathBuf> {
    let mut buffer = [0u16; 260];
    // SAFETY: the call writes within `buffer`.
    let written = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    match written {
        1.. if written < buffer.len() => Ok(String::from_utf16_lossy(&buffer[..written]).into()),
        _ => bail!("no system directory"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_reaches_powershell_whole() {
        let script = script(Path::new(r"C:\It's ‘quoted’\Impulse.exe"));
        assert!(!script.contains("quoted"), "only base64 carries it");
        assert_eq!(encoded("A'"), "QQAnAA==");
    }
}
