//! What the launchers record of the installed games.

use std::{fs, path::Path, time::Instant};

use model::{AppKind, Game, Install};

use crate::{
    matching::{ByStoreId, store_ids, store_key},
    paths::exists,
    registry,
    stores::{amazon, ea, epic, gog, rockstar, standalone, steam, ubisoft, xbox},
};

/// What the launchers record (`discover`).
pub(crate) struct Discovery {
    pub installs: Vec<Install>,
    /// Kept for a catalog's probe: one snapshot, so a family is either discovered or probed.
    packages: xbox::Packages,
    epic_listed: Vec<Install>,
}

/// Every app the launchers record, with no catalog (blocking: registry and file reads).
pub(crate) fn discover() -> Discovery {
    let packages = xbox::Packages::read();
    let locations = timed("uninstall locations", registry::install_locations);
    // An unclassified Epic entry must not take another launcher's folder without a catalog match.
    let (epic, epic_listed) = timed("epic", epic::apps).into_iter().partition(|install| install.kind == AppKind::Game);
    let installs = [
        timed("steam", || steam::apps(&locations)),
        epic,
        timed("gog", gog::apps),
        timed("ubisoft", ubisoft::apps),
        timed("xbox", || packages.apps(|_, gaming| gaming)),
        timed("rockstar", rockstar::apps),
        timed("amazon", amazon::apps),
        // Last: another launcher's copy of an EA game starts through that launcher.
        timed("ea", || ea::apps(&locations)),
    ];
    let installs = installs.into_iter().flatten().filter(installed).collect();
    Discovery { installs, packages, epic_listed }
}

// Uninstall records and manifests can outlive the folder.
pub(crate) fn installed(install: &Install) -> bool {
    let folder = |dir: &Path| dir.is_absolute() && exists(dir, fs::Metadata::is_dir);
    let present = folder(&install.location) || install.alternates.iter().any(|dir| folder(dir));
    if !present {
        log::debug!("{:?}: missing install folder {}", install.origin, install.location.display());
    }
    present
}

/// Installs that need a catalog record: non-Gaming Services packages, standalone and unclassified Epic apps.
pub(crate) fn probe(found: &Discovery, games: &[Game], by_store_id: &ByStoreId) -> Vec<Install> {
    let listed = |id: &str| by_store_id.contains_key(store_key(id).as_ref());
    let probed = [
        timed("xbox, listed", || found.packages.apps(|id, gaming| !gaming && listed(id))),
        timed("standalone", || standalone::apps(games)),
        timed("epic, listed", || found.epic_listed.iter().filter(|app| store_ids(app).any(|id| listed(id.as_str()))).cloned().collect()),
    ];
    probed.into_iter().flatten().filter(installed).collect()
}

/// One launcher's records, timed: a slow disk or a scanning antivirus shows in the log.
fn timed<T>(launcher: &str, apps: impl FnOnce() -> Vec<T>) -> Vec<T> {
    let started = Instant::now();
    let apps = apps();
    log::debug!("{launcher}: {} apps in {:?}", apps.len(), started.elapsed());
    apps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::found;

    #[test]
    fn a_stale_launcher_record_needs_a_folder_even_when_no_catalog_version_is_required() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::write(root.join("file"), []).unwrap();
        let mut app = found("steam:1", root.join("gone")).unwrap();
        assert!(!installed(&app));
        app.location = root.join("file");
        assert!(!installed(&app));
        app.location = root.to_owned();
        assert!(installed(&app));
    }

    /// Needs launchers installed: prints what this machine's discovery finds, and its time.
    #[test]
    #[ignore]
    fn this_machines_discovery() {
        let started = Instant::now();
        let found = discover();
        let took = started.elapsed();
        for install in &found.installs {
            println!("{:?} {:?} {:?} {:?} @ {}", install.origin, install.label, install.kind, install.exe, install.location.display());
        }
        println!("{} installs in {took:?}", found.installs.len());
    }
}
