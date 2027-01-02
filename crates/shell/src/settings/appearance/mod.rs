//! The APPEARANCE tab in groups: THEME, COLOR (the accent, its fine knobs folded), SURFACE (a surface that is not flat
//! has its details folded under it), LAYOUT and MOTION, then ADVANCED (`advanced.rs`). Lines part the groups only.
//! Every knob goes through `Settings::tweak`.

mod advanced;
mod cards;
mod fields;
mod fonts;
mod rows;
mod stage;

use gpui_kit::{Context, Div, IntoElement, div, prelude::*};
use tweak_theme::{ACCENTS, Accent, Knobs, Oklch, RADIUS, Stage, TEXT};
use tweak_ui::{
    Role, hsla, look,
    motion::full,
    tokens,
    widgets::{Anchored, Press, Size, Slider, Variant, button, swatch, switch},
};

use super::{
    Badges, Lead, MAX_GLIDE, Panels, Prefs, SPEED, SPEED_STEP, Setting, SettingsView, Switch,
    index::{Fold, section},
};
use crate::ui::{key, text::t};
use advanced::{LOOK_FILE, LOOK_NOSE};
pub(super) use fields::LookFields;
pub(super) use fonts::Matches;
use fonts::{LOOK_FONT, LOOK_MONO};
use rows::{bar, item};
use stage::LOOK_STAGE;

const LOOK_PRESET: Setting = Setting::new(key::LOOK_PRESET, key::LOOK_PRESET_HINT).under(key::LOOK_THEME);
const LOOK_STYLE: Setting = Setting::new(key::LOOK_STYLE, key::LOOK_STYLE_HINT).under(key::LOOK_THEME);
const LOOK_MODE: Setting = Setting::new(key::LOOK_MODE, key::LOOK_MODE_HINT).under(key::LOOK_THEME);
const ACCENT: Setting = Setting::new(key::ACCENT, key::ACCENT_HINT).under(key::LOOK_COLOR);
const LOOK_SURFACE: Setting = Setting::new(key::LOOK_SURFACE, key::LOOK_SURFACE_HINT).under(key::LOOK_SURFACE);
const LOOK_DENSITY: Setting = Setting::new(key::LOOK_DENSITY, key::LOOK_DENSITY_HINT).under(key::LOOK_LAYOUT);
const LOOK_TEXT: Setting = Setting::new(key::LOOK_TEXT, key::LOOK_TEXT_HINT).under(key::LOOK_LAYOUT);
const LOOK_RADIUS: Setting = Setting::new(key::LOOK_RADIUS, key::LOOK_RADIUS_HINT).under(key::LOOK_LAYOUT);
const SIDEBAR: Setting = Setting::new(key::SIDEBAR, key::SIDEBAR_HINT).under(key::LOOK_LAYOUT);
const BADGES: Setting = Setting::new(key::BADGES, key::BADGES_HINT).under(key::LOOK_LAYOUT);
const PANELS: Setting = Setting::new(key::PANELS, key::PANELS_HINT).under(key::LOOK_LAYOUT);
const BANNER: Setting = Setting::new(key::BANNER, key::BANNER_HINT).under(key::LOOK_LAYOUT);
const LOOK_MOTION: Setting = Setting::new(key::LOOK_MOTION, key::LOOK_MOTION_HINT).under(key::LOOK_MOTION);
const LOOK_SPEED: Setting = Setting::new(key::LOOK_SPEED, key::LOOK_SPEED_HINT).under(key::LOOK_MOTION);
const LOOK_SMOOTH: Setting = Setting::new(key::LOOK_SMOOTH, key::LOOK_SMOOTH_HINT).under(key::LOOK_MOTION);

