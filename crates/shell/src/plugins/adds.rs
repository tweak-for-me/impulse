//! What a plugin adds, in words: a part by its place, a line each.

use gpui_kit::{App, Div, SharedString};
use i18n::{Arg, Key};
use model::{
    extensions::Slot,
    market::{Kind, Part, Place},
};

use super::access::line;
use crate::ui::{
    assets::Icon,
    key::*,
    text::{t, tf},
};

pub(super) fn kind(k: Kind) -> Key {
    match k {
        Kind::Themes => PLUGINS_KIND_THEMES,
        Kind::Interface => PLUGINS_KIND_INTERFACE,
        Kind::Maps => PLUGINS_KIND_MAPS,
        Kind::Tables => PLUGINS_KIND_TABLES,
        Kind::Automation => PLUGINS_KIND_AUTOMATION,
        Kind::Pins => PLUGINS_KIND_PINS,
        Kind::Tools => PLUGINS_KIND_TOOLS,
    }
}

pub(super) fn place(place: &Place, cx: &App) -> SharedString {
    let key = match place {
        Place::Look => PLUGINS_KIND_THEMES,
        Place::Maps => PLUGINS_KIND_MAPS,
        Place::PinStyle => PLUGINS_KIND_PINS,
        Place::TablePack => PLUGINS_KIND_TABLES,
        Place::Other(name) => return name.clone().into(),
        Place::Slot(slot) => match slot {
            Slot::Home => PLUGINS_PLACE_HOME,
            Slot::Session => PLUGINS_PLACE_SESSION,
            Slot::Autofind => PLUGINS_PLACE_FOUND,
            Slot::Panel | Slot::Info => PLUGINS_PLACE_PAGE,
            Slot::Dock => PLUGINS_PLACE_OVERLAY,
            Slot::Status => PLUGINS_PLACE_STATUS,
            Slot::Settings => PLUGINS_PLACE_SETTINGS,
            Slot::Tables => PLUGINS_KIND_TABLES,
            Slot::Menu => PLUGINS_PLACE_MENU,
            Slot::Command => PLUGINS_PLACE_COMMAND,
            Slot::Search => PLUGINS_PLACE_SEARCH,
            Slot::Background => PLUGINS_PLACE_BACKGROUND,
            Slot::Automation => PLUGINS_KIND_AUTOMATION,
        },
    };
    t(cx, key)
}

/// What a part of this place is.
pub(super) fn what(part: &Part, cx: &App) -> SharedString {
    let key = match &part.place {
        Place::Look => return looks(1, cx),
        Place::Maps => PLUGINS_ADDS_MAPS,
        Place::PinStyle => PLUGINS_ADDS_PINS,
        Place::TablePack => PLUGINS_ADDS_PACK,
        Place::Other(_) => return place(&part.place, cx),
        Place::Slot(slot) => match slot {
            Slot::Home => PLUGINS_ADDS_HOME,
            Slot::Session => PLUGINS_ADDS_SESSION,
            Slot::Autofind => PLUGINS_ADDS_FOUND,
            Slot::Dock => PLUGINS_ADDS_DOCK,
            Slot::Panel | Slot::Info => PLUGINS_ADDS_PANEL,
            Slot::Status => PLUGINS_ADDS_STATUS,
            Slot::Menu => PLUGINS_ADDS_MENU,
            Slot::Command => PLUGINS_ADDS_COMMAND,
            Slot::Settings => PLUGINS_ADDS_SETTINGS,
            Slot::Tables => PLUGINS_ADDS_TABLES,
            Slot::Search => PLUGINS_ADDS_SEARCH,
            Slot::Background => PLUGINS_ADDS_BACKGROUND,
            Slot::Automation => PLUGINS_ADDS_AUTOMATION,
        },
    };
    t(cx, key)
}

fn looks(count: usize, cx: &App) -> SharedString {
    tf(cx, PLUGINS_ADDS_LOOKS, &[("count", Arg::Num(count as f64))])
}

/// [`what`] with its name, where it can have several of them or what it is leaves a question.
pub(super) fn label(part: &Part, cx: &App) -> SharedString {
    let what = what(part, cx);
    let alone = match &part.place {
        Place::Maps | Place::TablePack => true,
        Place::Slot(slot) => slot.replacement() || matches!(slot, Slot::Settings | Slot::Tables),
        _ => false,
    };
    if alone { what } else { named(&what, &part.title, cx) }
}

fn named(what: &str, title: &str, cx: &App) -> SharedString {
    tf(cx, PLUGINS_ITEM, &[("title", Arg::Str(title)), ("place", Arg::Str(what))])
}

/// What a plugin adds, a line each: its looks are one.
pub(super) fn labels(parts: &[Part], cx: &App) -> Vec<(Icon, SharedString)> {
    let (themes, rest): (Vec<_>, Vec<_>) = parts.iter().partition(|part| part.place == Place::Look);
    let all = themes.iter().map(|part| part.title.as_str()).collect::<Vec<_>>().join(", ");
    let themes = (!themes.is_empty()).then(|| (glyph(&Place::Look), named(&looks(themes.len(), cx), &all, cx)));
    themes.into_iter().chain(rest.iter().map(|part| (glyph(&part.place), label(part, cx)))).collect()
}

pub(super) fn parts(parts: &[Part], cx: &App) -> Vec<Div> {
    labels(parts, cx).into_iter().map(|(glyph, label)| line(glyph, label, false, cx)).collect()
}

/// That a look of it moves, and what decides whether it does.
pub(super) fn moving(cx: &App) -> Div {
    line(Icon::Zap, t(cx, PLUGINS_ADDS_EFFECTS), false, cx)
}

pub(super) fn glyph(place: &Place) -> Icon {
    match place {
        Place::Look => Icon::Palette,
        Place::Maps => Icon::Map,
        Place::PinStyle => Icon::Pin,
        Place::TablePack | Place::Slot(Slot::Tables) => Icon::Table,
        Place::Other(_) => Icon::Info,
        Place::Slot(slot) => match slot {
            Slot::Home => Icon::Screen,
            Slot::Autofind => Icon::Place,
            Slot::Panel | Slot::Info => Icon::Mods,
            Slot::Dock | Slot::Tables => Icon::Layers,
            Slot::Status => Icon::Minus,
            Slot::Settings => Icon::Settings,
            Slot::Menu => Icon::More,
            Slot::Command => Icon::Keyboard,
            Slot::Search => Icon::Search,
            Slot::Session | Slot::Background => Icon::Clock,
            Slot::Automation => Icon::Zap,
        },
    }
}
