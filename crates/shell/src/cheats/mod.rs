//! The open game's cheat list: its rows, controls, collections and saved bar. The page and the HUD draw the same list.

mod collections;
mod list;
mod owner;
mod printed;
mod row;
mod shown;
mod view;

use std::{collections::HashSet, mem, sync::Arc};

use client::library::{Game, GameId};
use gpui_kit::{
    App, Context, Entity, EventEmitter, FocusHandle, IntoElement, Pixels, Point, Render, ScrollHandle, Subscription, Task, Window,
    component::input::InputState,
};

use crate::{
    hotkeys::Hotkeys,
    library::{GamePicker, Library, LibraryEvent},
    run::{ReadLease, Readout, RunEvent, RunId, Runs},
    settings::{ModsChoices, Settings},
    trainer::{TrainerEvent, Trainers},
    ui::{flash::flash, input::filter_with, key, redraw_on, text::Texts},
};
use collections::{Chosen, form::Form};
use printed::Printed;
pub use printed::{kinds_of, section, worded};

/// Only the open hotkeys menu owns a value-key draft.
#[derive(PartialEq)]
enum Menu {
    Cheat(usize),
    /// A row's, of a right press.
    Row(usize),
    /// The collections of a row, under its marks.
    Marks(usize),
    /// The new collection's form.
    New(Entity<Form>),
    /// The edited collection's color and icon.
    Look,
    Keys(usize, Option<Entity<row::Adding>>),
}

/// A collection's edit ended, with the name's field: whoever drew it takes the focus back.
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
    chips_scroll: ScrollHandle,
    edition: usize,
    filter: Entity<InputState>,
    menu: Option<Menu>,
    // Where the rows' menu opened a new collection's form last.
    form_at: Point<Pixels>,
    // The press-only button showing its confirmation.
    flashed: Option<(usize, Task<()>)>,
    chosen: Option<Chosen>,
    // In the HUD's MODS dock, which frames the list, not on the page.
    docked: bool,
    settings: Entity<Settings>,
    // As `settings` has them.
    mods: ModsChoices,
    active_in: HashSet<Option<RunId>>,
    narrow_depth: Option<usize>,
    reveal: Option<usize>,
    picked: Option<list::Picked>,
    tree_focus: FocusHandle,
    /// Show them: only the live run's refused rows, until cleared.
    only_refused: bool,
    /// The window's frames reach the screen.
    visible: bool,
    /// The open live sheet owns one read lease across page and HUD, while either can be seen.
    reading: Option<(Entity<Readout>, ReadLease, Subscription)>,
}

impl EventEmitter<EditorClosed> for CheatList {}

/// Whose state the list shows and changes.
pub struct Owners {
    pub library: Entity<Library>,
    pub trainers: Entity<Trainers>,
    pub runs: Entity<Runs>,
    pub hotkeys: Entity<Hotkeys>,
    pub picker: Entity<GamePicker>,
    pub settings: Entity<Settings>,
}

