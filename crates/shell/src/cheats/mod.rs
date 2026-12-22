//! The open game's cheat list: its rows, controls, collections and saved bar. The page and the HUD draw the same
//! list; the collection editor it opens is a dialog of the window's host.

mod actions;
mod collections;
mod controls;
mod heads;
mod keys;
mod list;
mod list_menu;
mod navigation;
mod notes;
mod owner;
mod printed;
mod row;
mod shown;
mod table;
mod view;

use std::sync::Arc;

use client::library::{Game, GameId};
use gpui_kit::{
    App, Context, Entity, EventEmitter, IntoElement, Render, ScrollHandle, Subscription, Task, Window, component::input::InputState,
};

use crate::{
    hotkeys::Hotkeys,
    library::{GamePicker, Library, LibraryEvent},
    run::{ReadLease, Readout, RunEvent, Runs},
    settings::ModsChoices,
    trainer::{TrainerEvent, Trainers},
    ui::{flash::flash, input::filter_with, key, redraw_on, text::Texts},
};
use collections::CollectionEditor;
pub use collections::DEFAULT_ICON;
use printed::Printed;
pub use printed::{kinds_of, section};

/// Only the open hotkeys menu owns a value-key draft.
#[derive(PartialEq)]
enum Menu {
    Cheat(usize),
    Keys(usize, Option<Entity<keys::Adding>>),
}

/// The collection editor closed: whoever drew it takes the focus back.
pub struct EditorClosed;

pub struct CheatList {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    hotkeys: Entity<Hotkeys>,
    picker: Entity<GamePicker>,
    printed: Option<Printed>,
    shown: Option<shown::Shown>,
    page_scroll: ScrollHandle,
    dock_scroll: ScrollHandle,
    edition: usize,
    filter: Entity<InputState>,
    menu: Option<Menu>,
    // The press-only button showing its confirmation.
    flashed: Option<(usize, Task<()>)>,
    editor: Option<Entity<CollectionEditor>>,
    // In the HUD's MODS dock, which frames the list, with what its rows show; on the page, `None`.
    docked: Option<ModsChoices>,
    active_in: std::collections::HashSet<Option<crate::run::RunId>>,
    narrow_depth: Option<usize>,
    reveal: Option<usize>,
    selection: Option<(usize, gpui_kit::SharedString)>,
    tree_focus: gpui_kit::FocusHandle,
    /// Show them: only the live run's refused rows, until cleared.
    only_refused: bool,
    /// The window's frames reach the screen.
    visible: bool,
    /// The open live sheet owns one read lease across page and HUD, while either can be seen.
    reading: Option<(Entity<Readout>, ReadLease, Subscription)>,
}

impl EventEmitter<EditorClosed> for CheatList {}

