//! The panel's views, made from the owners' state once per burst of changes; each goes out only when it changed.

use std::{
    mem,
    ops::BitOr,
    sync::Arc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use client::{
    Load,
    api::{self, CheatRow, Collection, Control, Game, PanelScript, RunState, Section, View},
    bindings,
    trainer::{PINNED, PanelLine as Line, Sheet},
};
use gpui_kit::{App, Context, Entity};
use i18n::{Arg, Key, Language};

use super::{Handles, Remote, State};
use crate::{
    cheats::{kinds_of, section},
    library::Library,
    run::{Blocked, Runs, State as Play},
    trainer::Trainers,
    ui::{
        key,
        text::{Texts, failed, t, text, tf, why},
    },
};

/// Which views may have changed.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Dirty(u16);

impl Dirty {
    pub const LIBRARY: Self = Self(1);
    pub const TRAINER: Self = Self(2);
    pub const RUN: Self = Self(4);
    pub const VALUES: Self = Self(8);
    pub const LOCALE: Self = Self(16);
    pub const THEME: Self = Self(32);
    pub const MAP: Self = Self(64);
    pub const PLAYER: Self = Self(128);
    pub const PROGRESS: Self = Self(256);
    pub const ALL: Self = Self(u16::MAX);

    fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Dirty {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// The last of each view sent.
#[derive(Default)]
pub struct Shown {
    theme: Option<View>,
    locale: Option<View>,
    library: Option<View>,
    trainer: Option<View>,
    values: Option<View>,
    run: Option<View>,
    /// The trainer view's generation: cheat commands name it.
    pub sheet: u32,
    /// When the live run started, in Unix seconds: made once, so the panel's clock never jitters.
    since: Option<u64>,
    reading: Option<gpui_kit::Subscription>,
}

impl Shown {
    /// Another sheet came: its view takes a new generation even if it looks the same, as an index may name another
    /// cheat now.
    pub(super) fn renew(&mut self) {
        self.trainer = None;
    }
}

impl Remote {
    /// Marks views to make again; a burst of changes makes them once, after the current update.
    pub(super) fn touch(&mut self, dirty: Dirty, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        let idle = on.dirty == Dirty::default();
        on.dirty = on.dirty | dirty;
        if idle {
            let remote = cx.weak_entity();
            cx.defer(move |cx| drop(remote.update(cx, |remote, cx| remote.publish(cx))));
        }
    }

    fn publish(&mut self, cx: &mut Context<Self>) {
        let Self { state: State::On(on), handles, library, trainers, runs, .. } = self else { return };
        let (dirty, views, shown) = (mem::take(&mut on.dirty), &on.views, &mut on.shown);
        let send = |kept: &mut Option<View>, view: View| {
            if kept.as_ref() != Some(&view) {
                views.publish(&view);
                *kept = Some(view);
            }
        };
        if dirty.has(Dirty::THEME) {
            send(&mut shown.theme, theme(cx));
        }
        if dirty.has(Dirty::LOCALE) {
            send(&mut shown.locale, locale(cx));
        }
        if dirty.has(Dirty::LIBRARY) {
            send(&mut shown.library, games(handles, library, trainers, runs, cx));
        }
        if dirty.has(Dirty::TRAINER) {
            let mut view = trainer(shown.sheet, handles, library, trainers, cx);
            // An equal view keeps its generation: a command against it still means the rows the device shows.
            if shown.trainer.as_ref() != Some(&view) {
                shown.sheet += 1;
                if let View::Trainer { sheet, .. } = &mut view {
                    *sheet = shown.sheet;
                }
                views.publish(&view);
                shown.trainer = Some(view);
            }
        }
        if dirty.has(Dirty::TRAINER | Dirty::RUN) {
            let readout = library.read(cx).open_id().and_then(|game| runs.read(cx).readout(game)).cloned();
            shown.reading = readout
                .map(|entity| cx.subscribe(&entity, |remote, _, _: &crate::run::ReadingsChanged, cx| remote.touch(Dirty::VALUES, cx)));
        }
        if dirty.has(Dirty::TRAINER | Dirty::VALUES) {
            let view = values(shown.sheet, library, trainers, runs, cx);
            send(&mut shown.values, view);
        }
        if dirty.has(Dirty::RUN) {
            let view = run(handles, runs, &mut shown.since, cx);
            send(&mut shown.run, view);
        }
        if dirty.has(Dirty::MAP | Dirty::PROGRESS | Dirty::PLAYER | Dirty::LIBRARY | Dirty::RUN) {
            self.publish_map(dirty.has(Dirty::MAP), dirty.has(Dirty::PROGRESS), cx);
        }
    }
}

/// The window's theme with no backdrop: the panel's page has no stage behind a face, so a blur only costs a phone.
fn theme(cx: &App) -> View {
    let mut theme = tweak_ui::look::theme(cx);
    let material = &mut theme.material;
    for face in [&mut material.panel, &mut material.pop, &mut material.bar] {
        face.backdrop = None;
    }
    View::Theme { vars: tweak_theme::css(&theme) }
}

fn locale(cx: &App) -> View {
    let texts = cx.global::<Texts>();
    let language = texts.language();
    View::Locale { tag: language.tag.to_owned(), layers: texts.panel_layers().to_vec(), script: script(language) }
}

/// The panel picks its font stack by this, never by a desktop font's name.
fn script(language: Language) -> PanelScript {
    match language.tag {
        "ja" => PanelScript::Ja,
        "zh-TW" => PanelScript::CjkTc,
        "zh-CN" => PanelScript::CjkSc,
        _ => PanelScript::Default,
    }
}

fn games(handles: &mut Handles, library: &Entity<Library>, trainers: &Entity<Trainers>, runs: &Entity<Runs>, cx: &App) -> View {
    let (library, trainers, runs) = (library.read(cx), trainers.read(cx), runs.read(cx));
    let games = library.games().iter().map(|game| Game {
        game: handles.of(&game.id),
        name: game.name.to_string(),
        favorite: trainers.game_profile(&game.id).favorite,
        open: library.open_id() == Some(&game.id),
        live: runs.is_live(&game.id),
        blocked: runs.blocked(game, cx).map(|reason| t(cx, blocked(reason)).to_string()),
        art: game.thumbnail.is_some(),
    });
    View::Library { games: games.collect() }
}

fn blocked(reason: Blocked) -> Key {
    match reason {
        Blocked::Busy => key::REMOTE_START_BUSY,
        Blocked::NotInstalled => key::REMOTE_START_NOT_INSTALLED,
        Blocked::NotHosted => key::REMOTE_START_NOT_HOSTED,
        Blocked::NoTrainer => key::REMOTE_START_NO_TRAINER,
        Blocked::NotRunning => key::REMOTE_START_NOT_RUNNING,
    }
}

/// The open game's trainer as the panel shows it.
fn trainer(generation: u32, handles: &mut Handles, library: &Entity<Library>, trainers: &Entity<Trainers>, cx: &App) -> View {
    let Some(game) = listed_open(library.read(cx)) else {
        return View::Trainer { sheet: generation, game: None, trainer: api::Sheet::None };
    };
    let trainers = trainers.read(cx);
    let sheet = match trainers.get(&game.id) {
        Some(Load::Ready(sheet)) => ready(sheet, trainers.trainer_profile(&game.id).collections.iter(), cx),
        Some(Load::Failed(failure)) => api::Sheet::Failed { why: failed(cx, key::CHEATS_FAILED_BODY, failure).to_string() },
        Some(Load::Pending) => api::Sheet::Pending,
        None if trainers.is_loading(&game.id) => api::Sheet::Pending,
        None => api::Sheet::None,
    };
    View::Trainer { sheet: generation, game: Some(handles.of(&game.id)), trainer: sheet }
}

/// The open game while it is listed: a catalog game the desktop browses is not the panel's.
pub(super) fn listed_open(library: &Library) -> Option<&Arc<client::library::Game>> {
    library.open_id().and_then(|id| library.game(id))
}

fn ready<'a>(sheet: &Sheet, collections: impl Iterator<Item = &'a client::profile::Collection>, cx: &App) -> api::Sheet {
    let worded = |said: Option<&model::Text>| said.map(|said| text(cx, said).to_string());
    let index = |at: usize| at as u32;
    let cheats: Vec<CheatRow> = (sheet.cheats().iter().enumerate())
        .map(|(at, cheat)| CheatRow {
            name: cheat.name.clone(),
            description: cheat.description.clone(),
            instructions: cheat.instructions.clone(),
            pinned: sheet.pinned.contains(&at) && sheet.panel_pinnable(at),
            pinnable: sheet.panel_pinnable(at),
            keys: bindings::bound_caps(cheat.kind, &sheet.hotkeys[at]),
            control: Control::of(cheat),
            parent: sheet.parent(at).map(index),
            depth: index(sheet.depth(at)),
            actions: sheet.actions(at).map(index).collect(),
            label: worded(cheat.shown.action.as_ref().map(|(_, label)| label)),
        })
        .collect();
    let mut sections: Vec<Section> = Vec::new();
    // The panel is its own view: it folds its own and hides no section.
    for line in sheet.whole() {
        let line = match line {
            Line::Section { id, first, .. } => {
                let name = if id == PINNED { t(cx, key::CHEATS_PINNED) } else { section(&sheet.cheats()[first], cx) };
                sections.push(Section { pinned: id == PINNED, key: id, name: name.to_string(), lines: Vec::new() });
                continue;
            }
            Line::Group { id, name, level, .. } => api::Line::Group { key: id, name, level: index(level) },
            Line::Unsupported { id, level, rows, .. } => {
                let said: Vec<_> =
                    rows.iter().filter_map(|&at| sheet.cheats()[at].shown.unsupported.as_ref()).map(|said| text(cx, said)).collect();
                let kinds = kinds_of(said.iter().map(|said| &**said));
                api::Line::Unsupported { key: id, level: index(level), kinds, cheats: rows.into_iter().map(index).collect() }
            }
            Line::Row { index: at, level, .. } => api::Line::Row { cheat: index(at), level: index(level) },
        };
        sections.last_mut().expect("a line is in a section").lines.push(line);
    }
    let collections = collections.map(|kept| Collection { name: kept.name.clone(), icon: kept.icon.clone() });
    api::Sheet::Ready { sections, cheats, collections: collections.collect() }
}

/// The open game's values, the run's one-time writes taken and its refusals.
fn values(sheet: u32, library: &Entity<Library>, trainers: &Entity<Trainers>, runs: &Entity<Runs>, cx: &App) -> View {
    let open = listed_open(library.read(cx)).and_then(|g| Some((&g.id, trainers.read(cx).sheet(&g.id)?)));
    let Some((game, open)) = open else {
        return View::Values {
            sheet,
            values: vec![],
            waits: vec![],
            sent: vec![],
            refused: vec![],
            reported: vec![],
            can_reset: false,
            can_collect: false,
        };
    };
    let readout = runs.read(cx).readout(game).map(|r| r.read(cx));
    let values = open.values.clone();
    let mut waits = Vec::with_capacity(values.len());
    let (mut sent, mut reported) = (Vec::new(), Vec::new());
    let mut can_collect = false;
    for at in 0..values.len() {
        waits.push(open.waits(at));
        can_collect |= open.is_live(at);
        if let Some(value) = open.sent(at) {
            sent.push((at as u32, value));
        }
        if let Some(value) = readout.and_then(|r| r.value(at)).and_then(|v| open.reported(at, v)) {
            reported.push((at as u32, value));
        }
    }
    let mut refused: Vec<(u32, String)> =
        (runs.read(cx).refusals(game).into_iter().flatten()).map(|(&at, failure)| (at as u32, why(cx, failure).to_string())).collect();
    refused.sort_unstable_by_key(|(at, _)| *at);
    View::Values { sheet, values, waits, sent, refused, reported, can_reset: can_collect && open.can_reset(), can_collect }
}

fn run(handles: &mut Handles, runs: &Entity<Runs>, since: &mut Option<u64>, cx: &App) -> View {
    let runs = runs.read(cx);
    let game = runs.game();
    let (state, reason) = match game.map(|game| (runs.state(game), runs.ended_by_itself(game).is_some())) {
        Some((Play::Starting(_), _)) => (RunState::Starting, None),
        Some((Play::Live, _)) => (RunState::Live, None),
        Some((Play::Stopping, _)) => (RunState::Stopping, None),
        // Its trainer may have left mods on.
        Some((Play::Failed(error), true)) => (RunState::Failed, Some(tf(cx, key::REMOTE_RUN_ENDED, &[("why", Arg::Str(&why(cx, error)))]))),
        Some((Play::Failed(error), false)) => (RunState::Failed, Some(why(cx, error))),
        _ => (RunState::Idle, None),
    };
    let reason = reason.map(|reason| reason.to_string());
    *since = runs.since().map(|live| since.unwrap_or_else(|| unix(live)));
    View::Run { state, game: game.map(|game| handles.of(game)), since: *since, why: reason }
}

fn unix(instant: Instant) -> u64 {
    let then = SystemTime::now().checked_sub(instant.elapsed()).unwrap_or(UNIX_EPOCH);
    then.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use client::api::PanelScript;
    use i18n::Language;

    use super::script;

    #[test]
    fn the_panel_gets_a_script_by_the_language() {
        let script = |tag| script(Language::find(tag).unwrap());
        assert_eq!(script("ja"), PanelScript::Ja);
        assert_eq!(script("zh-CN"), PanelScript::CjkSc);
        assert_eq!(script("zh-TW"), PanelScript::CjkTc);
        assert_eq!(script("ru"), PanelScript::Default);
        assert_eq!(script("en"), PanelScript::Default);
    }
}
