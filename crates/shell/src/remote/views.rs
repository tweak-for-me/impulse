//! The panel's views, each made from the owners' state as it is now.

use std::collections::HashMap;

use client::{
    Load,
    api::{self, CheatRow, Collection, Control, Game, PanelScript, RunState, Section, View},
    bindings,
    trainer::{PINNED, PanelLine as Line, Sheet},
};
use gpui_kit::{App, Entity};
use i18n::{Arg, Language};

use super::{Handles, listed_open, publish::Shown};
use crate::{
    cheats::{kinds_of, section},
    library::Library,
    run::{Runs, State as Play},
    trainer::Trainers,
    ui::{
        fonts::Fonts,
        key,
        text::{Texts, failed, t, text, tf, why},
    },
};

/// The window's theme with no backdrop: the panel's page has no stage behind a face, so a blur only costs a phone.
pub(super) fn theme(cx: &App) -> View {
    let mut theme = tweak_ui::look::theme(cx);
    let material = &mut theme.material;
    for face in [&mut material.panel, &mut material.pop, &mut material.bar] {
        face.backdrop = None;
    }
    let fonts = cx.global::<Fonts>().for_theme(&theme);
    View::Theme { vars: tweak_theme::css(&theme), fonts }
}

pub(super) fn locale(cx: &App) -> View {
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

pub(super) fn games(handles: &mut Handles, library: &Entity<Library>, trainers: &Entity<Trainers>, runs: &Entity<Runs>, cx: &App) -> View {
    let (library, trainers, runs) = (library.read(cx), trainers.read(cx), runs.read(cx));
    let games = library.games().iter().map(|game| {
        let profile = trainers.game_profile(&game.id);
        Game {
            game: handles.of(&game.id),
            name: game.name.to_string(),
            favorite: profile.favorite,
            hidden: profile.hidden,
            open: library.open_id() == Some(&game.id),
            live: runs.live_game() == Some(&game.id),
            blocked: runs.blocked(game, cx).map(|reason| t(cx, reason.text(runs.quit_first(&game.id))).to_string()),
            art: game.thumbnail.is_some(),
        }
    });
    View::Library { games: games.collect() }
}

/// The open game's trainer as the panel shows it.
pub(super) fn trainer(generation: u32, handles: &mut Handles, library: &Entity<Library>, trainers: &Entity<Trainers>, cx: &App) -> View {
    let Some(game) = listed_open(library.read(cx)) else {
        return View::Trainer { sheet: generation, game: None, profile: None, trainer: api::Sheet::None };
    };
    let trainers = trainers.read(cx);
    let sheet = match trainers.get(&game.id) {
        Some(Load::Ready(sheet)) => ready(sheet, cx),
        Some(Load::Failed(failure)) => api::Sheet::Failed { why: failed(cx, key::CHEATS_FAILED_BODY, failure).to_string() },
        Some(Load::Pending) => api::Sheet::Pending,
        None if trainers.is_loading(&game.id) => api::Sheet::Pending,
        None => api::Sheet::None,
    };
    let profile = trainers.sheet(&game.id).map(profile_of);
    View::Trainer { sheet: generation, game: Some(handles.of(&game.id)), profile, trainer: sheet }
}

/// The same after a restart of the app: a page left open keeps a choice for it.
fn profile_of(sheet: &Sheet) -> u32 {
    gpui_kit::hash(&sheet.trainer) as u32
}

pub(super) fn collections(generation: u32, library: &Entity<Library>, trainers: &Entity<Trainers>, cx: &App) -> View {
    let trainers = trainers.read(cx);
    let open = listed_open(library.read(cx)).and_then(|game| Some((trainers.trainer_profile(&game.id), trainers.sheet(&game.id)?)));
    let Some((profile, sheet)) = open else {
        return View::Collections { sheet: generation, profile: None, collections: vec![] };
    };
    let places = if profile.collections.is_empty() { HashMap::new() } else { sheet.places() };
    let collections = profile.collections.iter().map(|kept| Collection {
        id: kept.id,
        name: kept.name.clone(),
        icon: kept.icon.clone(),
        color: kept.color,
        mods: kept.members().filter_map(|id| Some((*places.get(id)? as u32, kept.mods.get(id).copied()))).collect(),
    });
    let collections = collections.collect();
    View::Collections { sheet: generation, profile: Some(profile_of(sheet)), collections }
}

fn ready(sheet: &Sheet, cx: &App) -> api::Sheet {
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
    api::Sheet::Ready { sections, cheats }
}

/// The open game's values, the run's one-time writes taken and its refusals.
pub(super) fn values(sheet: u32, library: &Entity<Library>, trainers: &Entity<Trainers>, runs: &Entity<Runs>, cx: &App) -> View {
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
            collection: None,
        };
    };
    let readout = runs.read(cx).readout(game, cx).map(|r| r.read(cx));
    let values = open.values.clone();
    let mut waits = Vec::with_capacity(values.len());
    let (mut sent, mut reported) = (Vec::new(), Vec::new());
    let mut active = false;
    for at in 0..values.len() {
        waits.push(open.waits(at));
        active |= open.is_live(at);
        if let Some(value) = open.sent(at) {
            sent.push((at as u32, value));
        }
        if let Some(value) = readout.and_then(|r| r.value(at)).and_then(|v| open.reported(at, v)) {
            reported.push((at as u32, value));
        }
    }
    let mut refused: Vec<(u32, String)> =
        (runs.read(cx).refusals(game, cx).into_iter().flatten()).map(|(&at, failure)| (at as u32, why(cx, failure).to_string())).collect();
    refused.sort_unstable_by_key(|(at, _)| *at);
    let collection = open.activated().filter(|_| runs.read(cx).is_live(game, cx)).map(|active| active.collection);
    View::Values { sheet, values, waits, sent, refused, reported, can_reset: active && open.can_reset(), collection }
}

