//! A device's commands: checked, then applied through the owners as the window applies them. A refusal is a note to
//! that device.

use client::{
    api::Command,
    library::GameId,
    trainer::{Sheet, settle},
};
use gpui_kit::{App, Context};
use i18n::Key;
use model::{Cheat, Kind};

use super::{Remote, State, listed_open};
use crate::{
    run::RunId,
    ui::{
        key::{self, REMOTE_NOTE_CHANGED as CHANGED},
        text::t,
    },
};

impl Remote {
    pub(super) fn command(&mut self, device: u32, command: Command, cx: &mut Context<Self>) {
        // A revoked device's socket may still have sent one.
        if !self.devices.has(device) {
            return;
        }
        if let Err(note) = self.apply(command, cx)
            && let State::On(on) = &self.state
        {
            on.views.note(device, &t(cx, note));
        }
    }

    fn apply(&mut self, command: Command, cx: &mut Context<Self>) -> Result<(), Key> {
        match command {
            // Only the socket can register a watch or name its screen.
            Command::WatchMap { .. } | Command::Map { .. } | Command::MapActive { .. } | Command::MapAction { .. } => return Err(CHANGED),
            Command::ChooseMap { game, map, name } => {
                let game = self.game(game, cx)?;
                if !self.maps.update(cx, |maps, cx| maps.choose_shared(&game, map as usize, &name, cx)) {
                    return Err(CHANGED);
                }
            }
            Command::Open { game } => {
                let game = self.game(game, cx)?;
                self.library.update(cx, |library, cx| library.open(game, cx));
            }
            Command::Favorite { game } => {
                let game = self.game(game, cx)?;
                self.trainers.update(cx, |trainers, cx| trainers.toggle_favorite(&game, cx));
            }
            Command::Engine { sheet, engine } => self.activate_engine(sheet, engine, cx)?,
            Command::Start { sheet, acknowledged } => self.start_run(sheet, acknowledged, cx)?,
            Command::Stop { run } => {
                let State::On(on) = &self.state else { return Err(CHANGED) };
                let id = on.shown.stopping(run, self, cx).ok_or(CHANGED)?;
                self.runs.update(cx, |runs, cx| runs.stop(id, cx));
            }
            Command::Set { sheet, cheat, value } => {
                let (game, index, cheat) = self.cheat(sheet, cheat, cx)?;
                let value = settle(cheat, value).ok_or(CHANGED)?;
                let id = self.live(&game, cx)?;
                self.runs.update(cx, |runs, cx| runs.set(id, index, value, cx));
            }
            Command::Press { sheet, cheat } => {
                let (run, index) = self.running(sheet, cheat, Kind::Button, cx)?;
                self.runs.update(cx, |runs, cx| runs.press(run, index, cx));
            }
            Command::Write { sheet, cheat, text } => {
                let (run, index) = self.running(sheet, cheat, Kind::Text, cx)?;
                self.runs.update(cx, |runs, cx| runs.write_text(run, index, text.into(), cx));
            }
            Command::Pin { sheet, cheat } => {
                let (game, sheet) = self.sheet(sheet, cx)?;
                let index = cheat as usize;
                if index >= sheet.cheats().len() || !sheet.panel_pinnable(index) {
                    return Err(CHANGED);
                }
                self.trainers.update(cx, |trainers, cx| trainers.toggle_pins(&game, &[index], cx));
            }
            Command::Reset { sheet } => {
                let (game, _) = self.sheet(sheet, cx)?;
                self.runs.update(cx, |runs, cx| runs.reset(&game, cx));
            }
            Command::Activate { sheet, collection, on } => self.switch_collection(sheet, collection, on, cx)?,
        }
        Ok(())
    }

    fn activate_engine(&mut self, sheet: u32, engine: u32, cx: &mut Context<Self>) -> Result<(), Key> {
        let game = self.selected(sheet, cx)?;
        let library = self.library.read(cx);
        let id = self.handles.engines.get(engine as usize).ok_or(CHANGED)?;
        let (tabs, _) = library.engines(cx).choices(library.game(&game).ok_or(CHANGED)?).ok_or(CHANGED)?;
        if !tabs.iter().any(|tab| tab.id == *id) {
            return Err(CHANGED);
        }
        self.library.update(cx, |library, cx| library.activate(&game, id, cx));
        Ok(())
    }

    fn start_run(&mut self, sheet: u32, acknowledged: bool, cx: &mut Context<Self>) -> Result<(), Key> {
        let (game, _) = self.sheet(sheet, cx)?;
        let runs = self.runs.read(cx);
        let startable = self.library.read(cx).game(&game).is_some_and(|listed| runs.can_start(listed, cx));
        if runs.needs_warning() != acknowledged || !startable {
            return Err(key::REMOTE_NOTE_BUSY);
        }
        self.runs.update(cx, |runs, cx| {
            if acknowledged {
                runs.acknowledge();
            }
            runs.start(game, cx);
        });
        Ok(())
    }

    fn switch_collection(&mut self, sheet: u32, collection: u32, on: bool, cx: &mut Context<Self>) -> Result<(), Key> {
        let (game, sheet) = self.sheet(sheet, cx)?;
        self.trainers.read(cx).trainer_profile(&game).collection(collection).ok_or(CHANGED)?;
        self.live(&game, cx)?;
        // Already so: a second tap, or the desktop was first.
        if sheet.activated().is_some_and(|active| active.collection == collection) != on {
            self.runs.update(cx, |runs, cx| runs.toggle_collection(&game, collection, cx));
        }
        Ok(())
    }

    fn game(&self, handle: u32, cx: &App) -> Result<GameId, Key> {
        let game = self.handles.game(handle).filter(|game| self.library.read(cx).game(game).is_some());
        game.cloned().ok_or(CHANGED)
    }

    fn selected(&self, sheet: u32, cx: &App) -> Result<GameId, Key> {
        let State::On(on) = &self.state else { return Err(CHANGED) };
        if !on.shown.matches(sheet, self, cx) {
            return Err(CHANGED);
        }
        listed_open(self.library.read(cx)).map(|game| game.id.clone()).ok_or(CHANGED)
    }

    fn sheet<'a>(&self, sheet: u32, cx: &'a App) -> Result<(GameId, &'a Sheet), Key> {
        let game = self.selected(sheet, cx)?;
        let sheet = self.trainers.read(cx).sheet(&game).ok_or(CHANGED)?;
        Ok((game, sheet))
    }

    pub(super) fn cheat<'a>(&self, sheet: u32, cheat: u32, cx: &'a App) -> Result<(GameId, usize, &'a Cheat), Key> {
        let (game, sheet) = self.sheet(sheet, cx)?;
        let index = cheat as usize;
        Ok((game, index, sheet.cheats().get(index).ok_or(CHANGED)?))
    }

    /// The live run and the place in it of a cheat of this `kind`.
    fn running(&self, sheet: u32, cheat: u32, kind: Kind, cx: &App) -> Result<(RunId, usize), Key> {
        let (game, index, cheat) = self.cheat(sheet, cheat, cx)?;
        if cheat.kind != kind {
            return Err(CHANGED);
        }
        Ok((self.live(&game, cx)?, index))
    }

    fn live(&self, game: &GameId, cx: &App) -> Result<RunId, Key> {
        self.runs.read(cx).live_id(game, cx).ok_or(key::REMOTE_NOTE_NOT_LIVE)
    }
}
