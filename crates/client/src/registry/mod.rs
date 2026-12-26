//! The sources' capabilities, added in `app` and while the app runs (plugins): a `Ref` goes to the source it names.

mod scope;
#[cfg(test)]
mod tests;

use std::{fmt::Display, path::PathBuf, sync::Arc};

use futures::{
    FutureExt, StreamExt,
    channel::{
        mpsc::{self, UnboundedReceiver, UnboundedSender},
        oneshot,
    },
    future::{self, BoxFuture},
    stream::{self, BoxStream},
};
use model::{
    AccountMap, AccountMaps, Accounts, Caches, Downloads, Draft, Failure, FailureKind, Files, Folder, Folders, Form, Game, Games,
    ImportKind, ImportStep, Imported, Imports, Locale, Map, MapOffer, Maps, Offer, Part, Ref, Setup, SignIn, Snapshot, Source, SourceId,
    Step, Store, Text, Title, Titles, Trainer, TrainerVersion, Trainers,
};
use parking_lot::{Mutex, RwLock};
use scope::{Consents, Scope};

/// How a stream is held to its registration: `Scope::cut` or `Scope::agreed`.
type Wrap<T> = fn(&Scope, BoxStream<'static, T>) -> BoxStream<'static, T>;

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
    pub setup: Option<Arc<dyn Setup>>,
    pub imports: Option<Arc<dyn Imports>>,
}

impl Capabilities {
    fn sources(&self) -> impl Iterator<Item = &dyn Source> {
        let Self { accounts, games, trainers, maps, account_maps, titles, downloads, folders, caches, setup, imports } = self;
        let all: [Option<&dyn Source>; 11] = [
            accounts.as_deref().map(|source| source as _),
            games.as_deref().map(|source| source as _),
            trainers.as_deref().map(|source| source as _),
            maps.as_deref().map(|source| source as _),
            account_maps.as_deref().map(|source| source as _),
            titles.as_deref().map(|source| source as _),
            downloads.as_deref().map(|source| source as _),
            folders.as_deref().map(|source| source as _),
            caches.as_deref().map(|source| source as _),
            setup.as_deref().map(|source| source as _),
            imports.as_deref().map(|source| source as _),
        ];
        all.into_iter().flatten()
    }
}

/// A source came or went.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub source: SourceId,
    pub added: bool,
    /// As `Registry::plays`: told here, as a source gone cannot be asked.
    pub plays: bool,
}

/// A registration: its streams end once it is removed, so nothing late of it passes, even after it is added again.
struct Entry {
    id: SourceId,
    name: Text,
    /// `None`: the app's own catalogs hold its messages.
    texts: Option<Files>,
    capabilities: Capabilities,
    // Dropped with the entry, which ends `scope`.
    _end: oneshot::Sender<()>,
    scope: Scope,
}

#[derive(Default)]
pub struct Registry {
    entries: RwLock<Vec<Entry>>,
    watchers: Mutex<Vec<UnboundedSender<Change>>>,
    consents: Consents,
}

impl Registry {
    /// A source already there is replaced.
    pub(crate) fn add(&self, capabilities: Capabilities) {
        let (id, name, texts) = {
            let mut sources = capabilities.sources();
            let first = sources.next().expect("a source with a capability");
            let id = first.id();
            assert!(sources.all(|source| source.id() == id), "{}: a capability of another source", id.as_str());
            (id, first.name(), (!first.bundled()).then(|| first.texts()))
        };
        let (end, ended) = oneshot::channel();
        let playing = plays(&capabilities);
        let account = capabilities.accounts.is_some().then_some(&id);
        let scope = Scope::new(ended.shared(), account, &self.consents);
        let entry = Entry { id: id.clone(), name, texts, capabilities, _end: end, scope };
        // Under one lock, so two adds of a source never both stay; the one replaced ends once the lock is let go.
        let replaced = {
            let mut entries = self.entries.write();
            let replaced = entries.iter().position(|known| known.id == id).map(|at| entries.remove(at));
            entries.push(entry);
            replaced
        };
        if let Some(replaced) = replaced {
            let played = plays(&replaced.capabilities);
            // Ended before it is told: no one who heard of it gets a late item from it.
            drop(replaced);
            self.tell(Change { source: id.clone(), added: false, plays: played });
        }
        self.tell(Change { source: id, added: true, plays: playing });
    }

