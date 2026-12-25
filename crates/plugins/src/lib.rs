//! Plugins: WASM modules the user installs, each a source (`plugin-<id>`) behind `model`'s traits. A guest speaks
//! `sdk`'s wire; everything it answers passes the import step before the app sees it.

mod bundle;
mod cache;
mod import;
mod manifest;
mod net;
mod runtime;
mod scope;
mod serve;
mod settings;
mod store;
#[cfg(test)]
mod tests;

use std::{collections::HashSet, io::ErrorKind, path::Path, sync::Arc, time::Duration};

use blocking::unblock;
use futures::{FutureExt, future::BoxFuture, stream::BoxStream};
use model::{
    Caches, Clear, Downloads, Failure, FailureKind, Files, Locale, Map, MapOffer, Maps, Ref, Snapshot, Source, SourceId, Text, Title,
    Titles,
};
use parking_lot::Mutex;
use sdk::{manifest::Manifest, wire};

use bundle::Bundle;
use cache::{Cache, Retired};
use runtime::Net;
use scope::Scope;
use settings::Values;
pub use store::Store;

// Far past a Rust guest's size (a real one is about 170 KB).
const MODULE: u64 = 16 << 20;
// The one store a plugin keeps: its answers.
const ANSWERS: &str = "answers";
// What a download may bring back, and how long it may take.
const DOWNLOAD: u64 = 64 << 20;
const DOWNLOAD_TIME: Duration = Duration::from_secs(60);

pub struct Plugin(Arc<Inner>);

struct Inner {
    manifest: Manifest,
    scope: Arc<Scope>,
    runtime: runtime::Plugin,
    cache: Cache,
    /// The user's, each checked against its field.
    settings: Values,
    net: Net,
    texts: Files,
    /// Keys `Maps::refresh` marked: asked again whatever their age, until an answer arrives.
    stale: Mutex<HashSet<String>>,
    /// How the last guest call ended, if it failed.
    failure: Mutex<Option<Failure>>,
}

impl Plugin {
    /// The plugin in `bundle`, its answers kept in `caches/<its source id>` until that id's `retired` is set; `values`:
    /// the user's settings for it (blocking).
    fn open(
        bundle: &Bundle,
        caches: &Path,
        values: &Values,
        net: impl FnOnce(Arc<Scope>) -> Net,
        retired: Arc<Retired>,
    ) -> Result<Self, Failure> {
        let manifest = bundle.manifest.clone();
        let scope = bundle.scope.clone();
        let runtime = runtime::Plugin::new(scope.source.clone(), &bundle.module)?;
        let settings = settings::resolve(&manifest.settings, values);
        let refresh = Duration::from_secs(u64::from(manifest.refresh) * 24 * 60 * 60);
        let cache = Cache::new(cache::folder(caches, &scope.source), refresh, retired);
        let scope = Arc::new(scope);
        let texts = bundle.texts();
        let (stale, failure) = Default::default();
        Ok(Self(Arc::new(Inner { net: net(scope.clone()), manifest, scope, runtime, cache, settings, texts, stale, failure })))
    }

    /// How its last guest call ended, if it failed; a call that succeeds clears it.
    pub fn failure(&self) -> Option<Failure> {
        self.0.failure.lock().clone()
    }
}

impl Source for Plugin {
    fn id(&self) -> SourceId {
        self.0.scope.source.clone()
    }

    fn texts(&self) -> Files {
        self.0.texts.clone()
    }

    fn name(&self) -> Text {
        Text::Plain(self.0.manifest.name.clone())
    }
}

impl Caches for Plugin {
    fn stores(&self) -> BoxFuture<'static, Vec<model::Store>> {
        let inner = self.0.clone();
        unblock(move || {
            let name = Text::Plain(inner.manifest.name.clone());
            let hint = Text::Plain(inner.manifest.hosts.join(", "));
            let bytes = disk::size(inner.cache.dir());
            vec![model::Store { id: Ref::new(&inner.scope.source, ANSWERS), name, hint, bytes, clear: Clear::Now }]
        })
        .boxed()
    }

    fn clear(&self, _id: &Ref) -> BoxFuture<'static, ()> {
        let inner = self.0.clone();
        unblock(move || {
            inner.cache.clear();
            inner.stale_keys().clear();
        })
        .boxed()
    }
}

impl Maps for Plugin {
    fn map(&self, offer: &MapOffer, locale: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        let id = offer.id.id();
        let call = wire::Call::Map { map: id.to_owned() };
        self.0.serve(serve::map_key(id), call, offer.revision.clone(), locale, import::map)
    }

    fn refresh(&self, map: &Ref) {
        if map.source() == &self.0.scope.source {
            self.0.stale_keys().insert(serve::map_key(map.id()));
        }
    }
}

impl Titles for Plugin {
    fn titles(&self, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<Title>>> {
        self.0.serve(serve::TITLES_KEY.to_owned(), wire::Call::Titles, None, locale, import::titles)
    }

    fn offers(&self, title: &Ref, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<MapOffer>>> {
        let id = title.id();
        self.0.serve(serve::offers_key(id), wire::Call::Maps { title: id.to_owned() }, None, locale, import::offers)
    }
}

impl Downloads for Plugin {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let source = &self.0.scope.source;
        let ours = Ref::parse(url).filter(|url| url.source() == source && url.id().starts_with("//"));
        let Some(ours) = ours else {
            return Err(Failure { detail: format!("{}: not a URL of this plugin", source.as_str()), ..Failure::new(FailureKind::Refused) });
        };
        let url = format!("https:{}", ours.id());
        (self.0.net)(&url, DOWNLOAD, DOWNLOAD_TIME).map_err(|e| Failure::from(runtime::guest(&self.0.scope.source, e)))
    }
}

/// `error` as the plugin's own fault.
fn refused(error: anyhow::Error) -> anyhow::Error {
    error.context(Failure::new(FailureKind::Refused))
}

/// A file of at most `most` bytes (blocking): a plugin's folder and its cache may hold anything. Missing: `NotFound`;
/// larger: `Refused`; unreadable: `Internal`.
fn read(path: &Path, most: u64) -> anyhow::Result<Vec<u8>> {
    disk::bounded_file(path, most).map_err(|e| {
        let kind = match e.kind() {
            ErrorKind::NotFound => FailureKind::NotFound,
            ErrorKind::FileTooLarge => FailureKind::Refused,
            _ => FailureKind::Internal,
        };
        anyhow::Error::new(e).context(format!("read {}", path.display())).context(Failure::new(kind))
    })
}
