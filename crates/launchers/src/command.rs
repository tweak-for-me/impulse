//! What the shell is handed to start a game, and the checks its parts go through.

use std::{
    ffi::{OsStr, OsString},
    io,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr,
};

use anyhow::{Result, bail, ensure};
use model::StoreId;
use windows_sys::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::w,
};

// ShellExecuteW's answer when no program handles a URI's scheme: that launcher is not installed.
const SE_ERR_NOASSOC: usize = 31;

/// What the shell is handed: a file or URI, its arguments, the folder it runs in.
#[derive(Debug, PartialEq)]
pub(crate) struct Command {
    pub target: OsString,
    pub params: Option<String>,
    pub dir: Option<PathBuf>,
}

impl Command {
    pub fn uri(uri: String) -> Self {
        Self { target: uri.into(), params: None, dir: None }
    }

    /// The launcher `exe` in its folder.
    pub fn launcher(dir: PathBuf, exe: &str, params: String) -> Self {
        Self { target: dir.join(exe).into(), params: Some(params), dir: Some(dir) }
    }

    /// `Ok(false)` when no program handles a URI's scheme.
    pub fn open(&self) -> Result<bool> {
        let wide = |text: &OsStr| text.encode_wide().chain([0]).collect::<Vec<u16>>();
        let target = wide(&self.target);
        let params = self.params.as_deref().map(|params| wide(OsStr::new(params)));
        let dir = self.dir.as_ref().map(|dir| wide(dir.as_os_str()));
        let (params_w, dir_w) = (params.as_ref().map_or(ptr::null(), |p| p.as_ptr()), dir.as_ref().map_or(ptr::null(), |d| d.as_ptr()));
        // SAFETY: the strings are NUL-terminated and outlive the call.
        let result = unsafe { ShellExecuteW(ptr::null_mut(), w!("open"), target.as_ptr(), params_w, dir_w, SW_SHOWNORMAL) } as usize;
        match result {
            SE_ERR_NOASSOC => Ok(false),
            // Values up to 32 are error codes.
            0..=32 => bail!("cannot open {}: {}", self.target.display(), io::Error::last_os_error()),
            _ => Ok(true),
        }
    }
}

/// A game to start through its store. The id comes from a local record: each store checks its own before it reaches a
/// URI or an argument.
pub(crate) struct Ask<'a> {
    pub id: &'a StoreId,
    pub location: &'a Path,
    /// The package application its source chose.
    pub app: Option<&'a str>,
    /// The trainer's for the game, remote text.
    pub arguments: Option<&'a str>,
}

impl Ask<'_> {
    pub fn plain_id(&self, extra: &[u8]) -> Result<&str> {
        let id = self.id.id();
        ensure!(plain(id, extra), "unexpected {} id '{id}'", self.id.store());
        Ok(id)
    }
}

/// The trainer's arguments as they reach a command line: remote text, so no control character.
pub(crate) fn passed(arguments: &str) -> Result<&str> {
    ensure!(!arguments.contains(char::is_control), "unexpected start arguments");
    Ok(arguments)
}

pub(crate) fn plain(value: &str, extra: &[u8]) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_alphanumeric() || extra.contains(&b))
}
