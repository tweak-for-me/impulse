//! The source's session: the account it signed in, or that it could not.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use client::Registry;
use futures::{StreamExt, stream::BoxStream};
use gpui_kit::{Context, Entity, EventEmitter, Task};
use model::{Failure, FailureKind, SignIn};

use crate::{
    library::{Library, LibraryEvent},
    setup::{Setup, SetupEvent},
    sources::{Sources, SourcesChanged},
};

const SHOWN_TRYING: Duration = Duration::from_millis(600);

/// A sign-in after a failed one got a session.
pub struct SignedIn;

pub struct Account {
    registry: Arc<Registry>,
    user: Option<model::Account>,
    /// Why the last sign-in got no session.
    failure: Option<Failure>,
    trying: bool,
    confirming: bool,
    _sign_in: Task<()>,
}

impl EventEmitter<SignedIn> for Account {}

impl Account {
    pub fn new(
        registry: Arc<Registry>,
        library: &Entity<Library>,
        setup: &Entity<Setup>,
        sources: &Entity<Sources>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The account source may be another, or none: what showed was the old one's.
        cx.subscribe(sources, |account, _, changed: &SourcesChanged, cx| {
            if changed.plays {
                account.cancel(cx);
                (account.user, account.failure) = (None, None);
                account.reload(cx);
            }
        })
        .detach();
        // A game's trainer needs the session: opening one while signed out asks again.
        cx.subscribe(library, |account, _, event: &LibraryEvent, cx| {
            if account.signed_out() && matches!(event, LibraryEvent::Opened) {
                account.reload(cx);
            }
        })
        .detach();
        // What it lacked may be there now (the runtime, or the source's app with its session): no restart needed.
        cx.subscribe(setup, |account, _, SetupEvent::Got(part): &SetupEvent, cx| {
            if account.failure.is_some() {
                log::debug!("{part} installed: asking for the session again");
                account.reload(cx);
            }
        })
        .detach();
        let mut account = Self { registry, user: None, failure: None, trying: false, confirming: false, _sign_in: Task::ready(()) };
        account.reload(cx);
        account
    }

    pub fn user(&self) -> Option<&model::Account> {
        self.user.as_ref()
    }

    /// No session, as last asked; never without an account source.
    pub fn signed_out(&self) -> bool {
        self.failure.is_some()
    }

    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    /// A sign-in is under way.
    pub fn trying(&self) -> bool {
        self.trying
    }

    /// The source asks the user to confirm in a window of its own.
    pub fn confirming(&self) -> bool {
        self.confirming
    }

    /// Asks for the session again; what shows stays until the answer. An attempt under way (the user's form too) goes on.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if !self.trying {
            let sign_in = self.registry.sign_in();
            self.follow(sign_in, cx);
        }
    }

    /// Signs in through the source's form. The password goes to the source alone.
    pub fn log_in(&mut self, login: String, password: String, cx: &mut Context<Self>) {
        let sign_in = self.registry.log_in(login, password);
        self.follow(sign_in, cx);
    }

    /// Ends the attempt under way; what it was told stays.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.trying {
            self._sign_in = Task::ready(());
            (self.trying, self.confirming) = (false, false);
            cx.notify();
        }
    }

    fn follow(&mut self, mut sign_in: BoxStream<'static, SignIn>, cx: &mut Context<Self>) {
        self.trying = true;
        cx.notify();
        let started = Instant::now();
        self._sign_in = cx.spawn(async move |account, cx| {
            let mut failed = None;
            while let Some(state) = sign_in.next().await {
                let Ok(failure) = account.update(cx, |account, cx| account.told(state, cx)) else { return };
                failed = failure.or(failed);
            }
            // The stream ends once the session is known. A retry that fails at once would not show it was tried.
            if let Some(left) = SHOWN_TRYING.checked_sub(started.elapsed()) {
                cx.background_executor().timer(left).await;
            }
            let _ = account.update(cx, |account, cx| account.settled(failed, cx));
        });
    }

    /// What the attempt says as it goes; a failure is told once it ends.
    fn told(&mut self, state: SignIn, cx: &mut Context<Self>) -> Option<Failure> {
        cx.notify();
        match state {
            SignIn::Account(user) => self.user = Some(user),
            SignIn::Cleared => self.user = None,
            SignIn::Confirming(asked) => self.confirming = asked,
            // No account source: nothing to sign in to.
            SignIn::Failed(failure) => return (failure.kind != FailureKind::Unsupported).then_some(failure),
        }
        None
    }

    fn settled(&mut self, failed: Option<Failure>, cx: &mut Context<Self>) {
        // With no account source left the stream was cut short: it said nothing of the session.
        if !self.registry.account_sources().is_empty() {
            if self.signed_out() && failed.is_none() {
                cx.emit(SignedIn);
            }
            self.failure = failed;
        }
        (self.trying, self.confirming) = (false, false);
        cx.notify();
    }
}
