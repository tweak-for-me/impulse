//! The source: tables the user imports, their sheets, and the Cheat Engine they need.

#[cfg(test)]
mod tests;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result};
use blocking::unblock;
use futures::{
    FutureExt, StreamExt,
    future::BoxFuture,
    stream::{self, BoxStream},
};
use model::{Failure, FailureKind, Folder, ImportKind, Imported, Locale, Offer, Part, Ref, Snapshot, SourceId, Step, Text, Trainer};
use sha2::{Digest, Sha256};

use crate::{
    cheat_engine::CheatEngine,
    index::{Entry, Index},
    sheet, table,
    texts::{KIND, NAME, NOT_A_TABLE, text},
};

pub struct Tables {
    index: Arc<Index>,
    ce: Arc<CheatEngine>,
    /// An import was tried this session: CE is asked for though none was kept.
    wanted: Arc<AtomicBool>,
}

impl Tables {
    pub const SOURCE: &str = crate::SOURCE;

    /// Keeps its files under `root` (blocking: drops what no table names).
    pub fn new(root: &Path) -> Self {
        Self { index: Arc::new(Index::load(root)), ce: Arc::new(CheatEngine::load(root)), wanted: Arc::default() }
    }
}

impl model::Source for Tables {
    fn id(&self) -> SourceId {
        crate::source()
    }

    fn bundled(&self) -> bool {
        true
    }

    fn name(&self) -> Text {
        text(NAME)
    }
}

impl model::Trainers for Tables {
    fn trainer(&self, offer: &Offer, _: Option<u32>, _: &Locale, _: Option<&str>) -> BoxStream<'static, Snapshot<Trainer>> {
        sheet::trainer(self.index.clone(), self.ce.clone(), offer.id.id().to_owned())
    }
}

impl model::Imports for Tables {
    fn kind(&self) -> ImportKind {
        ImportKind { name: text(KIND), extensions: vec!["CT".into()] }
    }

    fn imported(&self) -> BoxStream<'static, Vec<Imported>> {
        self.index.watch().map(|entries| entries.iter().map(imported).collect()).boxed()
    }

    fn import(&self, path: PathBuf) -> BoxFuture<'static, Result<Imported, Failure>> {
        self.wanted.store(true, Ordering::Relaxed);
        let (index, ce) = (self.index.clone(), self.ce.clone());
        async move {
            import(index, ce, &path).await.map(|entry| imported(&entry)).map_err(|e| {
                log::warn!("table import: {e:#}");
                Failure::from(e)
            })
        }
        .boxed()
    }

    fn remove(&self, offer: &Ref) -> BoxFuture<'static, Result<(), Failure>> {
        let (index, id) = (self.index.clone(), offer.id().to_owned());
        unblock(move || index.remove(&id).map_err(Failure::from)).boxed()
    }
}

/// One part, Cheat Engine, listed once it is found or a table needs it (kept or tried): a user without tables is never
/// asked for it.
impl model::Setup for Tables {
    fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        let (index, ce, wanted) = (self.index.clone(), self.ce.clone(), self.wanted.load(Ordering::Relaxed));
        unblock(move || {
            let part = ce.part();
            (part.found.is_some() || wanted || !index.is_empty()).then_some(part).into_iter().collect()
        })
        .boxed()
    }

    fn check(&self) -> BoxFuture<'static, Result<Vec<Part>, Failure>> {
        self.parts().map(Ok).boxed()
    }

    fn get(&self, _: &Ref) -> BoxStream<'static, Step> {
        stream::iter([Step::Done(Err(Failure::new(FailureKind::Unsupported)))]).boxed()
    }
}

impl model::Folders for Tables {
    fn folders(&self) -> BoxFuture<'static, Vec<Folder>> {
        let ce = self.ce.clone();
        unblock(move || vec![ce.folder()]).boxed()
    }

    // One folder.
    fn set_folder(&self, _: &Ref, path: PathBuf) -> BoxFuture<'static, Folder> {
        let (ce, call) = (self.ce.clone(), self.ce.call());
        unblock(move || ce.set(call, path)).boxed()
    }
}

/// Kept only once CE read it; the same file twice is one table.
async fn import(index: Arc<Index>, ce: Arc<CheatEngine>, path: &Path) -> Result<Entry> {
    let (revision, xml, listed) = {
        let (index, file) = (index.clone(), path.to_owned());
        unblock(move || -> Result<_> {
            let bytes = fs::read(&file).with_context(|| format!("read {}", file.display()))?;
            let revision = format!("{:x}", Sha256::digest(&bytes));
            let not_a_table = || Failure::new(FailureKind::Unsupported).saying(text(NOT_A_TABLE));
            let xml = String::from_utf8(bytes).with_context(not_a_table)?;
            table::for_ce(&xml).with_context(not_a_table)?;
            Ok((revision.clone(), xml, index.with_revision(&revision)))
        })
        .await?
    };
    if let Some(listed) = listed {
        return Ok(listed);
    }
    let records = sheet::read(ce, &xml).await?;
    let name = path.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let entry = Entry { id: crate::random(), name, revision, cheats: sheet::cheats(&sheet::map(&records)) };
    unblock(move || index.add(entry, xml.as_bytes(), records)).await
}

fn imported(entry: &Entry) -> Imported {
    let id = Ref::new(&crate::source(), &entry.id);
    let offer = Offer { id, cheats: entry.cheats, builds: None, revision: Some(entry.revision.clone()) };
    Imported { offer, name: entry.name.clone() }
}
