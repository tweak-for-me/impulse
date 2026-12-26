//! One kind's downloads, as many at once as the user allows.

use std::{
    iter::Peekable,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll, ready},
    vec::IntoIter,
};

use anyhow::Result;
use async_lock::{Semaphore, futures::Acquire};
use blocking::{Task, unblock};
use futures::{StreamExt, stream::FuturesUnordered};

use super::{
    Media,
    transfer::{Batch, Saved},
    web,
};

// A blocking source returns the entire file and can outlive a cancelled queue.
static BUFFERED: Semaphore = Semaphore::new(2);

/// Dropping it cancels what has not started.
pub(super) struct Queue {
    kind: Media,
    batch: Arc<Batch>,
    urls: Peekable<IntoIter<Arc<str>>>,
    active: FuturesUnordered<Task<Result<Saved>>>,
    permit: Pin<Box<Acquire<'static>>>,
    /// A file did not fit: no new one starts, those under way still may end.
    pub full: bool,
}

impl Queue {
    pub fn new(kind: Media, urls: Vec<Arc<str>>, batch: Arc<Batch>) -> Self {
        let (urls, permit) = (urls.into_iter().peekable(), Box::pin(BUFFERED.acquire()));
        Self { kind, batch, urls, active: FuturesUnordered::new(), permit, full: false }
    }

    /// The next file done; `None` when no more will be. At most `limit` at once.
    pub fn poll_next(&mut self, limit: usize, cx: &mut Context<'_>) -> Poll<Option<Result<Saved>>> {
        while !self.full && self.active.len() < limit {
            if self.start(cx).is_none() {
                break;
            }
        }
        if self.active.is_empty() && self.urls.len() > 0 && !self.full {
            return Poll::Pending;
        }
        let done = ready!(self.active.poll_next_unpin(cx));
        self.full |= matches!(done, Some(Ok(Saved::Full)));
        Poll::Ready(done)
    }

    /// Starts the next file; `None` with none left, or while it waits for a permit.
    fn start(&mut self, cx: &mut Context<'_>) -> Option<()> {
        let mut permit = None;
        if !web(self.urls.peek()?) {
            let Poll::Ready(granted) = self.permit.as_mut().poll(cx) else { return None };
            self.permit.set(BUFFERED.acquire());
            permit = Some(granted);
        }
        let (url, kind, batch) = (self.urls.next()?, self.kind, self.batch.clone());
        self.active.push(unblock(move || {
            let _permit = permit;
            batch.save(kind, &url)
        }));
        Some(())
    }
}
