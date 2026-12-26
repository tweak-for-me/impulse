//! `model::Setup` for Wand: WebView2 and the versions of its trainer files, its own and our copies.

use std::path::Path;

use anyhow::anyhow;
use blocking::unblock;
use futures::{FutureExt, channel::mpsc::UnboundedSender, future::BoxFuture, stream::BoxStream};
use model::{Elsewhere, Failure, FailureKind, Part, Ref, Step, channel};

use super::{Wand, send};
use crate::{
    browser,
    install::{
        self, FILES, Install, files,
        folder::{Setting, State},
    },
    texts::{PART_BROWSER, PART_BROWSER_ABOUT, PART_FILES, PART_FILES_ABOUT, PART_FILES_OURS, PART_FILES_REAL, PART_FILES_SITE, text},
};

const BROWSER: &str = "browser";
const SITE: &str = "https://wand.com";

impl model::Setup for Wand {
    fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        let (folder, feed) = (self.folder.clone(), self.feed.lock().clone());
        unblock(move || parts(folder.state(&feed))).boxed()
    }

    fn check(&self) -> BoxFuture<'static, Result<(), Failure>> {
        let feed = self.feed.clone();
        unblock(move || {
            *feed.lock() = files::available().map_err(|e| {
                let failure = Failure::from(e);
                log::warn!("Wand's files: {failure}");
                failure
            })?;
            Ok(())
        })
        .boxed()
    }

    fn get(&self, part: &Ref, version: Option<&str>) -> BoxStream<'static, Step> {
        let (id, version) = (part.id().to_owned(), version.map(str::to_owned));
        let (folder, dir) = (self.folder.clone(), self.data_dir.clone());
        // Numbered now: a folder the user picks while it downloads stays picked.
        let call = if id == FILES { folder.call() } else { 0 };
        channel(|tx| async move {
            let sender = tx.clone();
            let done = unblock(move || match id.as_str() {
                FILES => use_files(&folder, call, &dir, version.as_deref(), &sender),
                BROWSER => browser::get(&dir, |done, total| progress(&sender, done, total), || installing(&sender)),
                _ => Err(anyhow!("{id} is not a part of Wand").context(Failure::new(FailureKind::NotFound))),
            })
            .await;
            if let Err(e) = &done {
                log::warn!("setup: {e:#}");
            }
            send(&tx, Step::Done(done.map_err(Failure::from)));
        })
    }

    fn remove(&self, _: &Ref, version: &str) -> BoxFuture<'static, Result<(), Failure>> {
        let (folder, dir, version) = (self.folder.clone(), self.data_dir.clone(), version.to_owned());
        unblock(move || {
            let state = folder.state(&[]);
            if state.ours && state.versions.iter().any(|known| known.used && known.label == version) {
                return Err(files::in_use());
            }
            files::remove(&dir, &version).map_err(|e| {
                log::warn!("Wand files {version} stay: {e:#}");
                Failure::from(e)
            })
        })
        .boxed()
    }
}

/// A send that fails means nobody listens: the work stops, unless it is past `Installing`.
fn progress(tx: &UnboundedSender<Step>, done: u64, total: Option<u64>) -> bool {
    tx.unbounded_send(Step::Progress { done, total }).is_ok()
}

fn installing(tx: &UnboundedSender<Step>) -> bool {
    tx.unbounded_send(Step::Installing).is_ok()
}

/// Puts `version` of the trainer files to use (blocking): an installed one as it is, one of ours downloaded first when
/// it is not here. The newest of ours is followed, an older one is kept to.
fn use_files(folder: &Setting, call: u64, dir: &Path, version: Option<&str>, tx: &UnboundedSender<Step>) -> anyhow::Result<()> {
    let missing = || anyhow!("no such version").context(Failure::new(FailureKind::NotFound));
    let named = |installs: Vec<Install>| installs.into_iter().find(|install| Some(install.label().as_str()) == version);
    if version.is_some() && !folder.state(&[]).ours {
        let real = named(install::installs()).ok_or_else(missing)?;
        folder.set(call, real.root().to_owned());
        return Ok(());
    }
    let ours = match named(files::kept(dir)) {
        Some(kept) => kept,
        None => {
            let newest_first = files::available()?;
            let wanted = newest_first.into_iter().find(|release| version.is_none_or(|version| release.label == version));
            let release = wanted.ok_or_else(missing)?;
            files::get(dir, &release, |done, total| progress(tx, done, Some(total)), || installing(tx))?
        }
    };
    // The first copy on a PC without Wand is no choice: a Wand installed later is what runs.
    if version.is_some() || folder.chose_ours() {
        let newest = files::kept(dir).first() == Some(&ours);
        folder.set(call, if newest { files::root(dir) } else { ours.root().to_owned() });
    }
    Ok(())
}

/// The browser, then the trainer files.
fn parts(files: State) -> Vec<Part> {
    let id = |id| Ref::new(&crate::source(), id);
    let State { install, ours, real, versions } = files;
    // An installed Wand updates itself.
    let newer = versions.first().filter(|newest| ours && install.is_some() && !newest.here).map(|newest| newest.label.clone());
    let about = match &install {
        None => PART_FILES_ABOUT,
        Some(_) if ours => PART_FILES_OURS,
        Some(_) => PART_FILES_REAL,
    };
    vec![
        Part {
            id: id(BROWSER),
            name: text(PART_BROWSER),
            about: text(PART_BROWSER_ABOUT),
            found: browser::found().map(model::Text::Plain),
            newer: None,
            versions: Vec::new(),
            elsewhere: None,
            get: true,
            optional: false,
        },
        Part {
            id: id(FILES),
            name: text(PART_FILES),
            about: text(about),
            found: install.map(|install| model::Text::Plain(install.label())),
            newer: newer.map(model::Text::Plain),
            versions,
            // Wand itself brings them, and its sign-in; it does not run under Wine.
            elsewhere: (!real && !agent::wine()).then(|| Elsewhere { text: text(PART_FILES_SITE), url: SITE.to_owned() }),
            get: true,
            optional: false,
        },
    ]
}
