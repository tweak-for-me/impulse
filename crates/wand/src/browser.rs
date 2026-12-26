//! WebView2, the browser the bridge runs in: found on this PC, or Microsoft's own installer, downloaded and run. Under Wine one
//! lies in the data folder for every prefix: each would need its own else, 1.3 GB and a minute or two.

use std::{
    env, fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};

use agent::Program;
use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::texts::{BROWSER_UNFINISHED, text};

/// Microsoft's "Evergreen Standalone Installer", x64; it redirects to their CDN.
const INSTALLER_URL: &str = "https://go.microsoft.com/fwlink/?linkid=2124701";
const DIR: &str = "webview2";
const INSTALLER: &str = "MicrosoftEdgeWebView2RuntimeInstallerX64.exe";
const PUBLISHERS: &[&str] = &["Microsoft Corporation"];
// The installer is about 294 MB.
const MAX_INSTALLER: u64 = 512 << 20;

/// The runtime's version on this PC.
pub fn found() -> Option<String> {
    wry::webview_version().ok()
}

/// What WebView2's loader takes a runtime's folder from, before an installed one.
const RUNTIME: &str = "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER";
const PROGRAM: &str = "msedgewebview2.exe";

/// Under Wine: points the loader to the shared runtime, if it is there. One installed in the prefix stays: a game's own launcher
/// may need it.
pub fn use_shared(data_dir: &Path) {
    if let Some((_, runtime)) = newest(&data_dir.join(DIR))
        && env::var_os(RUNTIME).is_none()
    {
        // SAFETY: on Windows the environment is safe to change beside other threads.
        unsafe { env::set_var(RUNTIME, runtime) };
    }
}

/// Moves the runtime we just installed in this prefix to the shared folder, by a copy where that is another drive.
fn share(data_dir: &Path) -> Result<()> {
    let microsoft = Path::new(&env::var_os("ProgramFiles(x86)").context("no Program Files")?).join("Microsoft");
    let (version, from) = newest(&microsoft.join(r"EdgeWebView\Application")).context("no runtime was installed")?;
    let to = data_dir.join(DIR).join(&version);
    if fs::rename(&from, &to).is_err() {
        // Whole or not there: a copy cut short is no runtime.
        let staged = data_dir.join(DIR).join(format!("{version}.part"));
        let _ = fs::remove_dir_all(&staged);
        copy(&from, &staged).and_then(|()| fs::rename(&staged, &to)).context("copy the runtime")?;
    }
    // The installer's second copy, its updater and what it left: over a gigabyte no one needs.
    for left in ["EdgeWebView", "EdgeCore", "EdgeUpdate"] {
        let _ = fs::remove_dir_all(microsoft.join(left));
    }
    // Its record too: a game's launcher that needs WebView2 would take it for installed.
    let _ = windows_registry::LOCAL_MACHINE.remove_tree(r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate");
    let _ = fs::remove_file(installer(data_dir));
    use_shared(data_dir);
    Ok(())
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let to = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

/// The newest whole runtime in `dir`: its version, the folder's name.
fn newest(dir: &Path) -> Option<(String, PathBuf)> {
    let runtimes = fs::read_dir(dir).ok()?.flatten().filter_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        let version = name.split('.').map(str::parse).collect::<Result<Vec<u32>, _>>().ok()?;
        entry.path().join(PROGRAM).is_file().then(|| (version, name, entry.path()))
    });
    runtimes.max().map(|(_, name, path)| (name, path))
}

/// Under Wine, lends Tahoma, the UI font, a stand-in where the prefix lacks it: Valve's Wine drops it from some
/// prefixes, and then WebView2's browser overflows its main thread's stack and never starts. Blocking.
pub fn lend_ui_font() {
    // Wine maps a replacement only for a family it lacks; Proton ships Arial.
    const STAND_INS: &[&str] = &["Arial", "Liberation Sans", "DejaVu Sans"];
    let key = windows_registry::CURRENT_USER.create(r"Software\Wine\Fonts\Replacements");
    let lent = key.and_then(|key| if key.get_type("Tahoma").is_ok() { Ok(()) } else { key.set_multi_string("Tahoma", STAND_INS) });
    if let Err(e) = lent {
        log::warn!("Tahoma's stand-in not set, WebView2 may not start: {e}");
    }
}

fn installer(data_dir: &Path) -> PathBuf {
    data_dir.join(DIR).join(INSTALLER)
}