impl CheatList {
    pub fn new(
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        runs: Entity<Runs>,
        hotkeys: Entity<Hotkeys>,
        picker: Entity<GamePicker>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&library, &hotkeys], cx);
        // Folds and hidden sections notify without a TrainerEvent.
        cx.observe(&trainers, |list, _, cx| {
            list.shown = None;
            cx.notify();
        })
        .detach();
        cx.observe(&runs, |list, runs, cx| {
            // Show them lasts while the run has a refusal: a later one, or the next run's, does not filter the list unasked.
            let runs = runs.read(cx);
            if list.only_refused {
                list.shown = None;
                list.only_refused = runs.live_game().and_then(|game| runs.refusals(game, cx)).is_some();
            }
            list.follow_readout(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&library, window, |list, _, event: &LibraryEvent, window, cx| {
            if matches!(event, LibraryEvent::Opened | LibraryEvent::Retrained(_)) {
                // Another trainer's names: the old filter would hide them.
                list.filter.update(cx, |filter, cx| filter.set_value("", window, cx));
                list.drop_state(window, cx);
                list.print(cx);
                list.follow_readout(cx);
            }
        })
        .detach();
        cx.subscribe_in(&trainers, window, Self::trainer_changed).detach();
        cx.observe_window_visibility(window, |list, visibility, _, cx| {
            list.visible = visibility.is_visible();
            list.follow_readout(cx);
        })
        .detach();
        // Categories are worded in the user's language.
        cx.observe_global::<Texts>(Self::reworded).detach();
        cx.subscribe_in(&runs, window, Self::run_changed).detach();
        let (filter, typed) = filter_with(key::CHEATS_FILTER, window, cx, |list, _, _| list.shown = None);
        typed.detach();
        Self {
            library,
            trainers,
            runs,
            hotkeys,
            picker,
            printed: None,
            shown: None,
            page_scroll: ScrollHandle::new(),
            dock_scroll: ScrollHandle::new(),
            edition: 0,
            filter,
            menu: None,
            flashed: None,
            editor: None,
            docked: None,
            active_in: Default::default(),
            narrow_depth: None,
            reveal: None,
            selection: None,
            tree_focus: cx.focus_handle(),
            only_refused: false,
            visible: window.is_visible(),
            reading: None,
        }
    }

    pub fn page_scroll(&self) -> &ScrollHandle {
        &self.page_scroll
    }

    pub fn dock_scroll(&self) -> &ScrollHandle {
        &self.dock_scroll
    }

    pub fn hide_dock(&mut self, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.shown = None;
        if let Some(printed) = &mut self.printed
            && !printed.fields.is_empty()
        {
            printed.recycle(None, cx);
        }
    }

    pub fn set_docked(&mut self, docked: Option<ModsChoices>, cx: &mut Context<Self>) {
        if self.docked != docked {
            if docked.is_none() {
                self.close_menu(cx);
            }
            self.shown = None;
            self.docked = docked;
            self.follow_readout(cx);
            cx.notify();
        }
    }

    /// Escape: the editor closes first, then the open menu; `false` when neither was open.
    pub fn close_top(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| editor.close(window, cx));
            return true;
        }
        self.close_menu(cx)
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.menu.take() else { return false };
        if matches!(menu, Menu::Keys(..)) {
            self.hotkeys.update(cx, |keys, cx| keys.cancel(cx));
        }
        cx.notify();
        true
    }

    /// Ctrl+F: the filter takes the focus, while the list shows.
    pub fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.printed.is_some() {
            self.filter.update(cx, |filter, cx| filter.focus(window, cx));
        }
    }

    /// Closes what belongs to the window it was drawn in; what the list shows stays.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        (self.menu, self.flashed) = (None, None);
        if let Some(editor) = self.editor.take() {
            editor.update(cx, |editor, cx| editor.close(window, cx));
        }
        cx.notify();
    }

    fn game(&self, cx: &App) -> Option<Arc<Game>> {
        self.library.read(cx).opened().cloned()
    }

    fn follow_readout(&mut self, cx: &mut Context<Self>) {
        // Inside the game the window is hidden too, but the dock is drawn there.
        let seen = self.visible || self.docked.is_some();
        let game = self.library.read(cx).open_id().filter(|_| seen);
        let readout = game.and_then(|game| self.runs.read(cx).readout(game, cx)).cloned();
        if self.reading.as_ref().map(|(held, ..)| held) == readout.as_ref() {
            return;
        }
        self.reading = readout.map(|readout| {
            let lease = readout.update(cx, |readout, cx| readout.lease(cx));
            let redraw = cx.observe(&readout, |_, _, cx| cx.notify());
            (readout, lease, redraw)
        });
    }

    fn selected(&self, cx: &App) -> Option<GameId> {
        self.library.read(cx).open_id().cloned()
    }

    fn is_running(&self, cx: &App) -> bool {
        self.attempt(cx).is_some()
    }

    /// The open game's cheat list as printed, made anew when another game opens or another copy shows.
    fn print(&mut self, cx: &mut Context<Self>) {
        self.shown = None;
        self.selection = None;
        self.reveal = None;
        self.edition += 1;
        self.printed = self.selected(cx).and_then(|game| {
            let sheet = self.trainers.read(cx).sheet(&game)?;
            let run = self.runs.read(cx).live_id(&game, cx);
            let mut printed = Printed::new(game, sheet, cx);
            printed.attempt(run);
            Some(printed)
        });
        cx.notify();
    }

    fn reworded(&mut self, cx: &mut Context<Self>) {
        let of = |list: &Self| list.printed.as_ref().map(|printed| (printed.sheet, printed.run));
        let (was, edition) = (of(self), self.edition);
        let picks = self.printed.as_mut().map(|printed| std::mem::take(&mut printed.picks));
        self.print(cx);
        // The same rows in other words: an open menu or dialog still acts on them.
        if of(self) == was {
            self.edition = edition;
        }
        if let (Some(printed), Some(picks)) = (&mut self.printed, picks) {
            printed.picks = picks;
        }
    }

    fn run_changed(&mut self, _: &Entity<Runs>, event: &RunEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.changes_state() {
            let runs = self.runs.read(cx);
            self.active_in.retain(|run| run.is_none_or(|id| runs.live_slots().any(|slot| slot.id == id)));
            if let Some(printed) = &mut self.printed {
                let run = runs.live_id(&printed.game, cx);
                if printed.run != run {
                    printed.attempt(run);
                    self.edition += 1;
                    self.drop_state(window, cx);
                }
            }
        }
        match event {
            RunEvent::Pressed(id, index) if self.attempt(cx) == Some(*id) => self.flash(*index, cx),
            RunEvent::Written(id, index, text) if self.attempt(cx) == Some(*id) => self.written(*index, text, window, cx),
            RunEvent::Refusals { run, .. } if self.attempt(cx) == Some(*run) => self.shown = None,
            _ => {}
        }
    }

    fn trainer_changed(&mut self, trainers: &Entity<Trainers>, event: &TrainerEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TrainerEvent::Installed(game) => {
                if self.library.read(cx).open_id() == Some(game) {
                    self.drop_state(window, cx);
                    self.print(cx);
                }
            }
            TrainerEvent::Rebound(game) => {
                if let Some(printed) = self.printed.as_mut().filter(|printed| printed.game == *game)
                    && let Some(sheet) = trainers.read(cx).sheet(game).filter(|s| s.id == printed.sheet)
                {
                    printed.recap(sheet, cx);
                }
            }
            TrainerEvent::Set { sheet, index, value, .. } => {
                if let Some(printed) = self.printed.as_mut().filter(|printed| printed.sheet == *sheet) {
                    printed.put(*index, *value, window, cx);
                }
            }
            TrainerEvent::Sent { sheet, index, value, .. } => {
                if self.printed.as_ref().is_some_and(|printed| printed.sheet == *sheet) {
                    self.sent(*index, *value, window, cx);
                }
            }
            TrainerEvent::HotkeysSwitched(_) => {}
            TrainerEvent::Changed(game) => {
                // Live values arrive through Set. A pin or collection change must not discard drafts.
                if !self.is_running(cx)
                    && let Some(printed) = self.printed.as_mut().filter(|printed| printed.game == *game)
                {
                    trainers.update(cx, |trainers, cx| {
                        if let Some(sheet) = trainers.sheet(game).filter(|s| s.id == printed.sheet) {
                            printed.refill(&sheet.values, window, cx);
                        }
                    });
                }
            }
        }
    }

    /// The open menu, flash and editor are keyed by index, which means another cheat in another trainer; opened lines by
    /// the trainer's ids.
    fn drop_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        self.only_refused = false;
        self.active_in.remove(&None);
        self.reveal = None;
        self.selection = None;
        self.shown = None;
    }

    fn flash(&mut self, index: usize, cx: &mut Context<Self>) {
        let timer = flash(cx, |list: &mut Self| list.flashed = None);
        self.flashed = Some((index, timer));
        cx.notify();
    }

    fn is_flashed(&self, index: usize) -> bool {
        self.flashed.as_ref().is_some_and(|(at, _)| *at == index)
    }
}

impl Render for CheatList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.prepare(window, cx);
        let game = self.game(cx);
        self.cheats(game.as_deref(), cx)
    }
}