impl SettingsView {
    pub(super) fn appearance_listed(knobs: &Knobs) -> Vec<Setting> {
        let mut rows = vec![LOOK_PRESET, LOOK_STYLE];
        if knobs.stage.fixed_mode().is_none() {
            rows.push(LOOK_MODE);
        }
        rows.push(ACCENT);
        advanced::list_color(knobs, &mut rows);
        rows.push(LOOK_SURFACE);
        rows.extend(advanced::detail_settings(knobs));
        rows.push(LOOK_STAGE);
        stage::list(knobs.stage, &mut rows);
        rows.extend([
            LOOK_DENSITY,
            LOOK_TEXT,
            LOOK_RADIUS,
            SIDEBAR,
            BADGES,
            PANELS,
            BANNER,
            LOOK_MOTION,
            LOOK_SPEED,
            LOOK_SMOOTH,
            LOOK_NOSE,
            LOOK_FONT,
            LOOK_MONO,
            LOOK_FILE,
        ]);
        rows
    }

    pub(super) fn appearance(&self, window: &mut gpui_kit::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let knobs = look::knobs(cx).clone();
        let prefs = self.settings.read(cx).prefs();
        let (lead, badges, panels, banner) = (prefs.lead, prefs.badges, prefs.panels, prefs.is_on(Switch::Banner));
        let theme = section(key::LOOK_THEME, cx)
            .child(item(&LOOK_PRESET, cx).child(self.save_field(cx)))
            .child(self.cards(window, cx))
            .child(self.knob(&LOOK_STYLE, knobs.style, |k, v| k.style = v, cx))
            .when(knobs.stage.fixed_mode().is_none(), |group| group.child(self.knob(&LOOK_MODE, knobs.mode, |k, v| k.mode = v, cx)));
        let color = section(key::LOOK_COLOR, cx).child(item(&ACCENT, cx).child(self.accents(&knobs, cx))).child(self.fold(
            "look-color",
            key::LOOK_ADVANCED,
            Fold::Color,
            |view, cx| view.tuning(&knobs, cx),
            cx,
        ));
        let surface = section(key::LOOK_SURFACE, cx)
            .child(self.knob(&LOOK_SURFACE, knobs.surface, |k, v| k.surface = v, cx))
            .children(self.details(&knobs, cx))
            .child(item(&LOOK_STAGE, cx).child(self.stage_menu(knobs.stage, cx)))
            .when(stage::has_file(knobs.stage), |group| group.child(self.file(&knobs, cx)))
            .when(stage::has_backdrop(knobs.stage), |group| group.children(self.backdrop(&knobs, cx)));
        let layout = section(key::LOOK_LAYOUT, cx)
            .child(self.knob(&LOOK_DENSITY, knobs.density, |k, v| k.density = v, cx))
            .child(self.slider(&LOOK_TEXT, knobs.text, TEXT, 1, |k, v| k.text = v, cx))
            .child(self.slider(&LOOK_RADIUS, knobs.radius, RADIUS, 0, |k, v| k.radius = v, cx))
            .child(self.pref(
                &SIDEBAR,
                [(key::SIDEBAR_NUMBER, Lead::Number), (key::SIDEBAR_THUMBNAIL, Lead::Thumbnail)],
                lead,
                |p, v| p.lead = v,
                cx,
            ))
            .child(self.pref(&BADGES, Badges::CHOICES, badges, |p, v| p.badges = v, cx))
            .child(self.pref(&PANELS, [(key::PANELS_TOP, Panels::Top), (key::PANELS_SIDE, Panels::Side)], panels, |p, v| p.panels = v, cx))
            .child(
                item(&BANNER, cx).child(
                    switch("banner", t(cx, key::BANNER), banner && knobs.stage != Stage::Artwork, cx)
                        .disabled(knobs.stage == Stage::Artwork)
                        .on_press(
                            cx.listener(move |view, _, _, cx| view.edit_prefs(|prefs| prefs.set_switch(Switch::Banner, !banner), cx)),
                        ),
                ),
            );
        let motion = section(key::LOOK_MOTION, cx)
            .child(self.knob(&LOOK_MOTION, knobs.motion, |k, v| k.motion = v, cx))
            .child(self.speed(cx))
            .child(self.smooth(full(cx), cx));
        div()
            .flex()
            .flex_col()
            .flex_1()
            .child(theme)
            .child(color)
            .child(surface)
            .child(layout)
            .child(motion)
            .child(self.advanced(&knobs, cx))
    }

