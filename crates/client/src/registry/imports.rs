use std::{path::PathBuf, sync::Arc};

use futures::{
    FutureExt, StreamExt,
    future::{self, BoxFuture},
    stream::{self, BoxStream},
};
use model::{Draft, Failure, FailureKind, ImportKind, ImportStep, Imported, Imports, Offer, Ref, SourceId};

use super::{Registry, Scope, unserved};

impl Registry {
    pub fn import_kinds(&self) -> Vec<(SourceId, ImportKind)> {
        self.every(|c| c.imports.as_ref()).iter().map(|source| (source.id(), source.kind())).collect()
    }

    /// Every importing source's trainers once each answered (a partial list would show some gone), then again after
    /// any change. A source added later is not in it: ask again on its `Change`.
    pub fn imported(&self) -> BoxStream<'static, Vec<Imported>> {
        let sources: Vec<(Arc<dyn Imports>, Scope)> = {
            let entries = self.entries.read();
            entries.iter().filter_map(|entry| Some((entry.capabilities.imports.clone()?, entry.scope.clone()))).collect()
        };
        if sources.is_empty() {
            return stream::iter([Vec::new()]).boxed();
        }
        let lists: Vec<Option<Vec<Imported>>> = vec![None; sources.len()];
        let each = sources.into_iter().enumerate().map(|(at, (source, scope))| scope.cut(source.imported()).map(move |list| (at, list)));
        stream::select_all(each)
            .scan(lists, |lists, (at, list): (usize, Vec<Imported>)| {
                lists[at] = Some(list);
                future::ready(Some(lists.iter().map(Option::as_deref).collect::<Option<Vec<_>>>().map(|all| all.concat())))
            })
            .filter_map(future::ready)
            .boxed()
    }

    /// Ends early, with no `Done`, when its source is turned off.
    pub fn import(&self, source: &SourceId, path: PathBuf) -> BoxStream<'static, ImportStep<Imported>> {
        self.imports(source, |source| source.import(path))
    }

    /// Send more paths while it runs. One file at a time, numbered from zero; drop the sender to finish.
    pub fn import_many(
        &self,
        source: &SourceId,
    ) -> (futures::channel::mpsc::UnboundedSender<PathBuf>, BoxStream<'static, (usize, ImportStep<Imported>)>) {
        let (send, paths) = futures::channel::mpsc::unbounded();
        let registration = self.route(source, |c| c.imports.as_ref());
        let source = source.clone();
        let steps = paths.enumerate().flat_map(move |(index, path)| {
            let stream =
                registration.as_ref().map(|(source, scope)| scope.cut(source.import(path))).unwrap_or_else(|| stream::empty().boxed());
            let mut done = false;
            let source = source.clone();
            stream.map(Some).chain(stream::once(future::ready(None))).filter_map(move |step| {
                // Its engine was turned off meanwhile, which says nothing about the file.
                let step = step.or_else(|| {
                    (!done).then(|| ImportStep::Done(Err(Failure { kind: FailureKind::Refused, ..unserved(source.as_str()) })))
                });
                done |= matches!(step, Some(ImportStep::Done(_)));
                future::ready(step.map(|step| (index, step)))
            })
        });
        (send, steps.boxed())
    }

    /// Like `import`, tied to this registration of the importing source.
    pub fn import_bytes(&self, source: &SourceId, name: String, bytes: Vec<u8>) -> BoxStream<'static, ImportStep<Imported>> {
        self.imports(source, |source| source.import_bytes(name, bytes))
    }

    /// Ends early, with no `Done`, when its source is turned off.
    pub fn check_import(&self, id: &Ref, path: PathBuf) -> BoxStream<'static, ImportStep<Draft>> {
        self.imports(id.source(), |source| source.check(id, path))
    }

    pub fn replace(&self, draft: Draft) -> BoxFuture<'static, Result<Imported, Failure>> {
        self.edit(&draft.id.clone(), |source| source.replace(draft))
    }

    pub fn rename(&self, id: &Ref, name: String) -> BoxFuture<'static, Result<(), Failure>> {
        self.edit(id, |source| source.rename(id, name))
    }
    pub fn delete(&self, offer: &Offer) -> BoxFuture<'static, Result<(), Failure>> {
        self.edit(&offer.id, |source| source.delete(offer))
    }

    pub async fn delete_many(&self, offers: &[Offer]) -> Vec<Result<(), Failure>> {
        let mut results = Vec::with_capacity(offers.len());
        for batch in offers.chunk_by(|a, b| a.id.source() == b.id.source()) {
            match self.route(batch[0].id.source(), |c| c.imports.as_ref()) {
                Some((source, _)) => results.extend(source.delete_many(batch).await),
                None => results.extend(batch.iter().map(|offer| Err(unserved(&offer.id)))),
            }
        }
        results
    }

    pub fn trust(&self, id: &Ref, revision: &str, trusted: bool) -> BoxFuture<'static, Result<(), Failure>> {
        self.edit(id, |source| source.trust(id, revision, trusted))
    }

    fn imports<T: Send + 'static>(
        &self,
        source: &SourceId,
        ask: impl FnOnce(&dyn Imports) -> BoxStream<'static, ImportStep<T>>,
    ) -> BoxStream<'static, ImportStep<T>> {
        match self.route(source, |c| c.imports.as_ref()) {
            Some((source, scope)) => scope.cut(ask(&*source)),
            None => stream::iter([ImportStep::Done(Err(unserved(source.as_str())))]).boxed(),
        }
    }

    fn edit<T: Send + 'static>(
        &self,
        id: &Ref,
        ask: impl FnOnce(&dyn Imports) -> BoxFuture<'static, Result<T, Failure>>,
    ) -> BoxFuture<'static, Result<T, Failure>> {
        match self.route(id.source(), |c| c.imports.as_ref()) {
            Some((source, _)) => ask(&*source),
            None => future::ready(Err(unserved(id))).boxed(),
        }
    }
}
