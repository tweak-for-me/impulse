//! The sources' capabilities, added in `app` and while the app runs (plugins): a `Ref` goes to the source it names.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError, RwLock},
};

use futures::{
    FutureExt, StreamExt,
    channel::{
        mpsc::{self, UnboundedReceiver, UnboundedSender},
        oneshot,
    },
    future::{self, BoxFuture, Shared},
    stream::{self, BoxStream},
};
use model::{
    AccountMap, AccountMaps, Accounts, Caches, Canvas, Downloads, Failure, FailureKind, Files, Folder, Folders, Form, Game, Games,
    ImportKind, Imported, Imports, Locale, Map, MapOffer, Maps, Offer, Overlays, Part, Process, Ref, Setup, SignIn, Snapshot, Source,
    SourceId, Step, Store, Text, Title, Titles, Trainer, TrainerVersion, Trainers,
};

/// One source's capabilities, added and removed together; each is that source's own.
#[derive(Default)]
pub struct Capabilities {
    pub accounts: Option<Arc<dyn Accounts>>,
    pub games: Option<Arc<dyn Games>>,
    pub trainers: Option<Arc<dyn Trainers>>,
    pub maps: Option<Arc<dyn Maps>>,
    pub account_maps: Option<Arc<dyn AccountMaps>>,
    pub titles: Option<Arc<dyn Titles>>,
    pub downloads: Option<Arc<dyn Downloads>>,
    pub folders: Option<Arc<dyn Folders>>,
    pub caches: Option<Arc<dyn Caches>>,
    pub overlays: Option<Arc<dyn Overlays>>,
    pub setup: Option<Arc<dyn Setup>>,
    pub imports: Option<Arc<dyn Imports>>,
}

impl Capabilities {
    fn sources(&self) -> impl Iterator<Item = &dyn Source> {
        let Self { accounts, games, trainers, maps, account_maps, titles, downloads, folders, caches, overlays, setup, imports } = self;
        let all: [Option<&dyn Source>; 12] = [
            accounts.as_deref().map(|source| source as _),
            games.as_deref().map(|source| source as _),
            trainers.as_deref().map(|source| source as _),
            maps.as_deref().map(|source| source as _),
            account_maps.as_deref().map(|source| source as _),
            titles.as_deref().map(|source| source as _),
            downloads.as_deref().map(|source| source as _),
            folders.as_deref().map(|source| source as _),
            caches.as_deref().map(|source| source as _),
            overlays.as_deref().map(|source| source as _),
            setup.as_deref().map(|source| source as _),
            imports.as_deref().map(|source| source as _),
        ];
        all.into_iter().flatten()
    }
}

/// A source came or went.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Added(SourceId),
    Removed(SourceId),
}

/// A registration: its streams end once it is removed, so nothing late of it passes, even after it is added again.
struct Entry {
    id: SourceId,
    name: Text,
    /// `None`: the app's own catalogs hold its messages.
    texts: Option<Files>,
    capabilities: Capabilities,
    // Dropped with the entry, which ends `ended`.
    _end: oneshot::Sender<()>,
    ended: Shared<oneshot::Receiver<()>>,
}

#[derive(Default)]
pub struct Registry {
    entries: RwLock<Vec<Entry>>,
    watchers: Mutex<Vec<UnboundedSender<Change>>>,
    consent: Consent,
}

/// Opened once, by `Registry::consent`.
struct Consent {
    open: Mutex<Option<oneshot::Sender<()>>>,
    opened: Shared<oneshot::Receiver<()>>,
}

impl Default for Consent {
    fn default() -> Self {
        let (open, opened) = oneshot::channel();
        Self { open: Mutex::new(Some(open)), opened: opened.shared() }
    }
}

impl Registry {
    /// A source already there is replaced.
    pub fn add(&self, capabilities: Capabilities) {
        let (id, name, texts) = {
            let mut sources = capabilities.sources();
            let first = sources.next().expect("a source with a capability");
            let id = first.id();
            assert!(sources.all(|source| source.id() == id), "{}: a capability of another source", id.as_str());
            (id, first.name(), (!first.bundled()).then(|| first.texts()))
        };
        let (end, ended) = oneshot::channel();
        let entry = Entry { id: id.clone(), name, texts, capabilities, _end: end, ended: ended.shared() };
        // Under one lock, so two adds of a source never both stay; the one replaced ends once the lock is let go.
        let replaced = {
            let mut entries = self.entries.write().unwrap_or_else(PoisonError::into_inner);
            let replaced = entries.iter().position(|known| known.id == id).map(|at| entries.remove(at));
            entries.push(entry);
            replaced
        };
        if replaced.is_some() {
            self.tell(Change::Removed(id.clone()));
        }
        self.tell(Change::Added(id));
    }

