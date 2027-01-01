//! The look's text fields: the colors set by hand, a saved look's name and the two font pickers' (`fonts.rs`). A color is
//! kept on Enter or blur, the name on Enter, then every field shows the look again, so one that did not parse shows
//! what is drawn.

use std::array;

use gpui_kit::{
    Context, Entity, Focusable, SharedString, Window,
    component::input::{InputEvent, InputState},
};
use i18n::Key;
use tweak_theme::{Oklch, Overrides};
use tweak_ui::look;

use super::fonts::Face;
use crate::{
    settings::SettingsView,
    ui::{Look, input::input, key},
};

/// An `overrides` key, its name and its value, in the order the fields show.
type Color = (&'static str, Key, fn(&Overrides) -> Option<Oklch>);
pub(super) const COLORS: [Color; 6] = [
    ("page", key::LOOK_COLOR_PAGE, |set| set.page),
    ("text", key::LOOK_COLOR_TEXT, |set| set.text),
    ("success", key::LOOK_COLOR_SUCCESS, |set| set.success),
    ("warning", key::LOOK_COLOR_WARNING, |set| set.warning),
    ("danger", key::LOOK_COLOR_DANGER, |set| set.danger),
    ("info", key::LOOK_COLOR_INFO, |set| set.info),
];

#[derive(Clone, Copy)]
enum Field {
    Name,
    Rename,
    Face(Face),
    Color(usize),
}

pub(in crate::settings) struct LookFields {
    pub name: Entity<InputState>,
    /// The name of the saved look being renamed.
    pub rename: Entity<InputState>,
    pub ui: Entity<InputState>,
    pub mono: Entity<InputState>,
    pub colors: [Entity<InputState>; COLORS.len()],
    /// The installed font families, listed when a font picker first opens.
    pub families: Option<Vec<SharedString>>,
}

impl LookFields {
    pub fn new(window: &mut Window, cx: &mut Context<SettingsView>) -> Self {
        cx.observe_global_in::<Look>(window, |view, window, cx| {
            let fields = &view.look_fields;
            if !Face::ALL.into_iter().any(|face| fields.face(face).focus_handle(cx).is_focused(window)) {
                view.fonts_follow(window, cx);
            }
        })
        .detach();
        let mut field = |placeholder, which| {
            let (state, relabel) = input(placeholder, window, cx);
            relabel.detach();
            cx.subscribe_in(&state, window, move |view, _, event: &InputEvent, window, cx| match (which, event) {
                (Field::Name, InputEvent::PressEnter { .. }) => view.save_look(window, cx),
                (Field::Rename, InputEvent::PressEnter { .. } | InputEvent::Blur) => view.keep_rename(cx),
                // Typing is a search: the list opens under the field.
                (Field::Face(face), InputEvent::Change) => view.open_font_list(face, true, cx),
                (Field::Face(face), InputEvent::PressEnter { .. }) => view.keep_face(face, window, cx),
                (Field::Face(_), InputEvent::Blur) => view.fonts_follow(window, cx),
                (Field::Color(at), InputEvent::PressEnter { .. } | InputEvent::Blur) => view.keep_color(at, window, cx),
                _ => {}
            })
            .detach();
            state
        };
        Self {
            name: field(key::LOOK_NAME, Field::Name),
            rename: field(key::LOOK_NAME, Field::Rename),
            ui: field(Face::Ui.setting().title, Field::Face(Face::Ui)),
            mono: field(Face::Mono.setting().title, Field::Face(Face::Mono)),
            colors: array::from_fn(|at| field(key::LOOK_COLOR_UNSET, Field::Color(at))),
            families: None,
        }
    }

    pub(super) fn face(&self, face: Face) -> &Entity<InputState> {
        match face {
            Face::Ui => &self.ui,
            Face::Mono => &self.mono,
        }
    }
}

impl SettingsView {
    pub(super) fn fonts_follow(&self, window: &mut Window, cx: &mut Context<Self>) {
        for face in Face::ALL {
            let state = self.look_fields.face(face);
            let name = face.current(look::knobs(cx));
            if state.read(cx).value() != name {
                let name = name.to_owned();
                state.update(cx, |state, cx| state.set_value(name, window, cx));
            }
        }
    }

    /// The fields show the look drawn: after a preset, a paste, a load or a field kept.
    pub(in crate::settings) fn fields_follow(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.fonts_follow(window, cx);
        let set = self.settings.read(cx).colors(cx);
        let colors = COLORS.map(|(_, _, of)| of(&set).map(|color| format!("#{:06X}", color.hex())).unwrap_or_default());
        for (state, text) in self.look_fields.colors.iter().zip(colors) {
            if state.read(cx).value() != text.as_str() {
                state.update(cx, |state, cx| state.set_value(text, window, cx));
            }
        }
    }

    fn keep_color(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.look_fields.colors[at].read(cx).value().trim().to_owned();
        if let Some(color) = hex(&text) {
            self.settings.update(cx, |settings, cx| settings.recolor(COLORS[at].0, color, cx));
        }
        self.fields_follow(window, cx);
    }

    /// The saved look `id` shows its `name` in a field, to edit.
    pub(super) fn start_rename(&mut self, id: u32, name: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.look_fields.rename.update(cx, |state, cx| {
            state.set_value(name, window, cx);
            state.focus(window, cx);
        });
        self.renaming = Some(id);
        cx.notify();
    }

    /// Enter or leaving the field keeps the new name; an empty one is no rename.
    fn keep_rename(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.renaming.take() else { return };
        let name = self.look_fields.rename.read(cx).value().to_string();
        if !name.trim().is_empty() {
            self.refused = self.settings.update(cx, |settings, cx| settings.rename_look(id, &name, cx)).err();
        }
        cx.notify();
    }

    pub(super) fn save_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.look_fields.name.read(cx).value().to_string();
        self.refused = self.settings.update(cx, |settings, cx| settings.save_look(&name, cx)).err();
        if self.refused.is_none() {
            self.look_fields.name.update(cx, |state, cx| state.set_value("", window, cx));
        }
        cx.notify();
    }
}

/// `#RRGGBB` (the `#` optional) as a color, nothing as none; anything else is no answer.
fn hex(text: &str) -> Option<Option<u32>> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    match digits.len() {
        0 => Some(None),
        6 if digits.bytes().all(|b| b.is_ascii_hexdigit()) => u32::from_str_radix(digits, 16).ok().map(Some),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_field_takes_six_digits_or_nothing() {
        assert_eq!(hex("#c6ff3d"), Some(Some(0xC6FF3D)));
        assert_eq!(hex("C6FF3D"), Some(Some(0xC6FF3D)));
        assert_eq!(hex(""), Some(None));
        assert_eq!(hex("#C6F"), None);
        assert_eq!(hex("#GGGGGG"), None);
    }
}