pub(super) fn engines(sheet: u32, handles: &mut Handles, library: &Library, runs: &Runs, cx: &App) -> View {
    let Some(game) = listed_open(library) else {
        return View::Engines { sheet, game: None, tabs: vec![], chosen: 0 };
    };
    let (choices, chosen) = library.engines(cx).choices(game).unwrap_or_default();
    let tabs = choices
        .into_iter()
        .map(|engine| {
            let at = handles.engines.iter().position(|id| id == &engine.id).unwrap_or_else(|| {
                handles.engines.push(engine.id.clone());
                handles.engines.len() - 1
            });
            let badge = game
                .offer_for(&engine.id)
                .map_or_else(|| t(cx, key::PAGE_TAB_NONE), |offer| tf(cx, key::PAGE_TAB_MODS, &[("count", Arg::Num(offer.cheats.into()))]));
            api::EngineTab {
                engine: at as u32,
                name: text(cx, &engine.name).to_string(),
                badge: badge.to_string(),
                live: runs.live_on(&game.id, &engine.id),
            }
        })
        .collect();
    View::Engines { sheet, game: Some(handles.of(&game.id)), tabs, chosen: chosen as u32 }
}

pub(super) fn run(shown: &Shown, handles: &mut Handles, library: &Library, runs: &Runs, cx: &App) -> View {
    let open = listed_open(library);
    let game = open.map(|game| &game.id);
    let (state, reason) = match game.map(|game| (runs.state(game, cx), runs.ended_by_itself(game, cx).is_some())) {
        Some((Play::Starting(_), _)) => (RunState::Starting, None),
        Some((Play::Live, _)) => (RunState::Live, None),
        Some((Play::Stopping, _)) => (RunState::Stopping, None),
        // Its trainer may have left mods on.
        Some((Play::Failed(error), true)) => (RunState::Failed, Some(tf(cx, key::REMOTE_RUN_ENDED, &[("why", Arg::Str(&why(cx, error)))]))),
        Some((Play::Failed(error), false)) => (RunState::Failed, Some(why(cx, error))),
        _ => (RunState::Idle, None),
    };
    let reason = reason.map(|reason| reason.to_string());
    let conflict = (runs.needs_warning() && open.is_some_and(|game| runs.can_start(game, cx))).then(|| api::Conflict {
        title: t(cx, key::RUN_CONFLICT_TITLE).to_string(),
        body: t(cx, key::RUN_CONFLICT_BODY).to_string(),
        confirm: t(cx, key::RUN_ATTACH).to_string(),
    });
    View::Run {
        state,
        game: game.map(|game| handles.of(game)),
        sheet: shown.sheet,
        run: shown.run_handle(),
        since: shown.since.filter(|_| game == runs.live_game()),
        why: reason,
        conflict,
    }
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
