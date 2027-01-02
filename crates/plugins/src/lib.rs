//! Installs scripts, WASM and data packs. Only providers register sources. A guest's answers pass import before publication.

mod assets;
mod bundle;
mod cache;
mod contributions;
mod discovery;
#[cfg(test)]
mod examples;
mod extension;
mod import;
mod index;
mod looks;
mod manifest;
mod marks;
mod media;
mod mistakes;
mod net;
mod panels;
mod runtime;
mod scope;
mod serve;
mod services;
mod settings;
mod store;
#[cfg(test)]
mod tests;
mod words;
mod work;

use std::{
    collections::HashSet,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use blocking::unblock;
use futures::{FutureExt, future::BoxFuture, stream::BoxStream};
use model::{
    Caches, Clear, Failure, FailureKind, Files, Locale, Map, MapOffer, Maps, Ref, Snapshot, Source, SourceId, Text, Title, Titles,
    extensions::Lifetime,
};
use parking_lot::Mutex;
use sdk::{manifest::Manifest, wire};

use assets::Assets;
use bundle::Bundle;
use cache::Cache;
use runtime::Net;
use scope::Scope;
use settings::Values;
pub use store::Store;

// Far past a Rust guest's size (a real one is about 170 KB).
const MODULE: u64 = 16 << 20;
const ANSWERS: &str = "answers";

struct Plugin(Arc<Inner>);

struct Inner {
    manifest: Manifest,
    digest: String,
    items: Vec<model::extensions::Item>,
    scope: Arc<Scope>,
    runtime: runtime::Plugin,
    cache: Cache,
    /// The user's, each checked against its field.
    settings: Values,
    net: Net,
    assets: Assets,
    texts: Files,
    /// Keys `Maps::refresh` marked: asked again whatever their age, until an answer arrives.
    stale: Mutex<HashSet<String>>,
    health: Mutex<work::Health>,
    life: Arc<Lifetime>,
    load: Arc<work::Load>,
    storage: services::Storage,
}

impl Plugin {
    /// The plugin in `bundle`, its answers kept in `caches/<its source id>` until that id's `retired` is set; `values`:
    /// the user's settings for it (blocking).
    fn open(
        bundle: &Bundle,
        caches: &Path,
        data: PathBuf,
        values: &Values,
        net: Net,
        assets: Assets,
        retired: Arc<Lifetime>,
    ) -> Result<Self, Failure> {
        let manifest = bundle.manifest.clone();
        let scope = Arc::new(bundle.scope.clone());
        let runtime = if manifest.module.as_deref().is_some_and(|name| name.ends_with(".js")) {
            runtime::Plugin::javascript(scope.source.clone(), &bundle.module)?
        } else {
            runtime::Plugin::new(scope.source.clone(), &bundle.module)?
        };
        let settings = settings::resolve(&manifest.settings, values);
        let refresh = Duration::from_secs(u64::from(manifest.refresh) * 24 * 60 * 60);
        let cache = Cache::new(cache::folder(caches, &scope.source), refresh, retired.clone());
        let texts = bundle.texts();
        let storage = services::Storage::open(data, manifest.permissions.iter().any(|p| p == "storage"));
        Ok(Self(Arc::new(Inner {
            net,
            assets,
            manifest,
            digest: bundle.digest(),
            items: bundle.contributions.items.clone(),
            scope,
            runtime,
            cache,
            settings,
            texts,
            storage,
            life: retired,
            health: Mutex::default(),
            load: Arc::default(),
            stale: Mutex::default(),
        })))
    }

    /// How its last guest call ended, if it failed; a call that succeeds clears it.
    fn failure(&self) -> Option<Failure> {
        self.0.health.lock().failure.clone()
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
