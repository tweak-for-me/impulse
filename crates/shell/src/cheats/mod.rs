//! The open game's cheat list: its rows, controls, collections and saved bar. The page and the HUD draw the same
//! list; the collection editor it opens is a dialog of the window's host.

mod collections;
mod controls;
mod list;
mod notes;
mod printed;

use std::sync::Arc;

use client::library::{Game, GameId};
use gpui_kit::{App, Context, Entity, EventEmitter, IntoElement, Render, Task, Window, component::input::InputState};
use i18n::Arg;
use model::Failure;
use tweak_ui::{
    Role,
    widgets::{Toasts, toast},
};

use crate::{
    hotkeys::Hotkeys,
    library::{GamePicker, Library, LibraryEvent},
    run::{RunEvent, Runs},
    settings::ModsChoices,
    trainer::{TrainerEvent, Trainers},
    ui::{
        flash::flash,
        input::filter_input,
        key,
        text::{Texts, tf, why},
    },
};
use collections::CollectionEditor;
pub use collections::DEFAULT_ICON;
pub use printed::category;
use printed::{Printed, number};

/// The open dropdown; both hold a cheat's or a collection's index in the shown trainer.
#[derive(Clone, Copy, PartialEq)]
enum Menu {
    Cheat(usize),
    Collection(usize),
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
    filter: Entity<InputState>,
    menu: Option<Menu>,
    // The press-only button showing its confirmation.
    flashed: Option<(usize, Task<()>)>,
    editor: Option<Entity<CollectionEditor>>,
    // In the HUD's MODS dock, which frames the list, with what its rows show; on the page, `None`.
    docked: Option<ModsChoices>,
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
        cx.observe(&library, |_, _, cx| cx.notify()).detach();
        cx.observe(&trainers, |_, _, cx| cx.notify()).detach();
        cx.observe(&runs, |_, _, cx| cx.notify()).detach();
        cx.observe(&hotkeys, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&library, window, |list, _, event: &LibraryEvent, window, cx| {
            if matches!(event, LibraryEvent::Opened | LibraryEvent::Retrained(_)) {
                // Another trainer's names: the old filter would hide them.
                list.filter.update(cx, |filter, cx| filter.set_value("", window, cx));
                list.drop_state(window, cx);
                list.print(window, cx);
            }
        })
        .detach();
        cx.subscribe_in(&trainers, window, Self::trainer_changed).detach();
        // Categories are worded in the user's language.
        cx.observe_global_in::<Texts>(window, |list, window, cx| list.print(window, cx)).detach();
        cx.subscribe_in(&runs, window, |list, _, event: &RunEvent, window, cx| match event {
            RunEvent::Pressed(index) if list.is_running(cx) => list.flash(*index, cx),
            RunEvent::Refused { index, failure } => list.refused(*index, failure, window, cx),
            _ => {}
        })
        .detach();
        let (filter, typed) = filter_input(key::CHEATS_FILTER, window, cx);
        typed.detach();
        Self { library, trainers, runs, hotkeys, picker, printed: None, filter, menu: None, flashed: None, editor: None, docked: None }
    }

    pub fn set_docked(&mut self, docked: Option<ModsChoices>, cx: &mut Context<Self>) {
        if self.docked != docked {
            self.docked = docked;
            cx.notify();
        }
    }

    /// Escape: the editor closes first, then the open menu; `false` when neither was open.
    pub fn close_top(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| editor.close(window, cx));
            return true;
        }
        if self.menu.take().is_some() {
            cx.notify();
            return true;
        }
        false
    }

    /// Ctrl+F: the filter takes the focus, while the list shows.
    pub fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.printed.is_some() {
            self.filter.update(cx, |filter, cx| filter.focus(window, cx));
        }
    }

    /// Closes what belongs to the window it was drawn in.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_state(window, cx);
        cx.notify();
    }

    fn game(&self, cx: &App) -> Option<Arc<Game>> {
        self.library.read(cx).opened().cloned()
    }

    fn selected(&self, cx: &App) -> Option<GameId> {
        self.library.read(cx).open_id().cloned()
    }

    fn is_running(&self, cx: &App) -> bool {
        self.library.read(cx).open_id().is_some_and(|game| self.runs.read(cx).is_live(game))
    }

    /// The open game's cheat list as printed, made anew when another game opens or another copy shows.
    fn print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let game = self.selected(cx);
        self.printed = self.trainers.update(cx, |trainers, cx| {
            let game = game?;
            Some(Printed::new(game.clone(), trainers.sheet(&game)?, window, cx))
        });
        self.follow_fields(window, cx);
    }

    fn trainer_changed(&mut self, trainers: &Entity<Trainers>, event: &TrainerEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TrainerEvent::Installed(game) => {
                if self.library.read(cx).open_id() == Some(game) {
                    self.drop_state(window, cx);
                    self.print(window, cx);
                }
            }
            TrainerEvent::Rebound(game) => {
                if let Some(printed) = self.printed.as_mut().filter(|printed| printed.game == *game)
                    && let Some(sheet) = trainers.read(cx).sheet(game)
                {
                    printed.recap(sheet);
                }
            }
            TrainerEvent::Set { game, index, value } => {
                if let Some(printed) = self.printed.as_ref().filter(|printed| printed.game == *game) {
                    printed.put(*index, *value, window, cx);
                }
            }
            TrainerEvent::Changed(game) => {
                // A device may have deleted a collection: an open menu's index would mean another.
                if matches!(self.menu, Some(Menu::Collection(_))) {
                    self.menu = None;
                }
                if let Some(printed) = self.printed.as_ref().filter(|printed| printed.game == *game)
                    && let Some(values) = trainers.read(cx).sheet(game).map(|sheet| sheet.values.clone())
                {
                    printed.refill(&values, window, cx);
                }
            }
        }
    }

    /// The open menu, flash and editor are keyed by index, which means another cheat in another trainer.
    fn drop_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        (self.menu, self.flashed) = (None, None);
        if let Some(editor) = self.editor.take() {
            editor.update(cx, |editor, cx| editor.close(window, cx));
        }
    }

    /// The live trainer refused the cheat `index`'s value: a toast says why.
    fn refused(&self, index: usize, failure: &Failure, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.runs.read(cx).live() else { return };
        let Some(name) = self.trainers.read(cx).sheet(game).and_then(|sheet| sheet.cheats().get(index)).map(|cheat| cheat.name.clone())
        else {
            return;
        };
        let note = toast(tf(cx, key::RUN_REFUSED, &[("name", Arg::Str(&name))])).description(why(cx, failure)).role(Role::Warning);
        if let Some(toasts) = Toasts::of(window, cx) {
            toasts.push(note, cx);
        }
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let game = self.game(cx);
        self.cheats(game.as_deref(), cx)
    }
}
