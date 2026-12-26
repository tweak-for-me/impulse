//! The sign-in offered as a toast that stays: at start for a session lost, then as the user opens a game whose trainer
//! needs one. Gone with a session, and while a game is under the window.

use std::sync::Arc;

use client::Registry;
use gpui_kit::{App, Context, Entity, EventEmitter, Window};
use i18n::Arg;
use model::{FailureKind, SourceId};
use tweak_ui::{
    Role,
    widgets::{ToastHandle, Toasts, toast},
};

use super::SignedOut;
use crate::{
    account::Account,
    agreements::account_sources,
    library::{GameChosen, Library},
    overlay::Layer,
    page::owners::Owners,
    ui::{
        key,
        text::{t, tf},
    },
};

/// The user goes to what `source` has in Settings.
pub struct ToSource(pub SourceId);

/// What it is offered for.
#[derive(Clone, Copy)]
enum For {
    /// A session lost, not by the user's own sign-out.
    Lost,
    /// The game opened, whose trainer needs one.
    Game,
}

pub struct SignInToast {
    registry: Arc<Registry>,
    account: Entity<Account>,
    library: Entity<Library>,
    layer: Entity<Layer>,
    signed_out: Entity<SignedOut>,
    due: Option<For>,
    shown: Option<ToastHandle>,
}

impl EventEmitter<ToSource> for SignInToast {}

impl SignInToast {
    pub fn new(owners: &Owners, signed_out: Entity<SignedOut>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Owners { registry, account, library, layer, settings, .. } = owners;
        cx.observe_in(account, window, |view, _, window, cx| view.sync(window, cx)).detach();
        // The game's trainer may come after the game, or be of another engine now.
        cx.observe_in(library, window, |view, _, window, cx| view.sync(window, cx)).detach();
        cx.observe_in(layer, window, |view, _, window, cx| view.sync(window, cx)).detach();
        cx.observe_in(&signed_out, window, |view, _, window, cx| view.sync(window, cx)).detach();
        cx.subscribe_in(library, window, |view, _, _: &GameChosen, window, cx| {
            view.answered(cx);
            view.due = Some(For::Game);
            view.sync(window, cx);
        })
        .detach();
        Self {
            registry: registry.clone(),
            account: account.clone(),
            library: library.clone(),
            layer: layer.clone(),
            signed_out,
            // The first run has a sign-in of its own.
            due: (!settings.read(cx).first_start()).then_some(For::Lost),
            shown: None,
        }
    }

    /// The toast the user closed, or pressed a button of, is not offered again.
    fn answered(&mut self, cx: &App) {
        if self.shown.as_ref().is_some_and(|shown| !shown.is_up(cx)) {
            (self.shown, self.due) = (None, None);
        }
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.answered(cx);
        let account = self.account.read(cx);
        let trying = account.trying();
        if !account.signed_out() && !trying {
            self.due = Some(For::Lost);
        }
        // Offline a sign-in would not help.
        let lost = account.failure().is_some_and(|failure| failure.kind != FailureKind::Offline);
        let needed = match self.due {
            Some(For::Lost) => lost && !account.is_out(),
            Some(For::Game) => (lost || account.is_out()) && self.plays(cx),
            None => false,
        };
        let clear = !self.layer.read(cx).is_over() && !self.signed_out.read(cx).ahead(cx);
        match (needed && clear, &self.shown) {
            (true, None) if !trying => self.shown = self.offer(window, cx),
            (false, Some(_)) => {
                if let Some(shown) = self.shown.take() {
                    shown.dismiss(cx);
                }
            }
            _ => {}
        }
    }

    /// The open game's trainer is from a source with an account.
    fn plays(&self, cx: &App) -> bool {
        let choice = self.library.read(cx).opened().and_then(|game| game.active_tab()?.current.as_ref());
        choice.is_some_and(|choice| self.registry.account_sources().iter().any(|(source, _)| source == choice.offer.id.source()))
    }

    fn offer(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<ToastHandle> {
        let title = tf(cx, key::FIRST_SIGN_IN, &[("sources", Arg::Str(&account_sources(&self.registry, cx)))]);
        let (source, _) = self.registry.account_sources().into_iter().next()?;
        let (view, signed_out) = (cx.weak_entity(), self.signed_out.clone());
        let offer = toast(title)
            .description(t(cx, key::SIGNED_OUT_OR_OFF))
            .role(Role::Warning)
            .sticky()
            .action(t(cx, key::SETTINGS), move |_, cx| _ = view.update(cx, |_, cx| cx.emit(ToSource(source.clone()))))
            .action(t(cx, key::SIGNED_OUT_SIGN_IN), move |window, cx| signed_out.update(cx, |notice, cx| notice.open(window, cx)));
        Toasts::of(window, cx).map(|toasts| toasts.push(offer, cx))
    }
}
