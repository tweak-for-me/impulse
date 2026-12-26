//! The source: tables the user imports, their sheets, and the Cheat Engine they need.

mod import;
#[cfg(test)]
mod tests;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use blocking::unblock;
use futures::{
    FutureExt, StreamExt,
    future::{self, BoxFuture},
    stream::BoxStream,
};
use model::{
    Code, Draft, Failure, Folder, ImportKind, ImportStep, Imported, Locale, Offer, Part, Ref, Snapshot, SourceId, Step, Text, Trainer,
    Trust,
};

use crate::{
    cheat_engine::{CheatEngine, PROGRAM},
    index::{Entry, Index},
    sheet,
    texts::{
        ENGINE, ENGINE_ABOUT, ENGINE_HINT, ENGINE_NEEDS, ENGINE_TAG, KIND, KIND_ABOUT, KIND_OFF, LUA_ABOUT, LUA_ABOUT_START, NAME,
        app_text, text,
    },
};

pub struct Tables {
    index: Arc<Index>,
    ce: Arc<CheatEngine>,
}

impl Tables {
    /// What the user turns on or off as an engine.
    pub fn engine() -> model::Engine {
        let (name, tag, hint, about) = (app_text(ENGINE), app_text(ENGINE_TAG), app_text(ENGINE_HINT), app_text(ENGINE_ABOUT));
        let (needs, provider) = (ENGINE_NEEDS.map(app_text).into(), Text::Plain(PROGRAM.into()));
        model::Engine { id: crate::engine(), source: crate::source(), name, provider, tag, hint, about, needs }
    }

    /// Keeps its files under `root` (blocking: drops what no table names).
    pub fn new(root: &Path) -> Self {
        Self { index: Arc::new(Index::load(root)), ce: Arc::new(CheatEngine::load(root)) }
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
        sheet::trainer(self.index.clone(), self.ce.clone(), offer.id.id().to_owned(), offer.revision.clone())
    }
}

impl model::Imports for Tables {
    fn kind(&self) -> ImportKind {
        ImportKind {
            name: text(KIND),
            extensions: vec!["CT".into()],
            engine: crate::engine(),
            about: Some(app_text(KIND_ABOUT)),
            off: Some(app_text(KIND_OFF)),
        }
    }

    fn imported(&self) -> BoxStream<'static, Vec<Imported>> {
        self.index.watch().map(|entries| entries.iter().map(imported).collect()).boxed()
    }

    fn import(&self, path: PathBuf) -> BoxStream<'static, ImportStep<Imported>> {
        import::import(self.index.clone(), self.ce.clone(), path)
    }

    fn check(&self, id: &Ref, path: PathBuf) -> BoxStream<'static, ImportStep<Draft>> {
        import::check(self.index.clone(), self.ce.clone(), id.id().to_owned(), path)
    }

    fn replace(&self, draft: Draft) -> BoxFuture<'static, Result<Imported, Failure>> {
        let index = self.index.clone();
        async move { import::replace(index, draft).await.map(|entry| imported(&entry)).map_err(|e| crate::failed("table replace", e)) }
            .boxed()
    }

    fn delete(&self, offer: &Offer) -> BoxFuture<'static, Result<(), Failure>> {
        let (index, id, revision) = (self.index.clone(), offer.id.id().to_owned(), offer.revision.clone());
        async move { unblock(move || index.remove(&id, revision.as_deref())).await.map_err(|e| crate::failed("table delete", e)) }.boxed()
    }

    fn trust(&self, id: &Ref, revision: &str, trusted: bool) -> BoxFuture<'static, Result<(), Failure>> {
        let (index, id, revision) = (self.index.clone(), id.id().to_owned(), revision.to_owned());
        async move { unblock(move || index.trust(&id, &revision, trusted)).await.map(drop).map_err(|e| crate::failed("table trust", e)) }
            .boxed()
    }
}

/// One part, Cheat Engine: the source exists only while its engine is on, so whoever turned it on is told where CE is.
impl model::Setup for Tables {
    fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        let ce = self.ce.clone();
        unblock(move || vec![ce.part()]).boxed()
    }

    // The version it installs is known without asking.
    fn check(&self) -> BoxFuture<'static, Result<(), Failure>> {
        future::ready(Ok(())).boxed()
    }

    /// CE's own installer; dropped before `Installing`, the download stops.
    fn get(&self, _: &Ref, _: Option<&str>) -> BoxStream<'static, Step> {
        let (ce, call) = (self.ce.clone(), self.ce.call());
        model::channel(|tx| {
            unblock(move || {
                let progress = |done, total| tx.unbounded_send(Step::Progress { done, total }).is_ok();
                let done = ce.get(call, progress, || tx.unbounded_send(Step::Installing).is_ok());
                let _ = tx.unbounded_send(Step::Done(done.map_err(|e| crate::failed("Cheat Engine setup", e))));
            })
        })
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

fn imported(entry: &Entry) -> Imported {
    let id = Ref::new(&crate::source(), &entry.id);
    let offer = Offer { id, engine: crate::engine(), cheats: entry.cheats, builds: None, revision: Some(entry.offered()), retired: false };
    let code = entry.has_lua().then(|| Code {
        cheats: entry.lua.clone(),
        trust: match entry.trusted {
            None => Trust::Unasked,
            Some(true) => Trust::Trusted,
            Some(false) => Trust::KeptOff,
        },
        about: text(if entry.script { LUA_ABOUT_START } else { LUA_ABOUT })
            .arg("count", entry.lua.len() as f64)
            .arg("name", entry.name.clone()),
    });
    Imported { offer, name: entry.name.clone(), file: entry.file.clone(), imported: entry.imported, code }
}