    /// Its streams end; the futures already given finish. Returns the removed capabilities, if any.
    pub fn remove(&self, id: &SourceId) -> Option<Capabilities> {
        let removed = {
            let mut entries = self.entries.write().unwrap_or_else(PoisonError::into_inner);
            entries.iter().position(|entry| entry.id == *id).map(|at| entries.remove(at))
        };
        if removed.is_some() {
            self.tell(Change::Removed(id.clone()));
        }
        removed.map(|entry| entry.capabilities)
    }

    /// Every change from now on.
    pub fn changes(&self) -> UnboundedReceiver<Change> {
        let (tx, rx) = mpsc::unbounded();
        self.watchers.lock().unwrap_or_else(PoisonError::into_inner).push(tx);
        rx
    }

    fn tell(&self, change: Change) {
        self.watchers.lock().unwrap_or_else(PoisonError::into_inner).retain(|tx| tx.unbounded_send(change.clone()).is_ok());
    }

    pub fn has(&self, id: &SourceId) -> bool {
        self.entries().iter().any(|entry| entry.id == *id)
    }

    /// The source has games, trainers or accounts: what a cleared cache of it may empty from the page.
    pub fn plays(&self, id: &SourceId) -> bool {
        self.entries().iter().any(|entry| {
            let c = &entry.capabilities;
            entry.id == *id && (c.games.is_some() || c.trainers.is_some() || c.accounts.is_some())
        })
    }

    /// What the user calls a source that is there.
    pub fn name(&self, id: &SourceId) -> Option<Text> {
        self.entries().iter().find(|entry| entry.id == *id).map(|entry| entry.name.clone())
    }

    /// What the user calls each source that has an account.
    pub fn account_names(&self) -> Vec<Text> {
        self.entries().iter().filter(|entry| entry.capabilities.accounts.is_some()).map(|entry| entry.name.clone()).collect()
    }

    /// Each source's catalogs, as they are now; `None` for one whose messages are the app's own.
    pub fn texts(&self) -> Vec<(SourceId, Option<Files>)> {
        self.entries().iter().map(|entry| (entry.id.clone(), entry.texts.clone())).collect()
    }

    /// The user agreed to the app's terms: the account's asks (`sign_in`, `log_in`, `trainer`, `map`) stop waiting.
    pub fn consent(&self) {
        if let Some(open) = self.consent.open.lock().unwrap_or_else(PoisonError::into_inner).take() {
            let _ = open.send(());
        }
    }