impl CheatList {
    pub fn new(owners: Owners, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Owners { library, trainers, runs, hotkeys, picker, settings } = owners;
        redraw_on(&[&library, &hotkeys], cx);
        cx.observe(&settings, |list, settings, cx| {
            let mods = settings.read(cx).prefs().mods;
            if list.mods != mods {
                list.mods = mods;
                list.shown = None;
                cx.notify();
            }
        })
        .detach();
        // Folds and hidden sections notify without a TrainerEvent.
        cx.observe(&trainers, |list, _, cx| {
            list.shown = None;
            cx.notify();
        })
        .detach();
        cx.observe(&runs, Self::runs_notified).detach();
        cx.subscribe_in(&runs, window, Self::run_changed).detach();
        cx.subscribe_in(&library, window, Self::library_event).detach();
        cx.subscribe_in(&trainers, window, Self::trainer_changed).detach();
        cx.observe_window_visibility(window, |list, visibility, _, cx| {
            list.visible = visibility.is_visible();
            list.follow_readout(cx);
        })
        .detach();
        // Categories are worded in the user's language.
        cx.observe_global::<Texts>(Self::reworded).detach();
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
            chips_scroll: ScrollHandle::new(),
            edition: 0,
            filter,
            menu: None,
            form_at: Point::default(),
            flashed: None,
            chosen: None,
            docked: false,
            mods: settings.read(cx).prefs().mods,
            settings,
            active_in: HashSet::new(),
            narrow_depth: None,
            reveal: None,
            picked: None,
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

    pub fn set_docked(&mut self, docked: bool, cx: &mut Context<Self>) {
        if self.docked != docked {
            if !docked {
                self.close_menu(cx);
            }
            self.shown = None;
            self.docked = docked;
            self.follow_readout(cx);
            cx.notify();
        }
    }

    /// Escape: the open menu closes first, then several picked rows are let go, then an edit ends; `false` with none.
    pub fn close_top(&mut self, cx: &mut Context<Self>) -> bool {
        self.close_menu(cx) || self.let_go(cx) || self.leave_edit(cx)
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
    pub fn close(&mut self, cx: &mut Context<Self>) {
        (self.menu, self.flashed) = (None, None);
        self.leave_edit(cx);
        cx.notify();
    }

    fn game(&self, cx: &App) -> Option<Arc<Game>> {
        self.library.read(cx).opened().cloned()
    }

    fn follow_readout(&mut self, cx: &mut Context<Self>) {
        // Inside the game the window is hidden too, but the dock is drawn there.
        let seen = self.visible || self.docked;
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
        cx.notify();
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
        self.picked = None;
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
        let picks = self.printed.as_mut().map(|printed| mem::take(&mut printed.picks));
        self.print(cx);
        // The same rows in other words: an open menu or dialog still acts on them.
        if of(self) == was {
            self.edition = edition;
        }
        if let (Some(printed), Some(picks)) = (&mut self.printed, picks) {
            printed.picks = picks;
        }
    }

    fn library_event(&mut self, _: &Entity<Library>, event: &LibraryEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event, LibraryEvent::Opened | LibraryEvent::Retrained(_)) {
            // Another trainer's names: the old filter would hide them.
            self.filter.update(cx, |filter, cx| filter.set_value("", window, cx));
            self.drop_state(cx);
            self.print(cx);
            self.follow_readout(cx);
        }
    }

    fn runs_notified(&mut self, runs: Entity<Runs>, cx: &mut Context<Self>) {
        // Show them lasts while the run has a refusal: a later one, or the next run's, does not filter the list unasked.
        if self.only_refused {
            let runs = runs.read(cx);
            self.shown = None;
            self.only_refused = runs.live_game().and_then(|game| runs.refusals(game, cx)).is_some();
        }
        self.follow_readout(cx);
        cx.notify();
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
                    self.drop_state(cx);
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
                    self.drop_state(cx);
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
                let edits = self.edited(cx).is_some();
                if let Some(printed) = self.printed.as_mut().filter(|printed| printed.sheet == *sheet && !edits) {
                    printed.put(*index, *value, window, cx);
                }
            }
            TrainerEvent::Sent { sheet, index, value, .. } => {
                if self.printed.as_ref().is_some_and(|printed| printed.sheet == *sheet) {
                    self.sent(*index, *value, window, cx);
                }
            }
            TrainerEvent::HotkeysSwitched(_) | TrainerEvent::Uncollected { .. } => {}
            TrainerEvent::Changed(game) | TrainerEvent::Collected(game) => {
                if self.chosen_is_gone(cx) {
                    self.choose_collection(None, cx);
                } else if self.edited(cx).is_some() {
                    self.show_edited(window, cx);
                // Live values arrive through Set. A pin or collection change must not discard drafts.
                } else if !self.is_running(cx)
                    && let Some(printed) = self.printed.as_mut().filter(|printed| printed.game == *game)
                {
                    // Its fields are made again with what is kept now.
                    printed.attempt(printed.run);
                }
            }
        }
    }

    /// The open menu, flash and edit are keyed by index, which means another cheat in another trainer; opened lines by
    /// the trainer's ids.
    fn drop_state(&mut self, cx: &mut Context<Self>) {
        self.close(cx);
        self.only_refused = false;
        self.active_in.remove(&None);
        self.reveal = None;
        self.picked = None;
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
