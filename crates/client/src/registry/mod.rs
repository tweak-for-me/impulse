//! The sources' capabilities, added in `app` and while the app runs (plugins): a `Ref` goes to the source it names.

pub mod discovery;
mod imports;
mod scope;
mod setup;
#[cfg(test)]
mod tests;

use std::{fmt::Display, sync::Arc};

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
    AccountMap, Accounts, Capabilities, Failure, FailureKind, Files, Form, Game, Locale, Map, MapOffer, Offer, Ref, SignIn, Snapshot,
    SourceId, Text, Title, Trainer, TrainerVersion,
};
use parking_lot::{Mutex, RwLock};
use scope::{Consents, Scope};

/// How a stream is held to its registration: `Scope::cut` or `Scope::agreed`.
type Wrap<T> = fn(&Scope, BoxStream<'static, T>) -> BoxStream<'static, T>;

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
    /// Replacing a source ends its streams before announcing the new registration.
    pub(crate) fn add(&self, capabilities: Capabilities) {
        let (id, name, texts) = {
            let mut sources = capabilities.sources();
            let first = sources.next().expect("a source with a capability");
            let id = first.id();
            assert!(sources.all(|source| source.id() == id), "{}: a capability of another source", id.as_str());
            (id, first.name(), (!first.bundled()).then(|| first.texts()))
        };
        let (end, ended) = oneshot::channel();
        let account = capabilities.accounts.is_some().then_some(&id);
        let scope = Scope::new(ended.shared(), account, &self.consents);
        let entry = Entry { id: id.clone(), name, texts, capabilities, _end: end, scope };
        self.set_entry(&id, Some(entry));
    }

    pub(crate) fn remove(&self, id: &SourceId) {
        self.set_entry(id, None);
    }

    fn set_entry(&self, id: &SourceId, next: Option<Entry>) {
        let added = next.as_ref().map(|entry| plays(&entry.capabilities));
        // Swap under one lock, but drop the old source outside it before notifying watchers.
        let old = {
            let mut entries = self.entries.write();
            let old = entries.iter().position(|entry| entry.id == *id).map(|at| entries.remove(at));
            entries.extend(next);
            old
        };
        if let Some(old) = old {
            let plays = plays(&old.capabilities);
            drop(old);
            self.tell(Change { source: id.clone(), added: false, plays });
        }
        if let Some(plays) = added {
            self.tell(Change { source: id.clone(), added: true, plays });
        }
    }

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

    pub fn name(&self, id: &SourceId) -> Option<Text> {
        self.entries.read().iter().find(|entry| entry.id == *id).map(|entry| entry.name.clone())
    }

    pub fn account_sources(&self) -> Vec<(SourceId, Text)> {
        let entries = self.entries.read();
        entries.iter().filter(|entry| entry.capabilities.accounts.is_some()).map(|entry| (entry.id.clone(), entry.name.clone())).collect()
    }

    /// Each source's catalogs, as they are now; `None` for one whose messages are the app's own.
    pub fn texts(&self) -> Vec<(SourceId, Option<Files>)> {
        self.entries.read().iter().map(|entry| (entry.id.clone(), entry.texts.clone())).collect()
    }

    /// Consent outlives the registration. Account operations wait for it; accountless sources never wait.
    pub fn consent(&self, source: &SourceId) {
        self.consents.open(source);
    }

    pub fn sign_in(&self) -> BoxStream<'static, SignIn> {
        self.account(|source| source.sign_in())
    }

    /// The first source's sign-in form, if it has one.
    pub fn form(&self) -> Option<Form> {
        self.first(|c| c.accounts.as_ref()).and_then(|(source, _)| source.form())
    }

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

fn missing<T: Send + 'static>(what: impl Display) -> BoxStream<'static, Snapshot<T>> {
    stream::iter([Snapshot::Fresh(Err(unserved(what)))]).boxed()
}

fn plays(c: &Capabilities) -> bool {
    c.games.is_some() || c.trainers.is_some() || c.accounts.is_some()
}

fn unserved(what: impl Display) -> Failure {
    Failure { detail: format!("no source for {what}"), ..Failure::new(FailureKind::Unsupported) }
}
