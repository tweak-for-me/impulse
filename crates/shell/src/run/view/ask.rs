//! An answer only applies to the selection and game lifetime the user saw.

use std::time::Instant;

use client::{
    library::{GameId, Stamp, Support},
    trainer::SheetId,
};
use gpui_kit::{App, Context, Entity, EventEmitter, IntoElement, Render, Window};
use i18n::Key;
use model::FailureKind;
use tweak_ui::{
    Role,
    widgets::{DialogHandle, Press, Size, Variant, button},
};

use crate::{
    run::{RunEvent, Runs},
    settings::Settings,
    ui::{
        dialog::{Kept, message, show, titled},
        key,
        text::t,
    },
};

pub struct Closed;

/// What the user saw when they were asked, or when a button was drawn.
#[derive(Clone, PartialEq)]
pub(super) struct Request {
    pub(super) game: GameId,
    stamp: Stamp,
    sheet: Option<SheetId>,
    open: bool,
    starts: u64,
    since: Option<Instant>,
}

impl Request {
    pub(super) fn holds(&self, runs: &Runs, cx: &App) -> bool {
        runs.request(&self.game, cx).as_ref() == Some(self)
    }
}

impl Runs {
    pub(super) fn request(&self, game: &GameId, cx: &App) -> Option<Request> {
        let listed = self.library.read(cx).game(game)?;
        let sheet = self.trainers.read(cx).sheet(game).map(|sheet| sheet.id);
        let open = self.library.read(cx).open_id() == Some(game);
        Some(Request { game: game.clone(), stamp: listed.stamp.clone(), sheet, open, starts: self.starts, since: self.since() })
    }
}

#[derive(Clone, Copy)]
enum Question {
    Launch { update: bool, conflict: bool },
    Elevate,
}

pub struct Ask {
    runs: Entity<Runs>,
    settings: Entity<Settings>,
    asking: Option<(Question, Request)>,
    dialog: Option<DialogHandle>,
}

impl EventEmitter<Closed> for Ask {}

impl Ask {
    pub fn new(runs: Entity<Runs>, settings: Entity<Settings>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.subscribe_in(&runs, window, |ask, runs, event: &RunEvent, window, cx| match event {
            RunEvent::Starting if ask.is_open(cx) => ask.answer(false, window, cx),
            RunEvent::Failed if !ask.is_open(cx) => {
                let runs = runs.read(cx);
                if !runs.is_active()
                    && let Some(failed) = runs.failures.last().filter(|failed| failed.error.kind == FailureKind::Elevation)
                    && let Some(request) = runs.request(&failed.game, cx).filter(|r| r.stamp.trainer == failed.trainer)
                {
                    ask.open(Question::Elevate, request, key::RUN_ELEVATE_TITLE, window, cx);
                }
            }
            _ => {}
        })
        .detach();
        Self { runs, settings, asking: None, dialog: None }
    }

    pub fn is_open(&self, cx: &Context<Self>) -> bool {
        self.dialog.is_open(cx)
    }

    pub fn launch(&mut self, game: GameId, support: Support, window: &mut Window, cx: &mut Context<Self>) {
        let runs = self.runs.read(cx);
        let update = support == Support::UpdatePending && !self.settings.read(cx).prefs().skip_unconfirmed_warning;
        let conflict = runs.needs_warning();
        if !update && !conflict {
            return self.runs.update(cx, |runs, cx| runs.launch(game, cx));
        }
        let Some(request) = runs.request(&game, cx) else { return };
        let title = if conflict { key::RUN_CONFLICT_TITLE } else { key::RUN_UNCONFIRMED_TITLE };
        self.open(Question::Launch { update, conflict }, request, title, window, cx);
    }

    fn open(&mut self, question: Question, request: Request, title: Key, window: &mut Window, cx: &mut Context<Self>) {
        self.asking = Some((question, request));
        let closed = cx.weak_entity();
        let dialog = titled(title, None, cx.entity(), cx).on_close(move |_, cx| {
            closed.update(cx, |_, cx| cx.emit(Closed)).ok();
        });
        self.dialog = show(dialog, window, cx);
        cx.notify();
    }

    fn answer(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(handle) = self.dialog.as_ref().filter(|handle| handle.is_open(cx)) else { return };
        handle.close(window, cx);
        let Some((question, request)) = self.asking.as_ref().filter(|_| yes) else { return };
        self.runs.update(cx, |runs, cx| {
            if !request.holds(runs, cx) {
                return;
            }
            match question {
                Question::Launch { conflict, .. } => {
                    if *conflict {
                        runs.acknowledge();
                    }
                    runs.launch(request.game.clone(), cx);
                }
                Question::Elevate => runs.restart_elevated(request.game.clone(), cx),
            }
        });
    }
}

impl Render for Ask {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel = button("ask-cancel", t(cx, key::RUN_ASK_CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
            .on_press(cx.listener(|view, _, window, cx| view.answer(false, window, cx)));
        let yes = |id, caption| {
            button(id, t(cx, caption), Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press(cx.listener(|view, _, window, cx| view.answer(true, window, cx)))
        };
        match self.asking.as_ref().map(|(question, _)| *question) {
            Some(Question::Elevate) => message(t(cx, key::RUN_ELEVATE_BODY), [cancel, yes("ask-elevate", key::RUN_ELEVATE_RESTART)], cx),
            Some(Question::Launch { update, conflict: true }) => {
                let mut body = t(cx, key::RUN_CONFLICT_BODY);
                if update {
                    body = format!("{body}\n\n{}", t(cx, key::RUN_UNCONFIRMED_BODY)).into();
                }
                message(body, [cancel, yes("ask-join", key::RUN_ATTACH)], cx)
            }
            _ => {
                let always = button("unconfirmed-skip", t(cx, key::RUN_UNCONFIRMED_SKIP), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(cx.listener(|view, _, window, cx| {
                        view.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.skip_unconfirmed_warning = true, cx));
                        view.answer(true, window, cx);
                    }));
                message(t(cx, key::RUN_UNCONFIRMED_BODY), [always, cancel, yes("unconfirmed-play", key::RUN_UNCONFIRMED_PLAY)], cx)
            }
        }
    }
}
