//! The font pickers of ADVANCED: a field that narrows the installed families as it is typed in, and the list under it.

use std::{iter, rc::Rc};

use gpui_kit::{App, Context, Div, Focusable, SharedString, Window, base::Align, div, prelude::*, px};
use tweak_theme::Knobs;
use tweak_ui::{
    look, tokens,
    widgets::{Anchored, Dropdown, MenuEvent, Press, icon, icon_button},
};

use super::rows::item;
use crate::{
    settings::{Setting, SettingsView, index::Fold, view::Menu},
    ui::{assets::Icon, input::field, key, text::t},
};

/// A picker's width; its list is wider, for the longer names.
const WIDTH: f32 = 176.;
const LIST_WIDTH: f32 = 260.;

pub(super) const LOOK_FONT: Setting = Setting::bare(key::LOOK_FONT).folded(Fold::Advanced);
pub(super) const LOOK_MONO: Setting = Setting::bare(key::LOOK_MONO).folded(Fold::Advanced);

/// The two faces the theme names.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Face {
    Ui,
    Mono,
}

impl Face {
    pub(super) const ALL: [Self; 2] = [Self::Ui, Self::Mono];

    pub(super) fn setting(self) -> &'static Setting {
        match self {
            Face::Ui => &LOOK_FONT,
            Face::Mono => &LOOK_MONO,
        }
    }

    /// Its key in the theme file.
    fn knob(self) -> &'static str {
        match self {
            Face::Ui => "font",
            Face::Mono => "mono",
        }
    }

    pub(super) fn current(self, knobs: &Knobs) -> &str {
        match self {
            Face::Ui => &knobs.font,
            Face::Mono => &knobs.mono,
        }
    }

    fn set(self, knobs: &mut Knobs, family: &str) {
        match self {
            Face::Ui => knobs.font = family.into(),
            Face::Mono => knobs.mono = family.into(),
        }
    }
}

#[derive(PartialEq)]
pub(in crate::settings) struct Matches {
    face: Face,
    rows: Rc<[SharedString]>,
    with_default: bool,
    current: Option<usize>,
}

impl SettingsView {
    pub(super) fn fonts(&self, cx: &Context<Self>) -> [Anchored<Div>; 2] {
        Face::ALL.map(|face| item(face.setting(), cx).child(self.font_picker(face, cx)))
    }

    /// The rows of the open list: DEFAULT (the preset's and the language's face), then the installed families. What is
    /// typed narrows them to the families that hold it, DEFAULT out; the face's own name, as the field shows it, is no search.
    /// Whether DEFAULT is first comes with them.
    fn font_choices(&self, face: Face, cx: &App) -> (Vec<SharedString>, bool) {
        let families = self.look_fields.families.as_deref().unwrap_or_default();
        let typed = self.look_fields.face(face).read(cx).value().trim().to_lowercase();
        if typed.is_empty() || typed == face.current(look::knobs(cx)).to_lowercase() {
            return (iter::once(t(cx, key::LOOK_FONT_DEFAULT)).chain(families.iter().cloned()).collect(), true);
        }
        (families.iter().filter(|family| family.to_lowercase().contains(&typed)).cloned().collect(), false)
    }

    fn font_picker(&self, face: Face, cx: &Context<Self>) -> Dropdown {
        let tk = tokens(cx);
        let state = self.look_fields.face(face);
        let matches = match &self.menu {
            Some(Menu::Font(found)) if found.face == face => Some(found),
            _ => None,
        };
        let open = matches.is_some();
        let rows = matches.map(|m| m.rows.clone()).unwrap_or_default();
        let current = matches.and_then(|m| m.current);
        let id = face as usize;
        let name = t(cx, face.setting().title);
        let list =
            icon_button(("font-list", id), t(cx, key::LOOK_FONT_LIST), icon(Icon::ChevronDown.path(), 11., tk.color.text_3), 20., cx)
                .h_full()
                .on_press(cx.listener(move |view, _, _, cx| view.open_font_list(face, !open, cx)));
        let trigger = div().id(("font", id)).w(px(WIDTH)).child(field(state, name.clone(), cx).w_full().trailing(list));
        let view = cx.weak_entity();
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            view.update(cx, |view, cx| match event {
                MenuEvent::Open(true) => view.open_font_list(face, true, cx),
                // The field shows the face again, whatever was typed and left.
                MenuEvent::Open(false) => {
                    view.open_font_list(face, false, cx);
                    view.fonts_follow(window, cx);
                }
                MenuEvent::Pick(at) => view.pick_font(face, at, window, cx),
            })
            .ok();
        };
        let shown = open && !rows.is_empty();
        Dropdown::windowed(move |_| trigger, name, rows, current, px(LIST_WIDTH), on_event)
            .editable(&state.focus_handle(cx))
            .width(px(LIST_WIDTH))
            .align(Align::End)
            .open(shown)
    }

    /// The families are listed once, when a picker first opens.
    pub(super) fn open_font_list(&mut self, face: Face, open: bool, cx: &mut Context<Self>) {
        if open && self.look_fields.families.is_none() {
            self.look_fields.families = Some(cx.text_system().all_font_names().into_iter().map(Into::into).collect());
        }
        self.menu = open.then(|| {
            let (rows, with_default) = self.font_choices(face, cx);
            let current = rows.iter().position(|row| **row == *face.current(look::knobs(cx)));
            Menu::Font(Matches { face, rows: rows.into(), current, with_default })
        });
        cx.notify();
    }

    fn pick_font(&mut self, face: Face, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Menu::Font(found)) = &self.menu else { return };
        if found.face != face {
            return;
        }
        if let Some(family) = found.rows.get(at) {
            let default = found.with_default && at == 0;
            self.settings.update(cx, |settings, cx| match default {
                true => settings.forget(face.knob(), cx),
                false => settings.tweak(|knobs| face.set(knobs, family), cx),
            });
        }
        self.menu = None;
        self.fonts_follow(window, cx);
        cx.notify();
    }

    /// Enter takes the family typed in, or the first the typing narrowed the list to; with none, the face stays.
    pub(super) fn keep_face(&mut self, face: Face, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(&self.menu, Some(Menu::Font(found)) if found.face == face) {
            self.open_font_list(face, true, cx);
        }
        if let Some(Menu::Font(found)) = &self.menu
            && !found.with_default
            && !found.rows.is_empty()
        {
            let typed = self.look_fields.face(face).read(cx).value().trim().to_lowercase();
            let at = found.rows.iter().position(|row| row.to_lowercase() == typed).unwrap_or(0);
            self.pick_font(face, at, window, cx);
        } else {
            self.open_font_list(face, false, cx);
            self.fonts_follow(window, cx);
        }
    }
}
