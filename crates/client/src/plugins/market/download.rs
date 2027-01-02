//! A release brought here and read: checked against what its repository lists while it comes, then inspected as any
//! other pick. Nothing is installed by it.

use std::{
    cmp::Ordering,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::Context;
use fetch::{Refused, TooLong};
use model::{
    Approval, PluginOrigin, SourceId,
    market::{Archive, Listed, Release, later},
};
use semver::Version;
use sha2::{Digest, Sha256};

use super::{Address, Market, Problem, address::host, web::Status};
use crate::storage::{hex, random_hex};

/// Of a package no index lists; a plugin's own bounds are tighter.
const PACKAGE: u64 = 128 << 20;

/// A package waiting for the user's word.
#[derive(Debug)]
pub struct Package {
    /// What installing it grants.
    pub approval: Approval,
    pub(super) origin: PluginOrigin,
    pub(super) file: Brought,
}

/// A downloaded file, gone when nobody holds it.
#[derive(Debug)]
pub(super) struct Brought(pub PathBuf);

impl Drop for Brought {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Bytes here so far and in all, when that is known; `false` stops the download.
pub(super) type Progress<'a> = &'a mut dyn FnMut(u64, Option<u64>) -> bool;

impl Market {
    /// The plugin `id` from `address` (blocking): `version` of it, else the newest that runs here.
    pub(super) fn download(
        &self,
        address: &Address,
        id: &SourceId,
        version: Option<&Version>,
        progress: Progress,
    ) -> Result<Package, Problem> {
        let gone = || Problem::Missing { host: address.host().to_owned() };
        let copy = self.copy(address).ok_or_else(gone)?;
        let listed = id.plugin_id().and_then(|id| copy.listed(id)).ok_or_else(gone)?;
        let release = self.chosen(listed, version)?;
        let Some(archive) = &release.package else {
            let package = self.direct(address, id, listed, release, progress)?;
            // Asked for by its number: an older one would take an update back.
            if version.is_some() && later(&package.approval.version, &release.version.to_string()) != Ordering::Equal {
                return Err(Problem::Differs { host: address.host().to_owned() });
            }
            return Ok(package);
        };
        let missing = || Problem::Missing { host: host(&archive.url).into() };
        let file = self.save(&archive.url, Some(archive), progress)?.ok_or_else(missing)?;
        let package = self.package(file, id, listed, PluginOrigin::Repository { address: address.url().into() })?;
        if later(&package.approval.version, &release.version.to_string()) != Ordering::Equal {
            return Err(Problem::Differs { host: host(&archive.url).into() });
        }
        Ok(package)
    }

    fn chosen<'a>(&self, listed: &'a Listed, version: Option<&Version>) -> Result<&'a Release, Problem> {
        let best = self.here.best(listed);
        let release = match version {
            Some(version) => listed.releases.iter().find(|release| release.version == *version),
            // When none runs here, the newest says why.
            None => best.or(listed.releases.first()),
        };
        let release = release.ok_or_else(|| Problem::refused("no such version"))?;
        if let Some(withdrawn) = &release.withdrawn {
            return Err(Problem::Withdrawn(withdrawn.clone()));
        }
        self.here.admits(&release.needs, best.map(|release| release.version.clone()))?;
        Ok(release)
    }

    /// What installing `pick` would grant, if it runs here; `older`: a version that does.
    pub fn inspect(&self, pick: &Path, older: Option<Version>) -> Result<Approval, Problem> {
        let approval = self.host.inspect(pick).map_err(Problem::Refused)?;
        self.here.admits(&approval.needs, older)?;
        Ok(approval)
    }

    /// A plugin no index lists: its last release, else its files as they are now. A release that is behind the manifest
    /// gives way to them, or its update would be offered for ever.
    fn direct(&self, address: &Address, id: &SourceId, listed: &Listed, release: &Release, progress: Progress) -> Result<Package, Problem> {
        let zip = format!("{}.zip", listed.id);
        let places = match address.github() {
            Some((owner, name)) => vec![
                format!("https://github.com/{owner}/{name}/releases/latest/download/{zip}"),
                format!("https://github.com/{owner}/{name}/archive/HEAD.zip"),
            ],
            None => vec![address.beside(&zip)],
        };
        let mut behind = None;
        for place in &places {
            let Some(file) = self.save(place, None, progress)? else { continue };
            let package = self.package(file, id, listed, PluginOrigin::Direct { address: address.url().into() });
            match package {
                Ok(package) if later(&package.approval.version, &release.version.to_string()) == Ordering::Equal => return Ok(package),
                other => behind = Some(other),
            }
        }
        behind.unwrap_or_else(|| Err(Problem::Missing { host: address.host().to_owned() }))
    }

    fn package(&self, file: PathBuf, id: &SourceId, listed: &Listed, origin: PluginOrigin) -> Result<Package, Problem> {
        let file = Brought(file);
        let approval = self.inspect(&file.0, self.here.best(listed).map(|release| release.version.clone()))?;
        if approval.id != *id {
            return Err(Problem::refused("the package is another plugin"));
        }
        Ok(Package { approval, origin, file })
    }

    /// `url` in a file of its own in the plugins' cache, `None` when it is not there. `listed`: it must be that release's
    /// package, byte for byte.
    fn save(&self, url: &str, listed: Option<&Archive>, progress: Progress) -> Result<Option<PathBuf>, Problem> {
        let (total, most) = (listed.map(|archive| archive.size), listed.map_or(PACKAGE, |archive| archive.size));
        let mut staged = disk::stage(&self.dir).map_err(|e| Problem::written(e, &self.dir, most))?;
        Problem::room(&self.dir, total.unwrap_or_default())?;
        let (mut hash, mut done, mut stopped) = (Sha256::new(), 0, None);
        let saved = self.web.save(url, most, &mut |bytes| {
            let written = staged.write_all(bytes).context("the download not written");
            if let Err(error) = written {
                stopped = Some(Problem::written(error, &self.dir, most));
                anyhow::bail!("not written");
            }
            hash.update(bytes);
            done += bytes.len() as u64;
            anyhow::ensure!(progress(done, total), "cancelled");
            Ok(())
        });
        let host = || host(url).to_owned();
        match saved {
            Ok(false) => return Ok(None),
            Ok(true) => {}
            Err(_) if let Some(problem) = stopped => return Err(problem),
            Err(error) => {
                log::warn!("plugins: a package not downloaded: {error:#}");
                return Err(match error.downcast_ref::<Status>() {
                    Some(&Status(status)) => Problem::Server { host: host(), status, wait: None },
                    None if error.is::<TooLong>() && listed.is_some() => Problem::Differs { host: host() },
                    None if error.is::<TooLong>() => Problem::refused("a package past 128 MB"),
                    None if error.is::<Refused>() => Problem::refused("an address outside the web"),
                    None if done == 0 => Problem::Offline { host: host() },
                    None => Problem::Broken { host: host(), done, total },
                });
            }
        }
        if listed.is_some_and(|archive| done != archive.size || hex(&hash.finalize()) != archive.sha256) {
            return Err(Problem::Differs { host: host() });
        }
        let file = self.dir.join(format!("{}.zip", random_hex::<8>()));
        staged.publish(&file)?;
        Ok(Some(file))
    }

    /// Packages a crash left.
    pub(super) fn sweep(&self) {
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(".zip") || name.starts_with(disk::TEMP) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}