    /// Its streams end; the futures already given finish. Returns the removed capabilities, if any.
    pub(crate) fn remove(&self, id: &SourceId) -> Option<Capabilities> {
        let removed = {
            let mut entries = self.entries.write();
            entries.iter().position(|entry| entry.id == *id).map(|at| entries.remove(at))
        };
        let Entry { capabilities, _end: end, .. } = removed?;
        drop(end);
        self.tell(Change { source: id.clone(), added: false, plays: plays(&capabilities) });
        Some(capabilities)
    }

    /// Every change from now on.
    pub fn changes(&self) -> UnboundedReceiver<Change> {
        let (tx, rx) = mpsc::unbounded();
        self.watchers.lock().push(tx);
        rx
    }

    fn tell(&self, change: Change) {
        self.watchers.lock().retain(|tx| tx.unbounded_send(change.clone()).is_ok());
    }

    pub fn has(&self, id: &SourceId) -> bool {
        self.entries.read().iter().any(|entry| entry.id == *id)
    }

    /// The source has games, trainers or accounts: what a cleared cache of it may empty from the page.
    pub fn plays(&self, id: &SourceId) -> bool {
        self.entries.read().iter().any(|entry| entry.id == *id && plays(&entry.capabilities))
    }

    /// What the user calls a source that is there.
    pub fn name(&self, id: &SourceId) -> Option<Text> {
        self.entries.read().iter().find(|entry| entry.id == *id).map(|entry| entry.name.clone())
    }

    /// Each source that has an account, and what the user calls it.
    pub fn account_sources(&self) -> Vec<(SourceId, Text)> {
        let entries = self.entries.read();
        entries.iter().filter(|entry| entry.capabilities.accounts.is_some()).map(|entry| (entry.id.clone(), entry.name.clone())).collect()
    }

    /// Each source's catalogs, as they are now; `None` for one whose messages are the app's own.
    pub fn texts(&self) -> Vec<(SourceId, Option<Files>)> {
        self.entries.read().iter().map(|entry| (entry.id.clone(), entry.texts.clone())).collect()
    }

    /// The user agreed to `source`'s account terms, kept across its registrations: what an account source is asked
    /// (`sign_in`, `log_in`, `trainer`, `versions`, `map`, `account_map`) waits for it. A source with no account waits
    /// for nothing.
    pub fn consent(&self, source: &SourceId) {
        self.consents.open(source);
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

    /// The first source's app's session on this PC.
    pub fn adopt(&self) -> BoxStream<'static, SignIn> {
        self.account(|source| source.adopt())
    }

