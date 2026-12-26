//! CE's own installer, on the user's click: from CE's CDN, checked by digest and publisher, run silently without its
//! offers (`/ZBDIST`, as Chocolatey runs it). The site's link is an offers stub, so the release is pinned here.

use std::{fs, path::Path, process::Command};

use agent::Program;
use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind};
use sha2::{Digest, Sha256};

use crate::{
    Temporary,
    texts::{GET_CHANGED, GET_UNFINISHED, text},
};

const URL: &str = "https://d1dj9aohuk02ls.cloudfront.net/f/CheatEngine/2129/CheatEngine77.exe";
const SHA256: &str = "cf0f4b6002555677984233c95856683959be83a5def3dc12175a8296eb22676b";
/// What `URL` installs.
pub(super) const VERSION: [u16; 4] = [7, 7, 0, 0];
/// Where installers wait to run, one file per attempt.
pub(super) const DIR: &str = "ce-setup";
const PUBLISHERS: &[&str] = &["Cheat Engine EZ"];
/// It is about 35 MB.
const LIMIT: u64 = 64 << 20;

/// A checked installer, locked while it lives; its file goes with it.
pub(super) struct Installer {
    program: Program,
    // After `program`: unlocked first, then removed.
    _file: Temporary,
}

impl Installer {
    /// Downloads it into `dir`, then checks its publisher and digest (blocking). `progress` as `fetch::save`'s.
    pub(super) fn download(dir: &Path, progress: impl FnMut(u64, Option<u64>) -> bool) -> Result<Self> {
        let mut staged = disk::stage(dir).context("stage CE's installer")?;
        fetch::save(URL, LIMIT, &mut staged, progress).context("download CE's installer")?;
        let file = Temporary(dir.join(format!("{}.exe", crate::random())));
        staged.publish(&file.0)?;
        let program = Program::open(&file.0, PUBLISHERS).and_then(|program| {
            // Read through the lock: what is checked is what runs.
            let digest = format!("{:x}", Sha256::digest(fs::read(program.path())?));
            ensure!(digest == SHA256, "CE's installer does not match its digest");
            Ok(program)
        });
        let program = program.context(Failure::new(FailureKind::Refused).saying(text(GET_CHANGED)))?;
        Ok(Self { program, _file: file })
    }

    /// Runs it (blocking), `into` a folder other than its own choice: Inno Setup's loader asks UAC itself.
    pub(super) fn run(&self, into: Option<&Path>) -> Result<()> {
        let mut command = Command::new(self.program.path());
        command.args(["/VERYSILENT", "/ZBDIST", "/SUPPRESSMSGBOXES", "/NORESTART"]);
        if let Some(into) = into {
            command.arg(format!("/DIR={}", into.display()));
        }
        let ran = command.status();
        let status = ran.context("start CE's installer")?;
        if !status.success() {
            return Err(anyhow!("CE's installer ended with {status}").context(unfinished()));
        }
        Ok(())
    }
}

/// What an earlier session left, unless it still runs (blocking).
pub(super) fn sweep(dir: &Path) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let _ = fs::remove_file(entry.path());
    }
}

pub(super) fn unfinished() -> Failure {
    Failure::new(FailureKind::Internal).saying(text(GET_UNFINISHED))
}
