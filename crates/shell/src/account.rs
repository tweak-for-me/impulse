//! The source's session: the account it signed in, that it could not, or that the user signed out.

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

/// A sign-in after a failed one, or after a sign-out, got a session.
pub struct SignedIn;

/// How an attempt ended without a session.
enum End {
    Out,
    Failed(Failure),
}

pub struct Account {
    registry: Arc<Registry>,
    user: Option<model::Account>,
    failure: Option<Failure>,
    /// The user signed out here: nobody but they asks for a session again.
    out: bool,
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
                (account.user, account.failure, account.out) = (None, None, false);
                account.reload(cx);
            }
        })
        .detach();
        // A game's trainer needs the session: opening one while signed out asks again.
        cx.subscribe(library, |account, _, event: &LibraryEvent, cx| {
            if account.lost() && matches!(event, LibraryEvent::Opened) {
                account.reload(cx);
            }
        })
        .detach();
        // What it lacked may be there now (the runtime, or the source's app with its session): no restart needed.
        cx.subscribe(setup, |account, _, SetupEvent::Got(part): &SetupEvent, cx| {
            if account.lost() {
                log::debug!("{part} installed: asking for the session again");
                account.reload(cx);
            }
        })
        .detach();
        let mut account =
            Self { registry, user: None, failure: None, out: false, trying: false, confirming: false, _sign_in: Task::ready(()) };
        account.reload(cx);
        account
    }

    pub fn user(&self) -> Option<&model::Account> {
        self.user.as_ref()
    }

    /// No session, as last asked; never without an account source.
    pub fn signed_out(&self) -> bool {
        self.out || self.failure.is_some()
    }

    /// No session, and not by the user's own sign-out.
    pub fn lost(&self) -> bool {
        self.failure.is_some() && !self.out
    }

    /// The user signed out here.
    pub fn is_out(&self) -> bool {
        self.out
    }

    /// Why the last attempt got no session.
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

    /// Asks for the session again where one still shows: a source found it gone.
    pub fn recheck(&mut self, cx: &mut Context<Self>) {
        if !self.signed_out() {
            self.reload(cx);
        }
    }

    /// Signs in through the source's form. The password goes to the source alone.
    pub fn log_in(&mut self, login: String, password: String, cx: &mut Context<Self>) {
        let sign_in = self.registry.log_in(login, password);
        self.follow(sign_in, cx);
    }

    /// Signs in with the session of the source's own app on this PC.
    pub fn adopt(&mut self, cx: &mut Context<Self>) {
        let sign_in = self.registry.adopt();
        self.follow(sign_in, cx);
    }

    /// Forgets the session, kept from the next start too; a failure leaves it.
    pub fn sign_out(&mut self, cx: &mut Context<Self>) -> Task<Result<(), Failure>> {
        self.cancel(cx);
        let left = self.registry.sign_out();
        cx.spawn(async move |account, cx| {
            left.await?;
            let gone = |account: &mut Self, cx: &mut Context<Self>| {
                account.cancel(cx);
                account.user = None;
                account.settled(Some(End::Out), cx);
            };
            account.update(cx, gone).ok();
            Ok(())
        })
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
            let mut end = None;
            while let Some(state) = sign_in.next().await {
                let Ok(ended) = account.update(cx, |account, cx| account.told(state, cx)) else { return };
                end = ended.or(end);
            }
            // The stream ends once the session is known. A retry that fails at once would not show it was tried.
            if let Some(left) = SHOWN_TRYING.checked_sub(started.elapsed()) {
                cx.background_executor().timer(left).await;
            }
            let _ = account.update(cx, |account, cx| account.settled(end, cx));
        });
    }

    /// What the attempt says as it goes; an end without a session is told once it is over.
    fn told(&mut self, state: SignIn, cx: &mut Context<Self>) -> Option<End> {
        cx.notify();
        match state {
            SignIn::Account(user) => self.user = Some(user),
            SignIn::Cleared => self.user = None,
            SignIn::Confirming(asked) => self.confirming = asked,
            // No account source: nothing to sign in to.
            SignIn::Failed(failure) => return (failure.kind != FailureKind::Unsupported).then_some(End::Failed(failure)),
            SignIn::Out => return Some(End::Out),
        }
        None
    }

    fn settled(&mut self, end: Option<End>, cx: &mut Context<Self>) {
        // With no account source left the stream was cut short: it said nothing of the session.
        if !self.registry.account_sources().is_empty() {
            if self.signed_out() && end.is_none() {
                cx.emit(SignedIn);
            }
            // A failed attempt after a sign-out changes nothing of it.
            (self.out, self.failure) = match end {
                None => (false, None),
                Some(End::Out) => (true, None),
                Some(End::Failed(failure)) => (self.out, Some(failure)),
            };
        }
        (self.trying, self.confirming) = (false, false);
        cx.notify();
    }
}