    pub fn sign_out(&self) -> BoxFuture<'static, Result<(), Failure>> {
        let source = self.first(|c| c.accounts.as_ref());
        source.map_or_else(|| future::ready(Err(unserved("accounts"))).boxed(), |(source, _)| source.sign_out())
    }

    /// The first source's catalog.
    pub fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>> {
        self.snapshot(Scope::cut, None, |c| c.games.as_ref(), "games", |source| source.games())
    }

    /// `version`: a release the user chose from `versions`, in place of the one that fits `build`.
    pub fn trainer(
        &self,
        offer: &Offer,
        build: Option<u32>,
        locale: &Locale,
        version: Option<&str>,
    ) -> BoxStream<'static, Snapshot<Trainer>> {
        self.snapshot(
            Scope::agreed,
            Some(offer.id.source()),
            |c| c.trainers.as_ref(),
            &offer.id,
            |source| source.trainer(offer, build, locale, version),
        )
    }

    /// The trainer's releases, newest first; none for a source that keeps no history.
    pub fn versions(&self, offer: &Offer, locale: &Locale) -> BoxFuture<'static, Result<Vec<TrainerVersion>, Failure>> {
        let Some((source, scope)) = self.route(offer.id.source(), |c| c.trainers.as_ref()) else {
            return future::ready(Err(unserved(&offer.id))).boxed();
        };
        let (offer, locale) = (offer.clone(), locale.clone());
        scope.agreed_once(unserved(&offer.id), move || source.versions(&offer, &locale))
    }

    pub fn map(&self, offer: &MapOffer, locale: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        self.snapshot(Scope::agreed, Some(offer.id.source()), |c| c.maps.as_ref(), &offer.id, |source| source.map(offer, locale))
    }

    pub fn refresh(&self, map: &Ref) {
        if let Some((source, _)) = self.route(map.source(), |c| c.maps.as_ref()) {
            source.refresh(map);
        }
    }

    /// What the user calls `source`, when it keeps the user's record of its maps in their account.
    pub fn account_maps_name(&self, source: &SourceId) -> Option<Text> {
        let entries = self.entries.read();
        entries.iter().find(|entry| entry.id == *source && entry.capabilities.account_maps.is_some()).map(|entry| entry.name.clone())
    }

    /// Asked once the user agreed to the sources' terms, as everything signed in is.
    pub fn account_map(&self, map: &Ref) -> BoxFuture<'static, Result<AccountMap, Failure>> {
        let Some((source, scope)) = self.route(map.source(), |c| c.account_maps.as_ref()) else {
            return future::ready(Err(unserved(map))).boxed();
        };
        let map = map.clone();
        scope.agreed_once(unserved(&map), move || source.account_map(&map))
    }

    pub fn titled(&self) -> Vec<SourceId> {
        self.entries.read().iter().filter(|entry| entry.capabilities.titles.is_some()).map(|entry| entry.id.clone()).collect()
    }

    pub fn titles(&self, source: &SourceId, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<Title>>> {
        self.snapshot(Scope::cut, Some(source), |c| c.titles.as_ref(), source.as_str(), |titles| titles.titles(locale))
    }

    pub fn offers(&self, title: &Ref, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<MapOffer>>> {
        self.snapshot(Scope::cut, Some(title.source()), |c| c.titles.as_ref(), title, |titles| titles.offers(title, locale))
    }

    /// The bytes behind a URL a source gave, `<source>:...` (blocking).
    pub(crate) fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let routed = Ref::parse(url).and_then(|id| self.route(id.source(), |c| c.downloads.as_ref()));
        routed.map_or_else(|| Err(unserved(crate::media::safe_url(url))), |(source, _)| source.download(url))
    }

    /// Every source's.
    pub fn folders(&self) -> BoxFuture<'static, Vec<Folder>> {
        self.gather(|c| c.folders.as_ref(), |source| source.folders())
    }

    pub fn set_folder(&self, id: &Ref, path: PathBuf) -> BoxFuture<'static, Folder> {
        match self.route(id.source(), |c| c.folders.as_ref()) {
            Some((source, _)) => source.set_folder(id, path),
            None => {
                let (label, hint) = (Text::Plain(String::new()), Text::Plain(String::new()));
                let status = Err(unserved(id));
                let folder = Folder {
                    id: id.clone(),
                    part: id.clone(),
                    label,
                    hint,
                    path: Some(path),
                    name: None,
                    status,
                    choices: Vec::new(),
                    selected: None,
                };
                future::ready(folder).boxed()
            }
        }
    }

    /// Every source's.
    pub fn stores(&self) -> BoxFuture<'static, Vec<Store>> {
        self.gather(|c| c.caches.as_ref(), |source| source.stores())
    }

    pub fn clear(&self, id: &Ref) -> BoxFuture<'static, ()> {
        self.route(id.source(), |c| c.caches.as_ref()).map_or_else(|| future::ready(()).boxed(), |(source, _)| source.clear(id))
    }

    /// Every source's.
    pub fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        self.gather(|c| c.setup.as_ref(), |source| source.parts())
    }

    pub fn check(&self, source: &SourceId) -> BoxFuture<'static, Result<(), Failure>> {
        self.route(source, |c| c.setup.as_ref())
            .map_or_else(|| future::ready(Err(unserved(source.as_str()))).boxed(), |(source, _)| source.check())
    }

    pub fn get(&self, part: &Ref, version: Option<&str>) -> BoxStream<'static, Step> {
        self.route(part.source(), |c| c.setup.as_ref())
            .map_or_else(|| stream::iter([Step::Done(Err(unserved(part)))]).boxed(), |(source, scope)| scope.cut(source.get(part, version)))
    }

    pub fn remove_version(&self, part: &Ref, version: &str) -> BoxFuture<'static, Result<(), Failure>> {
        self.route(part.source(), |c| c.setup.as_ref())
            .map_or_else(|| future::ready(Err(unserved(part))).boxed(), |(source, _)| source.remove(part, version))
    }

    /// What each source that imports takes, for a file picker.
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

    /// Ends early, with no `Done`, when its source is turned off.
    pub fn check_import(&self, id: &Ref, path: PathBuf) -> BoxStream<'static, ImportStep<Draft>> {
        self.imports(id.source(), |source| source.check(id, path))
    }

    pub fn replace(&self, draft: Draft) -> BoxFuture<'static, Result<Imported, Failure>> {
        self.edit(&draft.id.clone(), |source| source.replace(draft))
    }

    pub fn delete(&self, offer: &Offer) -> BoxFuture<'static, Result<(), Failure>> {
        self.edit(&offer.id, |source| source.delete(offer))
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

    /// Asks for a change of the import `id`.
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

    // The lock is let go before the source is asked: a source may take its time, or reach the registry itself.
    fn route<T: ?Sized>(&self, id: &SourceId, pick: impl Fn(&Capabilities) -> Option<&Arc<T>>) -> Option<(Arc<T>, Scope)> {
        let entries = self.entries.read();
        let entry = entries.iter().find(|entry| entry.id == *id)?;
        Some((pick(&entry.capabilities)?.clone(), entry.scope.clone()))
    }

    fn first<T: ?Sized>(&self, pick: impl Fn(&Capabilities) -> Option<&Arc<T>>) -> Option<(Arc<T>, Scope)> {
        let entries = self.entries.read();
        entries.iter().find_map(|entry| Some((pick(&entry.capabilities)?.clone(), entry.scope.clone())))
    }

    fn account(&self, ask: impl FnOnce(&dyn Accounts) -> BoxStream<'static, SignIn>) -> BoxStream<'static, SignIn> {
        self.first(|c| c.accounts.as_ref())
            .map_or_else(|| stream::iter([SignIn::Failed(unserved("accounts"))]).boxed(), |(source, scope)| scope.agreed(ask(&*source)))
    }

    fn every<T: ?Sized>(&self, pick: impl Fn(&Capabilities) -> Option<&Arc<T>>) -> Vec<Arc<T>> {
        self.entries.read().iter().filter_map(|entry| pick(&entry.capabilities).cloned()).collect()
    }

    /// What every source with the capability answers, in one list.
    fn gather<S: ?Sized, T: Send + 'static>(
        &self,
        pick: impl Fn(&Capabilities) -> Option<&Arc<S>>,
        ask: impl Fn(&S) -> BoxFuture<'static, Vec<T>>,
    ) -> BoxFuture<'static, Vec<T>> {
        let all = future::join_all(self.every(pick).iter().map(|source| ask(source)));
        all.map(|lists| lists.into_iter().flatten().collect()).boxed()
    }

    /// `wrap`: `Scope::cut`, or `Scope::agreed` to wait for its source's consent (`Registry::consent`) too.
    fn snapshot<S: ?Sized, T: Send + 'static>(
        &self,
        wrap: Wrap<Snapshot<T>>,
        source: Option<&SourceId>,
        pick: impl Fn(&Capabilities) -> Option<&Arc<S>>,
        why: impl Display,
        ask: impl FnOnce(&S) -> BoxStream<'static, Snapshot<T>>,
    ) -> BoxStream<'static, Snapshot<T>> {
        let picked = match source {
            Some(id) => self.route(id, pick),
            None => self.first(pick),
        };
        picked.map_or_else(|| missing(why), |(source, scope)| wrap(&scope, ask(&source)))
    }
}

/// A fresh error for what no source serves.
fn missing<T: Send + 'static>(what: impl Display) -> BoxStream<'static, Snapshot<T>> {
    stream::iter([Snapshot::Fresh(Err(unserved(what)))]).boxed()
}

fn plays(c: &Capabilities) -> bool {
    c.games.is_some() || c.trainers.is_some() || c.accounts.is_some()
}

fn unserved(what: impl Display) -> Failure {
    Failure { detail: format!("no source for {what}"), ..Failure::new(FailureKind::Unsupported) }
}
