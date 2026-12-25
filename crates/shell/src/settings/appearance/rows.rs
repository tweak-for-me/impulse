//! The kinds of row a knob or a preference takes: a choice of a few, a slider, a press.

use gpui_kit::{App, ClickEvent, Context, Div, Window, prelude::*, px};
use i18n::Key;
use tweak_theme::{Choices, Density, Knobs, Mode, Motion, Stage, Style, Surface};
use tweak_ui::widgets::{Anchored, Size, Slider, SliderLook, segmented};

use crate::{
    settings::{Prefs, Setting, Settings, SettingsView, setting},
    ui::{key, text::t},
};

/// A slider's bar is 24 px thick: the slider is the stick's 4 px taller at each side.
const HEIGHT: f32 = 32.;
/// A slider's width in a row.
const WIDTH: f32 = 200.;

/// A knob's choices in its `ALL` order, by name.
pub(super) trait Named: Choices {
    const KEYS: &'static [Key];
}

impl Named for Mode {
    const KEYS: &'static [Key] = &[key::LOOK_MODE_DARK, key::LOOK_MODE_LIGHT];
}
impl Named for Style {
    const KEYS: &'static [Key] = &[key::LOOK_STYLE_SOFT, key::LOOK_STYLE_HUD];
}
impl Named for Surface {
    const KEYS: &'static [Key] = &[key::LOOK_SURFACE_FLAT, key::LOOK_SURFACE_SUBTLE, key::LOOK_SURFACE_GLASS];
}
impl Named for Density {
    const KEYS: &'static [Key] = &[key::LOOK_DENSITY_COMPACT, key::LOOK_DENSITY_COMFORTABLE, key::LOOK_DENSITY_SPACIOUS];
}
impl Named for Motion {
    const KEYS: &'static [Key] = &[key::LOOK_MOTION_NONE, key::LOOK_MOTION_REDUCED, key::LOOK_MOTION_FULL];
}
impl Named for Stage {
    const KEYS: &'static [Key] = &[
        key::LOOK_STAGE_PLAIN,
        key::LOOK_STAGE_CLEAN,
        key::LOOK_STAGE_NOISY,
        key::LOOK_STAGE_GRID,
        key::LOOK_STAGE_IMAGE,
        key::LOOK_STAGE_VIDEO,
        key::BANNER,
        key::LOOK_STAGE_SNOW,
    ];
}

/// A setting's row, with no line under it: only the groups are parted by lines.
pub(super) fn item(of: &Setting, cx: &App) -> Anchored<Div> {
    setting(of, cx).border_b_0()
}

/// A slider as a bar on a row's line, its value in the bubble.
pub(super) fn bar(slider: Slider) -> Slider {
    slider.look(SliderLook::Bar).h(px(HEIGHT)).w(px(WIDTH))
}

impl SettingsView {
    pub(super) fn knob<T: Named>(&self, of: &Setting, current: T, set: fn(&mut Knobs, T), cx: &mut Context<Self>) -> Anchored<Div> {
        let at = T::ALL.iter().position(|&option| option == current);
        self.choice(of, T::KEYS, at, move |settings, at, cx| settings.tweak(|knobs| set(knobs, T::ALL[at]), cx), cx)
    }

    /// A pref of two choices, each a name and its value.
    pub(super) fn pref<T: Copy + PartialEq + 'static, const N: usize>(
        &self,
        of: &Setting,
        choices: [(Key, T); N],
        current: T,
        set: fn(&mut Prefs, T),
        cx: &mut Context<Self>,
    ) -> Anchored<Div> {
        let at = choices.iter().position(|&(_, option)| option == current);
        let labels = choices.map(|(label, _)| label);
        self.choice(of, &labels, at, move |settings, at, cx| settings.edit(|prefs| set(prefs, choices[at].1), cx), cx)
    }

    fn choice(
        &self,
        of: &Setting,
        labels: &[Key],
        at: Option<usize>,
        set: impl Fn(&mut Settings, usize, &mut Context<Settings>) + 'static,
        cx: &mut Context<Self>,
    ) -> Anchored<Div> {
        let settings = self.settings.clone();
        let labels: Vec<_> = labels.iter().map(|&label| t(cx, label)).collect();
        let pick = segmented(of.title.0, t(cx, of.title), labels, at.unwrap_or(0), move |at, _, cx| {
            settings.update(cx, |settings, cx| set(settings, at, cx));
        });
        item(of, cx).child(pick.size(Size::Md))
    }

    /// A knob as a bar; its message id is its element id.
    pub(super) fn slider(
        &self,
        of: &Setting,
        value: f32,
        bounds: (f32, f32),
        decimals: usize,
        set: impl Fn(&mut Knobs, f32) + 'static,
        cx: &mut Context<Self>,
    ) -> Anchored<Div> {
        let (settings, mark) = (self.settings.clone(), t(cx, key::NUMBER_DECIMAL));
        let slider = Slider::new(of.title.0, t(cx, of.title), value, bounds, move |value, _, cx| {
            settings.update(cx, |settings, cx| settings.tweak(|knobs| set(knobs, value), cx));
        })
        .label(move |value| format!("{value:.decimals$}").replace('.', &mark));
        item(of, cx).child(bar(slider))
    }

    /// A press that sets knobs.
    pub(super) fn tweaker(&self, edit: impl Fn(&mut Knobs) + 'static) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let settings = self.settings.clone();
        move |_, _, cx| settings.update(cx, |settings, cx| settings.tweak(&edit, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_has_a_name() {
        assert_eq!(Mode::KEYS.len(), Mode::ALL.len());
        assert_eq!(Style::KEYS.len(), Style::ALL.len());
        assert_eq!(Surface::KEYS.len(), Surface::ALL.len());
        assert_eq!(Density::KEYS.len(), Density::ALL.len());
        assert_eq!(Motion::KEYS.len(), Motion::ALL.len());
        assert_eq!(Stage::KEYS.len(), Stage::ALL.len());
    }
}
