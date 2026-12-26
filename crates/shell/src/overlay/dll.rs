//! The in-game overlay's DLL on this PC: fetched where a game wants it and it is missing, then kept at the newest release
//! this build works with, looked for as Impulse's own updates are.

use std::{mem, sync::Arc};

use blocking::unblock;
use gpui_kit::{Context, Entity, EventEmitter};
use model::{Failure, OverlayDll};

use crate::{
    first_run::FirstRun,
    update::{Looked, Updates},
};

/// A fetch asked for has ended.
#[derive(Clone, Copy)]
pub enum DllEvent {
    /// Another release is here, for the next game; `first`: there was none.
    Came { first: bool },
    /// None is here still.
    Failed,
}

pub struct Dll {
    files: Arc<dyn OverlayDll>,
    first_run: Entity<FirstRun>,
    release: Option<String>,
    /// IN-GAME is what the live game or the app is set to.
    wanted: bool,
    /// A fetch is asked for.
    due: bool,
    fetching: bool,
    failure: Option<Failure>,
}

impl EventEmitter<DllEvent> for Dll {}

impl Dll {
    pub fn new(files: Arc<dyn OverlayDll>, updates: &Entity<Updates>, first_run: Entity<FirstRun>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(updates, |dll, _, _: &Looked, cx| dll.need(cx)).detach();
        cx.observe(&first_run, |dll, _, cx| dll.renew(cx)).detach();
        Self { release: files.release(), files, first_run, wanted: false, due: false, fetching: false, failure: None }
    }

    /// Asks for the newest release, once IN-GAME is wanted.
    pub(super) fn need(&mut self, cx: &mut Context<Self>) {
        self.due = true;
        self.renew(cx);
    }

    /// The files are gone or changed: an antivirus may have taken them. The next game asks again.
    pub(super) fn lost(&mut self, cx: &mut Context<Self>) {
        self.release = None;
        cx.notify();
    }

    /// Nothing comes before the first run's agreements.
    fn renew(&mut self, cx: &mut Context<Self>) {
        if self.wanted && !self.first_run.read(cx).is_up() && mem::take(&mut self.due) {
            self.fetch(cx);
        }
    }

    pub(super) fn files(&self) -> Arc<dyn OverlayDll> {
        self.files.clone()
    }

    /// The release for the next game.
    pub fn release(&self) -> Option<&str> {
        self.release.as_deref()
    }

    pub fn is_fetching(&self) -> bool {
        self.fetching
    }

    /// Why none is here, after a fetch.
    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref().filter(|_| self.release.is_none())
    }

    pub(super) fn want(&mut self, wanted: bool) {
        self.wanted = wanted;
    }

    /// Fetches the newest release unless it is here.
    pub fn fetch(&mut self, cx: &mut Context<Self>) {
        if self.fetching {
            return;
        }
        (self.fetching, self.failure) = (true, None);
        let files = self.files.clone();
        cx.spawn(async move |dll, cx| {
            let answer = unblock(move || (files.renew(), files.release())).await;
            dll.update(cx, |dll, cx| dll.fetched(answer, cx)).ok();
        })
        .detach();
        cx.notify();
    }

    fn fetched(&mut self, (renewed, release): (Result<bool, Failure>, Option<String>), cx: &mut Context<Self>) {
        self.fetching = false;
        let first = self.release.is_none();
        self.release = release;
        // Another Impulse may have brought the first one.
        let came = matches!(renewed, Ok(true)) || first;
        if let Err(failure) = renewed {
            log::warn!("the overlay was not fetched: {}", failure.detail);
            self.failure = Some(failure);
        }
        match self.release {
            Some(_) if came => cx.emit(DllEvent::Came { first }),
            Some(_) => {}
            None => cx.emit(DllEvent::Failed),
        }
        cx.notify();
    }
}
