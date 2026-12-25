//! What a routed capability keeps of its registration: its end, and its source's consent when it has an account.

use std::collections::HashMap;

use futures::{
    FutureExt, StreamExt,
    channel::oneshot,
    future::{self, BoxFuture, Either, Shared},
    stream::{self, BoxStream},
};
use model::{Failure, SourceId};
use parking_lot::Mutex;

type Ended = Shared<oneshot::Receiver<()>>;
type Opened = Shared<oneshot::Receiver<()>>;
type Latch = (Option<oneshot::Sender<()>>, Opened);

/// Ends with its registration.
fn cut<T: Send + 'static>(stream: BoxStream<'static, T>, ended: Ended) -> BoxStream<'static, T> {
    stream.take_until(ended).boxed()
}

/// The user's consent per account source, kept across its registrations: each opened once, by `Registry::consent`.
#[derive(Default)]
pub(super) struct Consents(Mutex<HashMap<SourceId, Latch>>);

impl Consents {
    pub(super) fn open(&self, id: &SourceId) {
        self.with(id, |(open, _)| {
            if let Some(open) = open.take() {
                let _ = open.send(());
            }
        });
    }

    fn with<R>(&self, id: &SourceId, use_latch: impl FnOnce(&mut Latch) -> R) -> R {
        let mut latches = self.0.lock();
        use_latch(latches.entry(id.clone()).or_insert_with(|| {
            let (open, opened) = oneshot::channel();
            (Some(open), opened.shared())
        }))
    }
}

/// A registration's hold on what is asked of it.
#[derive(Clone)]
pub(super) struct Scope {
    ended: Ended,
    consent: Option<Opened>,
}

impl Scope {
    /// `account`: the source's id, when it has an account.
    pub(super) fn new(ended: Ended, account: Option<&SourceId>, consents: &Consents) -> Self {
        Self { ended, consent: account.map(|id| consents.with(id, |(_, opened)| opened.clone())) }
    }

    pub(super) fn cut<T: Send + 'static>(&self, stream: BoxStream<'static, T>) -> BoxStream<'static, T> {
        cut(stream, self.ended.clone())
    }

    /// `stream`, not polled before its source's consent (a source's work starts as its stream is polled); the wait
    /// ends with the registration too.
    pub(super) fn agreed<T: Send + 'static>(&self, stream: BoxStream<'static, T>) -> BoxStream<'static, T> {
        let Some(consent) = self.consent.clone() else { return self.cut(stream) };
        self.cut(stream::once(async move { consent.await.ok().map(|()| stream) }).filter_map(future::ready).flatten().boxed())
    }

    /// `ask`, made only once its source's consent came (at once with no account); `gone` if the registration ended
    /// first.
    pub(super) fn agreed_once<T: Send + 'static>(
        &self,
        gone: Failure,
        ask: impl FnOnce() -> BoxFuture<'static, Result<T, Failure>> + Send + 'static,
    ) -> BoxFuture<'static, Result<T, Failure>> {
        let (consent, ended) = (self.consent.clone(), self.ended.clone());
        let agreed = async move {
            if let Some(consent) = consent {
                let _ = consent.await;
            }
        };
        async move {
            // `ended` first: when both are ready, the removed registration is never asked.
            if let Either::Left(_) = future::select(ended, agreed.boxed()).await {
                return Err(gone);
            }
            ask().await
        }
        .boxed()
    }
}
