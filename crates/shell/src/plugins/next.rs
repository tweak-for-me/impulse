use client::{library::GameId, plugins::Plugins as Client};
use gpui_kit::{App, Entity, FocusHandle, Focusable, SharedString, Window, prelude::*};
use i18n::{Arg, Key};
use model::{
    Installed, Value,
    extensions::{Slot, qualified},
    market::{Part, Place},
};
use tweak_ui::{
    Role, tokens,
    widgets::{Callout, Press, Size, Variant, button, callout, hint},
};

use super::{Plugins, Request, TryLook, adds, fields};
use crate::ui::{
    assets::Icon,
    dialog::Kept,
    key::*,
    text::{t, tf, why},
};

/// How many of the games with a new map are named.
const NAMED: usize = 3;

#[derive(Debug, PartialEq)]
enum Next<'a> {
    Fill(&'a str),
    Try,
    Replace(Slot, &'a str),
    Show(&'a Part),
    Map(&'a (GameId, SharedString)),
    Open,
}

fn next<'a>(missing: Option<&'a str>, theme: bool, parts: &[&'a Part], mapped: &'a [(GameId, SharedString)]) -> Next<'a> {
    if let Some(key) = missing {
        return Next::Fill(key);
    }
    if theme {
        return Next::Try;
    }
    for &part in parts {
        if let Place::Slot(slot) = part.place
            && slot.replacement()
        {
            return Next::Replace(slot, &part.id);
        }
    }
    let visible = |part: &&&Part| matches!(part.place, Place::Slot(slot) if slot.visual());
    let shown = parts.iter().find(|p| p.place.slot() == Some(Slot::Tables)).or_else(|| parts.iter().find(visible));
    shown.copied().map(Next::Show).or_else(|| mapped.first().map(Next::Map)).unwrap_or(Next::Open)
}

fn step_for<'a>(p: &'a Installed, client: &Client, mapped: &'a [(GameId, SharedString)]) -> Next<'a> {
    let empty = |value: &Value| matches!(value, Value::Text(text) if text.trim().is_empty());
    let missing = p.settings.iter().zip(&p.values).find(|(setting, value)| setting.required && empty(value));
    // A part switched off has nowhere to show, and one in its place has nothing to replace.
    let waits = |part: &&Part| part.place.slot().is_none_or(|slot| client.chosen(&p.id, slot, &part.id) != slot.replacement());
    let parts: Vec<_> = p.parts.iter().filter(waits).collect();
    next(missing.map(|(setting, _)| setting.id.as_str()), !p.looks.is_empty(), &parts, mapped)
}

/// What the part of a place is now, and when it shows.
pub fn shows(slot: Slot) -> (Key, Key) {
    match slot {
        Slot::Dock => (PLUGINS_NEXT_DOCK, PLUGINS_NEXT_DOCK_HINT),
        Slot::Status => (PLUGINS_NEXT_STATUS, PLUGINS_NEXT_STATUS_HINT),
        Slot::Settings => (PLUGINS_NEXT_SETTINGS, PLUGINS_NEXT_SETTINGS_HINT),
        _ => (PLUGINS_NEXT_PANEL, PLUGINS_NEXT_PANEL_HINT),
    }
}

pub(super) fn destination(place: &Place, key: String) -> Request {
    match place {
        Place::TablePack => Request::ChooseTables,
        Place::Slot(Slot::Tables) => Request::FindTables,
        Place::Slot(Slot::Settings) => Request::Extra(key),
        _ => Request::Where(key),
    }
}

pub(super) fn offer(
    plugins: &Entity<Plugins>,
    p: &Installed,
    look: usize,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Option<Callout> {
    let owner = plugins.read(cx);
    if owner.added.as_ref() != Some(&p.id) || !p.enabled || p.failure.is_some() || owner.client().safe_mode() {
        return None;
    }
    let (revision, busy) = (owner.revision, owner.busy);
    let works = || tf(cx, PLUGINS_NEXT_TABLES, &[("name", Arg::Str(&p.name))]);
    let mut glyph = Icon::Check;
    let mut placed = false;
    let mut missing = None;
    let (title, about, action) = match step_for(p, owner.client(), &owner.mapped) {
        Next::Fill(key) => {
            (glyph, missing) = (Icon::Settings, Some(key.to_owned()));
            (t(cx, PLUGINS_NEXT_FILL), None, t(cx, PLUGINS_NEXT_SAVE))
        }
        Next::Try => (t(cx, PLUGINS_NEXT_THEME), Some(t(cx, PLUGINS_TRYING_HINT)), t(cx, PLUGINS_USE)),
        Next::Replace(slot, _) => {
            let place = adds::place(&Place::Slot(slot), cx);
            (tf(cx, PLUGINS_NEXT_PLACE, &[("place", Arg::Str(&place))]), Some(t(cx, PLUGINS_ONE_HINT)), t(cx, PLUGINS_NEXT_USE))
        }
        Next::Show(part) => match part.place {
            Place::TablePack => (works(), None, t(cx, PAGE_TABLES_CHOOSE)),
            Place::Slot(Slot::Tables) => (works(), Some(t(cx, PLUGINS_NEXT_FINDER_HINT)), t(cx, PLUGINS_NEXT_FIND)),
            _ => {
                let slot = part.place.slot().unwrap_or(Slot::Panel);
                placed = slot != Slot::Settings;
                let (title, about) = shows(slot);
                (t(cx, title), Some(t(cx, about)), t(cx, PLUGINS_SHOW_WHERE))
            }
        },
        Next::Map((_, game)) => {
            let mut names = owner.mapped.iter().take(NAMED).map(|(_, name)| name.as_ref()).collect::<Vec<_>>().join(", ");
            if owner.mapped.len() > NAMED {
                names.push_str("...");
            }
            let title = tf(cx, PLUGINS_NEXT_MAPS, &[("count", Arg::Num(owner.mapped.len() as f64))]);
            (title, Some(names.into()), tf(cx, PLUGINS_NEXT_MAP_OPEN, &[("game", Arg::Str(game))]))
        }
        Next::Open if !owner.browser.is_open(cx) => return None,
        Next::Open => (works(), None, t(cx, PLUGINS_OPEN)),
    };
    let mut offer = callout(Role::Accent, title.clone()).glyph(glyph.path());
    if let Some(about) = about {
        offer = offer.description(about);
    }
    let filling = missing.is_some();
    let mut typed = None;
    if let Some((field, input)) = missing.and_then(|key| fields::one(plugins, p, &key, window, cx)) {
        let refused = plugins.read(cx).failure().map(|f| hint(why(cx, f), cx).text_color(tokens(cx).color.danger.ink));
        offer = offer.body(field.children(refused));
        typed = input;
    }
    let (owner, id, taken) = (plugins.clone(), p.id.clone(), focus.clone());
    let primary = button("next", action, Variant::Solid, Role::Accent, Size::Sm, cx)
        .aria_description(title)
        .track_focus(focus)
        .on_press_unless(busy, move |_, window, cx| {
            // The field saves as it loses the focus; the card then has the step after it, on the same button.
            if filling {
                return match typed.as_ref().filter(|input| input.read(cx).value().trim().is_empty()) {
                    Some(input) => input.focus_handle(cx).focus(window, cx),
                    None => taken.focus(window, cx),
                };
            }
            owner.update(cx, |owner, cx| {
                if owner.revision != revision || owner.added.as_ref() != Some(&id) {
                    return;
                }
                let Some(p) = owner.installed(&id) else { return };
                let request = match step_for(p, owner.client(), &owner.mapped) {
                    Next::Replace(slot, key) => {
                        owner.choose(id.clone(), slot, key.to_owned(), true, cx);
                        None
                    }
                    Next::Try => {
                        cx.emit(TryLook(id.clone(), look));
                        owner.browser.close(window, cx);
                        None
                    }
                    Next::Show(part) => Some(destination(&part.place, qualified(&id, &part.id))),
                    Next::Map((game, _)) => Some(Request::OpenMap(game.clone())),
                    Next::Fill(_) | Next::Open => Some(Request::Present(id.clone(), None)),
                };
                if let Some(request) = request {
                    owner.browser.close(window, cx);
                    cx.emit(request);
                }
                owner.added = None;
                cx.notify();
            });
        });
    let owner = plugins.clone();
    let caption = if placed { PLUGINS_PLACE_IT } else { PLUGINS_NOT_NOW };
    let other = button("later", t(cx, caption), Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(move |_, window, cx| {
        owner.update(cx, |p, cx| {
            p.added = None;
            if placed {
                p.browser.close(window, cx);
                cx.emit(Request::Places);
            }
            cx.notify();
        })
    });
    Some(offer.actions([primary, other]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_required_value_precedes_use_and_the_finder_precedes_its_settings() {
        let part = |slot, id: &str| Part { id: id.into(), title: id.into(), place: Place::Slot(slot), description: None };
        let all = [part(Slot::Settings, "settings"), part(Slot::Tables, "tables"), part(Slot::Home, "home")];
        let parts = all.each_ref();
        assert_eq!(next(Some("required"), true, &parts, &[]), Next::Fill("required"));
        assert_eq!(next(None, true, &parts, &[]), Next::Try);
        assert_eq!(next(None, false, &parts, &[]), Next::Replace(Slot::Home, "home"));
        assert_eq!(next(None, false, &parts[..2], &[]), Next::Show(parts[1]));
        let mapped = [(GameId::parse("wand:nioh-3").unwrap(), "Nioh 3".into())];
        assert_eq!(next(None, false, &[], &mapped), Next::Map(&mapped[0]));
        assert_eq!(next(None, false, &[], &[]), Next::Open);
    }
}
