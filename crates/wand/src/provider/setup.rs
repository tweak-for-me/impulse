//! `model::Setup` for Wand: WebView2 and our copy of its trainer files.

use std::path::Path;

use blocking::unblock;
use futures::{FutureExt, channel::mpsc::UnboundedSender, future::BoxFuture, stream::BoxStream};
use model::{Elsewhere, Failure, FailureKind, Part, Ref, Step, channel};

use super::{Wand, send};
use crate::{
    browser,
    install::{self, files},
    texts::{PART_BROWSER, PART_BROWSER_ABOUT, PART_FILES, PART_FILES_ABOUT, PART_FILES_SITE, text},
};

const FILES: &str = "files";
const BROWSER: &str = "browser";
const SITE: &str = "https://wand.com";

impl model::Setup for Wand {
    fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        let folder = self.folder.clone();
        unblock(move || parts(folder.install().as_ref(), None)).boxed()
    }

    fn check(&self) -> BoxFuture<'static, Result<Vec<Part>, Failure>> {
        let (folder, dir) = (self.folder.clone(), self.data_dir.clone());
        unblock(move || {
            let latest = files::latest().map_err(|e| {
                let failure = Failure::from(e);
                log::warn!("Wand's files: {failure}");
                failure
            })?;
            let install = folder.install();
            // A real install updates itself.
            let newer = install.as_ref().filter(|install| files::newer(&dir, install, &latest)).map(|_| latest.label.clone());
            Ok(parts(install.as_ref(), newer))
        })
        .boxed()
    }

    fn get(&self, part: &Ref) -> BoxStream<'static, Step> {
        let (id, dir) = (part.id().to_owned(), self.data_dir.clone());
        channel(|tx| async move {
            let sender = tx.clone();
            let done = unblock(move || install_part(&id, &dir, &sender)).await;
            if let Err(e) = &done {
                log::warn!("setup: {e:#}");
            }
            send(&tx, Step::Done(done.map_err(Failure::from)));
        })
    }
}

/// Fetches and installs one part (blocking). A send that fails means nobody listens: the work stops, unless it is past
/// `Installing`.
fn install_part(id: &str, dir: &Path, tx: &UnboundedSender<Step>) -> anyhow::Result<()> {
    let progress = |done, total| tx.unbounded_send(Step::Progress { done, total }).is_ok();
    let installing = || tx.unbounded_send(Step::Installing).is_ok();
    match id {
        FILES => files::get(dir, &files::latest()?, |done, total| progress(done, Some(total)), installing).map(drop),
        BROWSER => browser::get(dir, progress, installing),
        _ => Err(anyhow::anyhow!("{id} is not a part of Wand").context(Failure::new(FailureKind::NotFound))),
    }
}

/// The browser, then the trainer files; `install` is the one in use, `newer` our copy's update.
fn parts(install: Option<&install::Install>, newer: Option<String>) -> Vec<Part> {
    let id = |id| Ref::new(&crate::source(), id);
    vec![
        Part {
            id: id(BROWSER),
            name: text(PART_BROWSER),
            about: text(PART_BROWSER_ABOUT),
            found: browser::found().map(model::Text::Plain),
            newer: None,
            elsewhere: None,
            get: true,
            optional: false,
        },
        Part {
            id: id(FILES),
            name: text(PART_FILES),
            about: text(PART_FILES_ABOUT),
            found: install.map(|install| model::Text::Plain(install.label())),
            newer: newer.map(model::Text::Plain),
            // Wand itself brings them, and its sign-in; it does not run under Wine.
            elsewhere: (!agent::wine()).then(|| Elsewhere { text: text(PART_FILES_SITE), url: SITE.to_owned() }),
            get: true,
            optional: false,
        },
    ]
}