/// Downloads Microsoft's installer (a kept one that is signed is used again) and runs it silently, not elevated: it then
/// installs for this user alone. `progress(done, total)` counts the download; `false` (nobody listens) stops it and
/// keeps nothing, and `installing` answering `false` stops before the installer runs. Blocking.
pub fn get(data_dir: &Path, progress: impl FnMut(u64, Option<u64>) -> bool, installing: impl FnOnce() -> bool) -> Result<()> {
    let path = installer(data_dir);
    let kept = Program::open(&path, PUBLISHERS).ok();
    let program = match kept {
        Some(program) => program,
        None => {
            download(INSTALLER_URL, &path, MAX_INSTALLER, progress)?;
            Program::open(&path, PUBLISHERS).map_err(|e| {
                // Not Microsoft's: never kept to be run later.
                let _ = fs::remove_file(&path);
                e.context(Failure::new(FailureKind::Refused))
            })?
        }
    };
    let ran = install(&program, installing);
    drop(program);
    // Under Wine it stays until the runtime is shared.
    if !agent::wine() {
        let _ = fs::remove_file(&path);
    }
    let version = ran?;
    log::info!("WebView2 {version} installed");
    if agent::wine()
        && let Err(e) = share(data_dir)
    {
        log::warn!("WebView2 stays in this prefix alone: {e:#}");
    }
    Ok(())
}

/// Runs the installer and returns the runtime's version.
fn install(program: &Program, installing: impl FnOnce() -> bool) -> Result<String> {
    ensure!(installing(), "nobody is waiting for the browser");
    let started = Command::new(program.path()).args(["/silent", "/install"]).creation_flags(CREATE_NO_WINDOW).status();
    let status = started.with_context(|| format!("cannot start {INSTALLER}"))?;
    log::debug!("WebView2 installer ended with {status}");
    found().ok_or_else(|| {
        let unfinished = Failure::new(FailureKind::Internal).saying(text(BROWSER_UNFINISHED));
        anyhow!("the WebView2 installer ended ({status}) and no runtime is there").context(unfinished)
    })
}

/// `url` streamed to `path` through a staged file, at most `limit` bytes. `progress` as in [`get`].
fn download(url: &str, path: &Path, limit: u64, progress: impl FnMut(u64, Option<u64>) -> bool) -> Result<()> {
    let mut staged = disk::stage(path.parent().unwrap_or(Path::new(""))).context("stage the installer")?;
    fetch::save(url, limit, &mut staged, progress).context("download the WebView2 installer")?;
    staged.publish(path)
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread::{self, JoinHandle},
    };

    use super::*;

    fn serve(body: Vec<u8>) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/installer.exe", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]).unwrap();
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            // The client may stop reading: a failed write is its business.
            let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
        });
        (url, server)
    }

    #[test]
    fn the_newest_whole_runtime_counts_and_a_copy_takes_every_folder() {
        let temp = tempfile::tempdir().unwrap();
        for (folder, whole) in
            [("99.0.1.2", true), ("158.0.4370.45", true), ("159.0.1.1", false), ("160.0.0.0.part", true), ("SetupMetrics", true)]
        {
            fs::create_dir_all(temp.path().join(folder).join("Locales")).unwrap();
            fs::write(temp.path().join(folder).join("Locales/en.pak"), folder).unwrap();
            if whole {
                fs::write(temp.path().join(folder).join(PROGRAM), "").unwrap();
            }
        }
        let (version, runtime) = newest(temp.path()).unwrap();
        assert_eq!(version, "158.0.4370.45");
        let to = temp.path().join("to");
        copy(&runtime, &to.join(&version)).unwrap();
        assert_eq!(newest(&to).unwrap().0, version);
        assert_eq!(fs::read_to_string(to.join(version).join("Locales/en.pak")).unwrap(), "158.0.4370.45");
        assert!(newest(&temp.path().join("none")).is_none());
    }

    #[test]
    fn the_installer_is_streamed_into_place_with_its_progress_and_stops_when_unwanted_or_too_big() {
        let body: Vec<u8> = (0..(2 << 20) + 10).map(|i| i as u8).collect();
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let path = dir.join(INSTALLER);
        let (url, server) = serve(body.clone());
        let mut seen = Vec::new();
        download(&url, &path, 1 << 30, |done, total| {
            seen.push((done, total));
            true
        })
        .unwrap();
        server.join().unwrap();
        let total = Some(body.len() as u64);
        assert!(seen.windows(2).all(|pair| pair[0].0 < pair[1].0), "{seen:?}");
        assert_eq!(seen.last(), Some(&(body.len() as u64, total)));
        assert_eq!(fs::read(&path).unwrap(), body);

        let other = dir.join("other.exe");
        let (url, server) = serve(body.clone());
        assert!(download(&url, &other, 1 << 30, |_, _| false).is_err());
        server.join().unwrap();
        let (url, server) = serve(body);
        assert!(download(&url, &other, 1000, |_, _| true).is_err(), "past the bound");
        server.join().unwrap();
        let names: Vec<_> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names, [INSTALLER], "nothing else is kept");
    }
}
