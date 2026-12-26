//! What a row says of its game beside its name: its run, an update, the engines on with a trainer for it. Made on
//! input, never while drawing.

#[cfg(test)]
mod tests;

use client::library::Game;
use gpui_kit::SharedString;
use model::EngineId;
use tweak_ui::Role;

/// A badge, or with dots its dot: a framed one is a ring.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub word: SharedString,
    pub role: Role,
    pub framed: bool,
}

/// What the run is doing with a game.
#[derive(Clone, Copy, PartialEq)]
pub enum Run {
    Idle,
    /// Under way, not live yet.
    Waiting,
    Live,
}

/// An engine on, as its badge shows it.
pub struct Engine {
    pub id: EngineId,
    pub tag: SharedString,
    pub role: Role,
}

pub struct Words {
    pub live: SharedString,
    pub waiting: SharedString,
    pub update: SharedString,
    pub no_trainer: SharedString,
}

/// How every row shows its marks now.
pub struct Look<'a> {
    /// Those on, in the app's order.
    pub engines: &'a [Engine],
    pub words: &'a Words,
    /// One engine on shows its own mark: the library has no catalog, so few of its games have a trainer.
    pub alone_marked: bool,
}

/// The badge's hue of the engine at `place` in the app's order: told apart from the signals, and from each other.
pub fn hue(place: usize) -> Role {
    match place {
        0 => Role::Mark,
        1 => Role::Info,
        _ => Role::Neutral,
    }
}

/// `game`'s marks in order, and whether no engine on has a trainer for it (its name faint). `count` words a tab that
/// holds several trainers.
pub fn marks(game: &Game, run: Run, look: &Look, count: impl Fn(&str, usize) -> SharedString) -> (Vec<Mark>, bool) {
    let words = look.words;
    let mark = |word: &SharedString, role, framed| Mark { word: word.clone(), role, framed };
    let mut marks = Vec::new();
    match run {
        Run::Live => marks.push(mark(&words.live, Role::Accent, false)),
        Run::Waiting => marks.push(mark(&words.waiting, Role::Accent, true)),
        Run::Idle => {}
    }
    if game.update_pending() {
        marks.push(mark(&words.update, Role::Warning, false));
    }
    let in_use = |engine: &&Engine| Some(&engine.id) == game.engine.as_ref();
    let shown = look.engines.len() > 1 || look.alone_marked;
    let mut none = true;
    // The one the page opens on first, washed; the others framed.
    for engine in look.engines.iter().filter(in_use).chain(look.engines.iter().filter(|engine| !in_use(engine))) {
        let Some(tab) = game.tabs.iter().find(|tab| tab.engine == engine.id) else { continue };
        none = false;
        if shown {
            let held = tab.choices().count();
            let word = if held > 1 { count(&engine.tag, held) } else { engine.tag.clone() };
            marks.push(Mark { word, role: engine.role, framed: !in_use(&engine) });
        }
    }
    if none {
        marks.push(mark(&words.no_trainer, Role::Neutral, true));
    }
    (marks, none)
}
