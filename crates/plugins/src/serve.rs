//! The snapshot stream every guest answer shares (maps, titles, offers): the kept copy, then the guest's answer only
//! when the copy is missing or stale.

use std::{
    collections::HashSet,
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::Result;
use blocking::unblock;
use futures::{
    FutureExt, StreamExt, future,
    stream::{self, BoxStream},
};
use model::{Locale, Snapshot};
use parking_lot::MutexGuard;
use sdk::wire;
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    Inner,
    cache::{Cache, Stamp},
    manifest,
    scope::Scope,
};

/// How a guest's answer becomes the app's value.
pub type Import<W, T> = fn(&Scope, W) -> Result<T>;

pub fn map_key(map: &str) -> String {
    format!("map:{map}")
}

pub fn offers_key(title: &str) -> String {
    format!("maps:{title}")
}

pub const TITLES_KEY: &str = "titles";

impl Inner {
    /// `Cached`, then `Fresh` when the copy is missing or stale. The guest is not called before the stream is polled
    /// past `Cached`: a reader content with the copy drops it for nothing.
    pub fn serve<W, T>(
        self: &Arc<Self>,
        key: String,
        call: wire::Call,
        revision: Option<String>,
        locale: &Locale,
        import: Import<W, T>,
    ) -> BoxStream<'static, Snapshot<T>>
    where
        W: Serialize + DeserializeOwned + 'static,
        T: Send + 'static,
    {
        let inner = self.clone();
        let stamp = self.stamp(locale, revision);
        let cached = unblock({
            let (inner, key, stamp) = (inner.clone(), key.clone(), stamp.clone());
            move || inner.cached(&key, &stamp, import)
        });
        let then = cached.map(move |(copy, fresh)| {
            let copy = copy.filter(|_| inner.life.current());
            let ask = (!fresh && inner.life.current() && (inner.life.live() || copy.is_none())).then(|| {
                stream::once(async move {
                    if !inner.life.live() {
                        return Snapshot::Fresh(Err(model::Failure::new(model::FailureKind::Refused)));
                    }
                    let deadline = Instant::now() + Duration::from_secs(60);
                    Snapshot::Fresh(
                        inner
                            .task(crate::runtime::Budget::Maps, deadline, move |inner, job| inner.ask(&key, call, stamp, import, job))
                            .await,
                    )
                })
            });
            stream::once(future::ready(Snapshot::Cached(copy))).chain(stream::iter(ask).flatten())
        });
        stream::once(then).flatten().boxed()
    }

    fn stamp(&self, locale: &Locale, revision: Option<String>) -> Stamp {
        let locale = manifest::closest(&self.manifest.locales, locale).to_owned();
        Stamp {
            api: sdk::API,
            digest: self.digest.clone(),
            version: self.manifest.version.clone(),
            locale,
            settings: self.settings.clone(),
            revision,
        }
    }

    /// The copy on disk and whether it is fresh: a key `refresh` marked is not (blocking).
    fn cached<W: DeserializeOwned, T>(&self, key: &str, stamp: &Stamp, import: Import<W, T>) -> (Option<T>, bool) {
        let Some((answer, fresh)) = self.cache.read::<W>(key, stamp) else { return (None, false) };
        match import(&self.scope, answer) {
            Ok(value) => (Some(value), fresh && !self.stale_keys().contains(key)),
            Err(e) => {
                log::warn!("{}: {key} on disk: {e:#}", self.scope.source.as_str());
                (None, false)
            }
        }
    }

    /// The guest's answer, imported and kept (blocking).
    fn ask<W: Serialize + DeserializeOwned, T>(
        &self,
        key: &str,
        call: wire::Call,
        stamp: Stamp,
        import: Import<W, T>,
        job: &crate::work::Call,
    ) -> Result<T> {
        let request = wire::Request { call, locale: stamp.locale.clone(), settings: stamp.settings.clone() };
        let answer =
            self.runtime.invoke::<W>(&request, job.budget, job.deadline.clone(), crate::runtime::http(job.net(self.net.clone())))?;
        let kept = Cache::encode(stamp, &answer)?;
        let value = import(&self.scope, answer).map_err(crate::work::invalid)?;
        job.check()?;
        self.cache.put(key, &kept);
        self.stale_keys().remove(key);
        Ok(value)
    }

    /// The keys `refresh` marked.
    pub fn stale_keys(&self) -> MutexGuard<'_, HashSet<String>> {
        self.stale.lock()
    }
}