    /// `stream`, not polled before `consent`: a source's work starts as its stream is polled.
    fn agreed<T: Send + 'static>(&self, stream: BoxStream<'static, T>) -> BoxStream<'static, T> {
        let opened = self.consent.opened.clone();
        stream::once(async move { opened.await.ok().map(|()| stream) }).filter_map(future::ready).flatten().boxed()
    }

    /// The first source's account.
    pub fn sign_in(&self) -> BoxStream<'static, SignIn> {
        self.account(|source| source.sign_in())
    }

    /// The first source's sign-in form, if it has one.
    pub fn form(&self) -> Option<Form> {
        self.first(|c| c.accounts.as_ref()).and_then(|(source, _)| source.form())
    }

    /// The first source's sign-in through its form.
    pub fn log_in(&self, login: String, password: String) -> BoxStream<'static, SignIn> {
        self.account(|source| source.log_in(login, password))
    }

    /// The first source's catalog.
    pub fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>> {
        self.snapshot(None, |c| c.games.as_ref(), "games", |source| source.games())
    }

    /// `version`: a release the user chose from `versions`, in place of the one that fits `build`.
    pub fn trainer(
        &self,
        offer: &Offer,
        build: Option<u32>,
        locale: &Locale,
        version: Option<&str>,
    ) -> BoxStream<'static, Snapshot<Trainer>> {
        let trainer = self.snapshot(
            Some(offer.id.source()),
            |c| c.trainers.as_ref(),
            &offer.id,
            |source| source.trainer(offer, build, locale, version),
        );
        self.agreed(trainer)
    }

    /// The trainer's releases, newest first; none for a source that keeps no history.
    pub fn versions(&self, offer: &Offer, locale: &Locale) -> BoxFuture<'static, Result<Vec<TrainerVersion>, Failure>> {
        let routed = self.route(offer.id.source(), |c| c.trainers.as_ref());
        routed.map_or_else(|| future::ready(Err(unserved(&offer.id))).boxed(), |(source, _)| source.versions(offer, locale))
    }

    pub fn map(&self, offer: &MapOffer, locale: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        self.agreed(self.snapshot(Some(offer.id.source()), |c| c.maps.as_ref(), &offer.id, |source| source.map(offer, locale)))
    }

    pub fn refresh(&self, map: &Ref) {
        if let Some((source, _)) = self.route(map.source(), |c| c.maps.as_ref()) {
            source.refresh(map);
        }
    }

    /// What the user calls `source`, when it keeps the user's record of its maps in their account.
    pub fn account_maps_name(&self, source: &SourceId) -> Option<Text> {
        let entries = self.entries();
        entries.iter().find(|entry| entry.id == *source && entry.capabilities.account_maps.is_some()).map(|entry| entry.name.clone())
    }

    /// Asked once the user agreed to the sources' terms, as everything signed in is.
    pub fn account_map(&self, map: &Ref) -> BoxFuture<'static, Result<AccountMap, Failure>> {
        let Some((source, _)) = self.route(map.source(), |c| c.account_maps.as_ref()) else {
            return future::ready(Err(unserved(map))).boxed();
        };
        let (opened, map) = (self.consent.opened.clone(), map.clone());
        async move {
            opened.await.map_err(|_| unserved(&map))?;
            source.account_map(&map).await
        }
        .boxed()
    }

    pub fn titled(&self) -> Vec<SourceId> {
        self.entries().iter().filter(|entry| entry.capabilities.titles.is_some()).map(|entry| entry.id.clone()).collect()
    }

    pub fn titles(&self, source: &SourceId, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<Title>>> {
        self.snapshot(Some(source), |c| c.titles.as_ref(), source.as_str(), |titles| titles.titles(locale))
    }

    pub fn offers(&self, title: &Ref, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<MapOffer>>> {
        self.snapshot(Some(title.source()), |c| c.titles.as_ref(), title, |titles| titles.offers(title, locale))
    }

    /// Blocking: the game's source loads its overlay into `process`; `Unsupported` without one.
    pub fn enter(&self, game: &Ref, process: &Process) -> Result<Canvas, Failure> {
        let routed = self.route(game.source(), |c| c.overlays.as_ref());
        routed.map_or_else(|| Err(unserved(game)), |(source, _)| source.enter(game, process))
    }

    /// The bytes behind a URL a source gave, `<source>:...` (blocking).
    pub fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let routed = Ref::parse(url).and_then(|id| self.route(id.source(), |c| c.downloads.as_ref()));
        routed.map_or_else(|| Err(unserved(crate::media::safe_url(url))), |(source, _)| source.download(url))
    }

    /// Every source's.
    pub fn folders(&self) -> BoxFuture<'static, Vec<Folder>> {
        let all = future::join_all(self.every(|c| c.folders.as_ref()).iter().map(|source| source.folders()));
        all.map(|lists| lists.into_iter().flatten().collect()).boxed()
    }

    pub fn set_folder(&self, id: &Ref, path: PathBuf) -> BoxFuture<'static, Folder> {
        match self.route(id.source(), |c| c.folders.as_ref()) {
            Some((source, _)) => source.set_folder(id, path),
            None => {
                let (label, hint) = (Text::Plain(String::new()), Text::Plain(String::new()));
                let status = Err(unserved(id));
                let folder = Folder { id: id.clone(), label, hint, path: Some(path), status, choices: Vec::new(), selected: None };
                future::ready(folder).boxed()
            }
        }
    }

    /// Every source's.
    pub fn stores(&self) -> BoxFuture<'static, Vec<Store>> {
        let all = future::join_all(self.every(|c| c.caches.as_ref()).iter().map(|source| source.stores()));
        all.map(|lists| lists.into_iter().flatten().collect()).boxed()
    }

    pub fn clear(&self, id: &Ref) -> BoxFuture<'static, ()> {
        self.route(id.source(), |c| c.caches.as_ref()).map_or_else(|| future::ready(()).boxed(), |(source, _)| source.clear(id))
    }

    /// Every source's.
    pub fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        let all = future::join_all(self.every(|c| c.setup.as_ref()).iter().map(|source| source.parts()));
        all.map(|lists| lists.into_iter().flatten().collect()).boxed()
    }

    /// Every source's; the first failure fails it.
    pub fn check(&self) -> BoxFuture<'static, Result<Vec<Part>, Failure>> {
        let all = future::try_join_all(self.every(|c| c.setup.as_ref()).iter().map(|source| source.check()));
        all.map(|lists| Ok(lists?.into_iter().flatten().collect())).boxed()
    }

    pub fn get(&self, part: &Ref) -> BoxStream<'static, Step> {
        self.route(part.source(), |c| c.setup.as_ref())
            .map_or_else(|| stream::iter([Step::Done(Err(unserved(part)))]).boxed(), |(source, ended)| cut(source.get(part), ended))
    }

    /// What each source that imports takes, for a file picker.
    pub fn import_kinds(&self) -> Vec<(SourceId, ImportKind)> {
        self.every(|c| c.imports.as_ref()).iter().map(|source| (source.id(), source.kind())).collect()
    }

    /// Every importing source's trainers once each answered (a partial list would show some gone), then again after
    /// any change. A source added later is not in it: ask again on its `Change`.
    pub fn imported(&self) -> BoxStream<'static, Vec<Imported>> {
        let sources: Vec<(Arc<dyn Imports>, Ended)> = {
            let entries = self.entries();
            entries.iter().filter_map(|entry| Some((entry.capabilities.imports.clone()?, entry.ended.clone()))).collect()
        };
        if sources.is_empty() {
            return stream::iter([Vec::new()]).boxed();
        }
        let lists: Vec<Option<Vec<Imported>>> = vec![None; sources.len()];
        let each = sources.into_iter().enumerate().map(|(at, (source, ended))| cut(source.imported(), ended).map(move |list| (at, list)));
        stream::select_all(each)
            .scan(lists, |lists, (at, list): (usize, Vec<Imported>)| {
                lists[at] = Some(list);
                future::ready(Some(lists.iter().map(Option::as_deref).collect::<Option<Vec<_>>>().map(|all| all.concat())))
            })
            .filter_map(future::ready)
            .boxed()
    }

    pub fn import(&self, source: &SourceId, path: PathBuf) -> BoxFuture<'static, Result<Imported, Failure>> {
        let routed = self.route(source, |c| c.imports.as_ref());
        routed.map_or_else(|| future::ready(Err(unserved(source.as_str()))).boxed(), |(source, _)| source.import(path))
    }

    pub fn remove_import(&self, offer: &Ref) -> BoxFuture<'static, Result<(), Failure>> {
        let routed = self.route(offer.source(), |c| c.imports.as_ref());
        routed.map_or_else(|| future::ready(Err(unserved(offer))).boxed(), |(source, _)| source.remove(offer))
    }

    fn entries(&self) -> std::sync::RwLockReadGuard<'_, Vec<Entry>> {
        self.entries.read().unwrap_or_else(PoisonError::into_inner)
    }

    // The lock is let go before the source is asked: a source may take its time, or reach the registry itself.
    fn route<T: ?Sized>(&self, id: &SourceId, pick: impl Fn(&Capabilities) -> Option<&Arc<T>>) -> Option<(Arc<T>, Ended)> {
        let entries = self.entries();
        let entry = entries.iter().find(|entry| entry.id == *id)?;
        Some((pick(&entry.capabilities)?.clone(), entry.ended.clone()))
    }

    fn first<T: ?Sized>(&self, pick: impl Fn(&Capabilities) -> Option<&Arc<T>>) -> Option<(Arc<T>, Ended)> {
        let entries = self.entries();
        entries.iter().find_map(|entry| Some((pick(&entry.capabilities)?.clone(), entry.ended.clone())))
    }

    fn account(&self, ask: impl FnOnce(&dyn Accounts) -> BoxStream<'static, SignIn>) -> BoxStream<'static, SignIn> {
        self.first(|c| c.accounts.as_ref()).map_or_else(
            || stream::iter([SignIn::Failed(unserved("accounts"))]).boxed(),
            |(source, ended)| self.agreed(cut(ask(&*source), ended)),
        )
    }

    fn every<T: ?Sized>(&self, pick: impl Fn(&Capabilities) -> Option<&Arc<T>>) -> Vec<Arc<T>> {
        self.entries().iter().filter_map(|entry| pick(&entry.capabilities).cloned()).collect()
    }

    fn snapshot<S: ?Sized, T: Send + 'static>(
        &self,
        source: Option<&SourceId>,
        pick: impl Fn(&Capabilities) -> Option<&Arc<S>>,
        why: impl std::fmt::Display,
        ask: impl FnOnce(&S) -> BoxStream<'static, Snapshot<T>>,
    ) -> BoxStream<'static, Snapshot<T>> {
        let picked = match source {
            Some(id) => self.route(id, pick),
            None => self.first(pick),
        };
        picked.map_or_else(|| missing(why), |(source, ended)| cut(ask(&source), ended))
    }
}

type Ended = Shared<oneshot::Receiver<()>>;

/// Ends with its registration.
fn cut<T: Send + 'static>(stream: BoxStream<'static, T>, ended: Ended) -> BoxStream<'static, T> {
    stream.take_until(ended).boxed()
}

/// A fresh error for what no source serves.
fn missing<T: Send + 'static>(what: impl std::fmt::Display) -> BoxStream<'static, Snapshot<T>> {
    stream::iter([Snapshot::Fresh(Err(unserved(what)))]).boxed()
}

fn unserved(what: impl std::fmt::Display) -> Failure {
    Failure { detail: format!("no source for {what}"), ..Failure::new(FailureKind::Unsupported) }
}

#[cfg(test)]
mod tests;
