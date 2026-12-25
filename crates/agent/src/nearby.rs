//! What ran where a search found no game, for the log: the search itself skips a process it cannot open.

use std::{
    mem,
    path::{Component, Path, PathBuf},
    ptr,
};

use anyhow::Result;
use model::{FailureKind, Rule};
use windows_sys::{
    Wdk::System::SystemInformation::NtQuerySystemInformation,
    Win32::{
        Foundation::{HANDLE, UNICODE_STRING},
        System::Threading::PROCESS_QUERY_LIMITED_INFORMATION,
    },
};

use crate::process;

/// `SystemProcessIdInformation`: a process's image path, asked without opening it.
const PROCESS_ID_INFORMATION: i32 = 88;

#[repr(C)]
struct ProcessIdInformation {
    pid: HANDLE,
    image: UNICODE_STRING,
}

#[derive(Debug, Default)]
pub struct Nearby {
    /// Programs running from the install's folders, or named as the game.
    pub open: Vec<PathBuf>,
    /// Matches of the rule that Windows does not let us open, without their drive.
    pub closed: Vec<PathBuf>,
}

/// What runs near `rule`'s game (blocking).
pub fn nearby(rule: &Rule) -> Result<Nearby> {
    let alternates = rule.alternates.iter().map(|folder| undriven(folder)).collect();
    let bare = Rule { location: undriven(&rule.location), alternates, ..rule.clone() };
    let mut near = Nearby::default();
    for pid in process::pids()? {
        match process::opened(pid) {
            Some((handle, process)) if !process::exited(&handle) => {
                near.open.extend(Some(process.path).filter(|path| rule.holds(path) || rule.matches(path)));
            }
            Some(_) => {}
            None if denied(pid) => near.closed.extend(image(pid).filter(|path| bare.matches(path))),
            None => {}
        }
    }
    Ok(near)
}

/// Whether Windows refuses to open `pid`, not that it is gone or its path unreadable.
fn denied(pid: u32) -> bool {
    process::open_pid(pid, PROCESS_QUERY_LIMITED_INFORMATION).is_err_and(|e| process::marked(&e, FailureKind::Protected))
}

/// `path` from its drive's root: the kernel names a volume, not its letter.
fn undriven(path: &Path) -> PathBuf {
    path.components().skip_while(|part| matches!(part, Component::Prefix(_))).collect()
}

/// The image path of `pid` from its volume's root; `None` for one that exited, or on Wine, which names no volume.
fn image(pid: u32) -> Option<PathBuf> {
    let mut name = vec![0u16; usize::from(u16::MAX / 2)];
    let image = UNICODE_STRING { Length: 0, MaximumLength: (name.len() * 2) as u16, Buffer: name.as_mut_ptr() };
    let mut asked = ProcessIdInformation { pid: pid as usize as HANDLE, image };
    let size = mem::size_of_val(&asked) as u32;
    // SAFETY: `asked` is the struct this class takes, its string points at `name`, and both outlive the call.
    let status = unsafe { NtQuerySystemInformation(PROCESS_ID_INFORMATION, (&raw mut asked).cast(), size, ptr::null_mut()) };
    let path = String::from_utf16_lossy(name.get(..usize::from(asked.image.Length) / 2).filter(|_| status >= 0)?);
    // `\Device\HarddiskVolume3\Games\g.exe`
    let inside = path.strip_prefix(r"\Device\")?.split_once('\\')?.1;
    Some(Path::new(r"\").join(inside))
}

#[cfg(test)]
mod tests {
    use std::{env, process::id, time::Duration};

    use model::{Pick, Target};

    use super::*;

    fn rule(image: Option<&str>, location: &Path) -> Rule {
        let target = Target { image: image.map(Into::into), minimum_age: Duration::ZERO, pick: Pick::Biggest, arguments: None };
        Rule { target, location: location.into(), alternates: Vec::new(), except: Vec::new() }
    }

    #[test]
    fn a_process_is_named_without_being_opened() {
        let me = env::current_exe().unwrap();
        assert_eq!(image(id()).unwrap(), undriven(&me));
        assert!(rule(None, &undriven(me.parent().unwrap())).matches(&image(id()).unwrap()), "by its folder too");
        assert_eq!(image(u32::MAX), None);
    }

    #[test]
    fn what_runs_in_the_folder_is_seen_when_the_game_is_not_there() {
        let me = env::current_exe().unwrap();
        let near = nearby(&rule(Some("not-running-anywhere.exe"), me.parent().unwrap())).unwrap();
        assert!(near.open.iter().any(|path| path.as_os_str().eq_ignore_ascii_case(&me)), "{near:?}");
        assert!(near.closed.is_empty(), "{near:?}");
    }

    #[test]
    fn a_system_process_is_named_whether_or_not_it_can_be_opened() {
        let near = nearby(&rule(Some("csrss.exe"), Path::new(r"C:\no-such-impulse-game"))).unwrap();
        assert!(!near.open.is_empty() || !near.closed.is_empty(), "{near:?}");
    }
}