    fn accents(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Div {
        let auto = knobs.accent == Accent::AUTO;
        let picked = (!auto).then(|| look::accent(cx).hex());
        let (variant, role) = if auto { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
        let swatches = ACCENTS.iter().enumerate().map(|(at, &hex)| {
            let color = Oklch::from_hex(hex);
            swatch(("accent", at), format!("#{hex:06X}"), hsla(color.into()), picked == Some(hex), cx)
                .on_press(self.tweaker(move |knobs| knobs.accent = Accent::Set(color)))
        });
        let swatches: Vec<_> = swatches.collect();
        div().flex().flex_wrap().items_center().justify_end().gap(tokens(cx).u(1.5)).children(swatches).child(
            button("accent-auto", t(cx, key::LOOK_ACCENT_AUTO), variant, role, Size::Sm, cx)
                .on_press(self.tweaker(|knobs| knobs.accent = Accent::AUTO)),
        )
    }

    fn speed(&self, cx: &mut Context<Self>) -> Anchored<Div> {
        let slider = self.scrolling(&LOOK_SPEED, SPEED, Prefs::scroll_speed, |prefs, value| prefs.scroll_speed = Some(value), cx);
        let slider = slider.steps(((SPEED.1 - SPEED.0) / SPEED_STEP + 1) as u8).label(|value| format!("{value:.0}%"));
        item(&LOOK_SPEED, cx).child(bar(slider))
    }

    fn smooth(&self, full: bool, cx: &mut Context<Self>) -> Anchored<Div> {
        let set = |prefs: &mut Prefs, value| prefs.smooth_scroll = Some(value);
        let slider = self.scrolling(&LOOK_SMOOTH, (0, MAX_GLIDE), Prefs::smooth_scroll, set, cx);
        item(&LOOK_SMOOTH, cx).child(bar(slider.label(|value| format!("{value:.0}")).muted(!full).disabled(!full)))
    }

    fn scrolling(
        &self,
        of: &Setting,
        (min, max): (u32, u32),
        get: fn(&Prefs) -> u32,
        set: fn(&mut Prefs, u32),
        cx: &mut Context<Self>,
    ) -> Slider {
        let view = cx.weak_entity();
        let value = get(self.settings.read(cx).prefs());
        Slider::new(of.title.0, t(cx, of.title), value as f32, (min as f32, max as f32), move |value, _, cx| {
            let value = value.round() as u32;
            _ = view.update(cx, |view, cx| {
                if get(view.settings.read(cx).prefs()) != value {
                    view.settings.update(cx, |settings, cx| settings.set_scrolling(|prefs| set(prefs, value), cx));
                    cx.notify();
                }
            });
        })
    }
}

#[cfg(test)]
mod tests {
    use tweak_theme::Surface;

    use super::*;

    #[test]
    fn appearance_search_only_targets_controls_available_for_the_current_look() {
        let rows = |stage, surface| SettingsView::appearance_listed(&Knobs { stage, surface, ..Knobs::default() });
        let video = rows(Stage::Video, Surface::Glass);
        let image = rows(Stage::Image, Surface::Flat);
        let snow = rows(Stage::Snow, Surface::Flat);
        let has = |rows: &[Setting], key| rows.iter().any(|row| row.title == key);
        assert!(has(&video, key::LOOK_FPS) && !has(&video, key::LOOK_BLUR));
        assert!(has(&image, key::LOOK_BLUR) && !has(&image, key::LOOK_FPS));
        assert!(has(&image, key::LOOK_MEDIA) && !has(&snow, key::LOOK_MODE) && !has(&snow, key::LOOK_MEDIA));
        assert!(!has(&image, key::LOOK_VEIL));
        assert_eq!(video.iter().find(|row| row.title == key::LOOK_LENS).unwrap().fold, Some(Fold::Details));
    }
}
