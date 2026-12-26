//! A shortcut's target, for a `.lnk` dropped where a game's executable is asked for.

use std::{
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr,
};

use anyhow::{Context, Result};
use windows::{
    Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, STGM_READ,
        },
        UI::Shell::{IShellLinkW, ShellLink},
    },
    core::{HSTRING, Interface},
};

/// The file the shortcut `link` points to, as kept in it: a target that moved is not searched for (blocking).
pub fn shortcut(link: &Path) -> Option<PathBuf> {
    // SAFETY: a plain call; when it succeeds it is balanced below, on this thread.
    let joined = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let target = target(link).inspect_err(|e| log::warn!("shortcut {}: {e:#}", link.display())).ok().flatten();
    if joined {
        // SAFETY: pairs with this thread's successful `CoInitializeEx` above.
        unsafe { CoUninitialize() };
    }
    target
}

fn target(link: &Path) -> Result<Option<PathBuf>> {
    // SAFETY: COM is joined on this thread; the object is released on drop.
    let shell: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.context("make a shell link")?;
    let file: IPersistFile = shell.cast().context("read a shell link")?;
    // SAFETY: the name lives through the call.
    unsafe { file.Load(&HSTRING::from(link.as_os_str()), STGM_READ) }.context("load")?;
    let mut path = [0u16; 1024];
    // SAFETY: the buffer is written up to its length; no find data is asked for.
    unsafe { shell.GetPath(&mut path, ptr::null_mut(), 0) }.context("its path")?;
    let len = path.iter().position(|&unit| unit == 0).unwrap_or(path.len());
    Ok((len > 0).then(|| OsString::from_wide(&path[..len]).into()))
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn a_shortcut_gives_its_target() {
        let (temp, exe) = (tempfile::tempdir().unwrap(), env::current_exe().unwrap());
        let dir = temp.path();
        let link = dir.join("game.lnk");
        // SAFETY: plain calls on this test's thread; the objects are released on drop.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).unwrap();
            let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            shell.SetPath(&HSTRING::from(exe.as_os_str())).unwrap();
            shell.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(link.as_os_str()), true).unwrap();
        }
        assert_eq!(shortcut(&link), Some(exe));
        assert_eq!(shortcut(&dir.join("none.lnk")), None);
    }
}
