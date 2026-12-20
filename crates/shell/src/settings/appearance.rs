//! The APPEARANCE tab in groups: THEME, COLOR (the accent, its fine knobs folded), SURFACE (a surface that is not flat
//! has its details folded under it), LAYOUT and MOTION, then ADVANCED (`advanced.rs`). Lines part the groups only.
//! Every knob goes through `Settings::tweak`.

use std::{path::Path, sync::Arc};

use gpui_kit::{App, Context, Div, IntoElement, SharedString, div, prelude::*, px};
use i18n::Key;
use tweak_theme::{ACCENTS, Accent, BLUR, Choices, Density, FPS, Knobs, Mode, Motion, Oklch, PRESETS, RADIUS, Stage, Style, Surface, TEXT};
use tweak_ui::{
    Role, Text, hsla, look, tokens,
    widgets::{
        Anchored, Dropdown, MenuEvent, Press, Size, Slider, SliderLook, Variant, button, clipped, eyebrow, frame, icon, icon_button,
        pressable, segmented, swatch, switch, text,
    },
};

use super::{
    Badges, Lead, MAX_GLIDE, Panels, Prefs, Setting,
    advanced::{LOOK_COLORS, LOOK_CONTRAST, LOOK_FILE, LOOK_GROUND, LOOK_LIFT, LOOK_NOSE, LOOK_POP_LIFT, LOOK_TINT},
    fonts::{LOOK_FONT, LOOK_MONO},
    index::Fold,
    look::BASE,
    setting,
    view::{Menu, SettingsView},
};
use crate::ui::{
    assets::Icon,
    input::{Pick, ask_paths, field, tint},
    key,
    select::select_face,
    text::t,
};
use client::looks::Refused;

/// A slider's bar is 24 px thick: the slider is the stick's 4 px taller at each side.
const HEIGHT: f32 = 32.;
/// A slider's width in a row.
const WIDTH: f32 = 200.;

/// A knob's choices in its `ALL` order, by name.
trait Named: Choices {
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
    ];
}

const LOOK_PRESET: Setting = Setting::new(key::LOOK_PRESET, key::LOOK_PRESET_HINT).under(key::LOOK_THEME);
const LOOK_STYLE: Setting = Setting::new(key::LOOK_STYLE, key::LOOK_STYLE_HINT).under(key::LOOK_THEME);
const LOOK_MODE: Setting = Setting::new(key::LOOK_MODE, key::LOOK_MODE_HINT).under(key::LOOK_THEME);
const ACCENT: Setting = Setting::new(key::ACCENT, key::ACCENT_HINT).under(key::LOOK_COLOR);
const LOOK_SURFACE: Setting = Setting::new(key::LOOK_SURFACE, key::LOOK_SURFACE_HINT).under(key::LOOK_SURFACE);
const LOOK_STAGE: Setting = Setting::new(key::LOOK_STAGE, key::LOOK_STAGE_HINT).under(key::LOOK_SURFACE);
const LOOK_MEDIA: Setting = Setting::bare(key::LOOK_MEDIA);
const LOOK_FPS: Setting = Setting::new(key::LOOK_FPS, key::LOOK_FPS_HINT);
const LOOK_BLUR: Setting = Setting::new(key::LOOK_BLUR, key::LOOK_BLUR_HINT);
const LOOK_DIM: Setting = Setting::new(key::LOOK_DIM, key::LOOK_DIM_HINT);
const LOOK_DENSITY: Setting = Setting::new(key::LOOK_DENSITY, key::LOOK_DENSITY_HINT).under(key::LOOK_LAYOUT);
const LOOK_TEXT: Setting = Setting::new(key::LOOK_TEXT, key::LOOK_TEXT_HINT).under(key::LOOK_LAYOUT);
const LOOK_RADIUS: Setting = Setting::new(key::LOOK_RADIUS, key::LOOK_RADIUS_HINT).under(key::LOOK_LAYOUT);
const SIDEBAR: Setting = Setting::new(key::SIDEBAR, key::SIDEBAR_HINT).under(key::LOOK_LAYOUT);
const BADGES: Setting = Setting::new(key::BADGES, key::BADGES_HINT).under(key::LOOK_LAYOUT);
const PANELS: Setting = Setting::new(key::PANELS, key::PANELS_HINT).under(key::LOOK_LAYOUT);
const BANNER: Setting = Setting::new(key::BANNER, key::BANNER_HINT).under(key::LOOK_LAYOUT);
const LOOK_MOTION: Setting = Setting::new(key::LOOK_MOTION, key::LOOK_MOTION_HINT).under(key::LOOK_MOTION);
const LOOK_SMOOTH: Setting = Setting::new(key::LOOK_SMOOTH, key::LOOK_SMOOTH_HINT).under(key::LOOK_MOTION);

/// What a look card loads: a built-in preset, or the saved look with this id.
#[derive(Clone, Copy)]
enum Card {
    Preset(&'static str),
    Saved(u32),
}

/// A group of settings under its name, a line below it.
pub(super) fn section(name: Key, cx: &App) -> Div {
    let tk = tokens(cx);
    div().flex().flex_col().pt(tk.u(4.5)).pb(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1).child(eyebrow(t(cx, name), cx))
}

/// A setting's row, with no line under it: only the groups are parted by lines.
pub(super) fn item(of: &Setting, cx: &App) -> Anchored<Div> {
    setting(of, cx).border_b_0()
}

impl SettingsView {
    /// Its settings for the search, in the order drawn.
    pub(super) fn appearance_listed() -> Vec<Setting> {
        vec![
            LOOK_PRESET,
            LOOK_STYLE,
            LOOK_MODE,
            ACCENT,
            LOOK_CONTRAST,
            LOOK_GROUND,
            LOOK_LIFT,
            LOOK_POP_LIFT,
            LOOK_TINT,
            LOOK_COLORS,
            LOOK_SURFACE,
            LOOK_STAGE,
            LOOK_DENSITY,
            LOOK_TEXT,
            LOOK_RADIUS,
            SIDEBAR,
            BADGES,
            PANELS,
            BANNER,
            LOOK_MOTION,
            LOOK_SMOOTH,
            LOOK_NOSE,
            LOOK_FONT,
            LOOK_MONO,
            LOOK_FILE,
        ]
    }

    pub(super) fn appearance(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let knobs = look::knobs(cx).clone();
        let prefs = self.settings.read(cx).prefs();
        let (lead, badges, panels, banner) = (prefs.lead, prefs.badges, prefs.panels, !prefs.no_banner);
        let theme = section(key::LOOK_THEME, cx)
            .child(item(&LOOK_PRESET, cx).child(self.save_field(cx)))
            .child(self.cards(cx))
            .child(self.choice(&LOOK_STYLE, knobs.style, |k, v| k.style = v, cx))
            .child(self.choice(&LOOK_MODE, knobs.mode, |k, v| k.mode = v, cx));
        let color = section(key::LOOK_COLOR, cx).child(item(&ACCENT, cx).child(self.accents(&knobs, cx))).child(self.fold(
            "look-color",
            key::LOOK_ADVANCED,
            Fold::Color,
            |view, cx| view.tuning(&knobs, cx),
            cx,
        ));
        let surface = section(key::LOOK_SURFACE, cx)
            .child(self.choice(&LOOK_SURFACE, knobs.surface, |k, v| k.surface = v, cx))
            .children(self.details(&knobs, cx))
            .child(item(&LOOK_STAGE, cx).child(self.stage_menu(knobs.stage, cx)))
            .when(matches!(knobs.stage, Stage::Image | Stage::Video), |group| {
                group.child(self.file(&knobs, cx)).children(self.backdrop(&knobs, cx))
            });
        let layout = section(key::LOOK_LAYOUT, cx)
            .child(self.choice(&LOOK_DENSITY, knobs.density, |k, v| k.density = v, cx))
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
                    switch("banner", t(cx, key::BANNER), banner, cx)
                        .on_press(cx.listener(move |view, _, _, cx| view.edit_prefs(|prefs| prefs.no_banner = banner, cx))),
                ),
            );
        let motion = section(key::LOOK_MOTION, cx)
            .child(self.choice(&LOOK_MOTION, knobs.motion, |k, v| k.motion = v, cx))
            .child(self.smooth(tweak_ui::motion::full(cx), cx));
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

    /// The field that saves the look on screen as a new one; the button has the field's height, so they are one line.
    fn save_field(&self, cx: &Context<Self>) -> Div {
        div()
            .w(px(260.))
            .flex()
            .items_center()
            .gap(tokens(cx).u(1.5))
            .child(field(&self.look_fields.name, t(cx, key::LOOK_NAME), cx).flex_1())
            .child(
                button("look-save", t(cx, key::LOOK_SAVE), Variant::Soft, Role::Accent, Size::Md, cx)
                    .on_press(cx.listener(|view, _, window, cx| view.save_look(window, cx))),
            )
    }

    /// The looks to load, a card each in two columns: the built-in ones, then the user's. Why a save or a rename was
    /// refused comes first.
    fn cards(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let built_in = [BASE].into_iter().chain(PRESETS.iter().map(|&(preset, _)| preset).filter(|&preset| preset != BASE)).map(|preset| {
            let name = match preset {
                BASE => t(cx, key::LOOK_PRESET_DEFAULT),
                "oled" => t(cx, key::LOOK_PRESET_OLED),
                "web" => t(cx, key::LOOK_PRESET_WEB),
                other => SharedString::new(other),
            };
            (name, Card::Preset(preset))
        });
        let saved =
            self.settings.read(cx).looks().list().iter().map(|saved| (SharedString::from(saved.name.clone()), Card::Saved(saved.id)));
        let looks: Vec<_> = built_in.chain(saved).collect();
        let cards: Vec<Div> = looks.into_iter().enumerate().map(|(at, (name, card))| self.card(at, name, card, cx)).collect();
        let refused = self.refused.map(|refused| {
            let why = match refused {
                Refused::Name => key::LOOK_REFUSED_NAME,
                Refused::Full => key::LOOK_REFUSED_FULL,
                Refused::TooBig => key::LOOK_REFUSED_BIG,
            };
            text(Text::Hint, t(cx, why), cx).text_color(tk.color.danger.ink)
        });
        div()
            .pb(tk.u(3.))
            .flex()
            .flex_col()
            .gap(tk.u(1.5))
            .children(refused)
            .child(div().grid().grid_cols(2).gap(tk.u(1.5)).children(cards))
    }

    /// A look to load; a saved one has a pencil, which turns its name into a field, and a delete button.
    fn card(&self, at: usize, name: SharedString, card: Card, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let height = tk.character.controls[Size::Md as usize].height;
        if let Card::Saved(id) = card
            && self.renaming == Some(id)
        {
            return div().child(field(&self.look_fields.rename, t(cx, key::LOOK_NAME), cx));
        }
        let shown = name.clone();
        let pick = pressable(("look", at), name.clone(), Variant::Ghost, Role::Neutral, Size::Md, cx)
            .h_full()
            .flex_1()
            .min_w_0()
            .justify_start()
            .on_press(cx.listener(move |view, _, window, cx| {
                view.settings.update(cx, |settings, cx| match card {
                    Card::Preset(preset) => settings.pick(preset, cx),
                    Card::Saved(id) => settings.load_look(id, cx),
                });
                view.fields_follow(window, cx);
            }))
            .child(clipped(("look-name", at), Text::Name, name).flex_1().min_w_0());
        let tools = |id: u32| {
            let side = height - 6.;
            let rename = icon_button(("look-edit", at), t(cx, key::LOOK_RENAME), icon(Icon::Edit.path(), 11., tk.color.text_3), side, cx)
                .on_press(cx.listener(move |view, _, window, cx| view.start_rename(id, shown.clone(), window, cx)));
            let remove =
                icon_button(("look-delete", at), t(cx, key::LOOK_DELETE), icon(Icon::Close.path(), 11., tk.color.text_3), side, cx)
                    .on_press(cx.listener(move |view, _, _, cx| view.settings.update(cx, |settings, cx| settings.remove_look(id, cx))));
            [rename, remove]
        };
        let saved = match card {
            Card::Saved(id) => Some(id),
            Card::Preset(_) => None,
        };
        // The pad is for the buttons: a built-in card is pressable to its edge.
        let card = frame(cx).bg(tint(cx)).flex().items_center().h(px(height)).child(pick);
        card.when_some(saved, |card, id| card.pr(tk.u(0.5)).children(tools(id)))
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

    fn choice<T: Named>(&self, of: &Setting, current: T, set: fn(&mut Knobs, T), cx: &mut Context<Self>) -> Anchored<Div> {
        let at = T::ALL.iter().position(|&option| option == current).unwrap_or(0);
        let settings = self.settings.clone();
        let labels = T::KEYS.iter().map(|&label| t(cx, label));
        let pick = segmented(of.title.0, t(cx, of.title), labels.collect::<Vec<_>>(), at, move |at, _, cx| {
            settings.update(cx, |settings, cx| settings.tweak(|knobs| set(knobs, T::ALL[at]), cx));
        })
        .size(Size::Md);
        item(of, cx).child(pick)
    }

    /// A pref of a few choices, each a name and its value.
    pub(super) fn pref<T: Copy + PartialEq + 'static, const N: usize>(
        &self,
        of: &Setting,
        choices: [(Key, T); N],
        current: T,
        set: fn(&mut Prefs, T),
        cx: &mut Context<Self>,
    ) -> Anchored<Div> {
        let (labels, options) = (choices.map(|(label, _)| label), choices.map(|(_, option)| option));
        let at = options.iter().position(|&option| option == current).unwrap_or(0);
        let settings = self.settings.clone();
        let pick = segmented(of.title.0, t(cx, of.title), labels.map(|label| t(cx, label)), at, move |at, _, cx| {
            settings.update(cx, |settings, cx| settings.edit(|prefs| set(prefs, options[at]), cx));
        })
        .size(Size::Md);
        item(of, cx).child(pick)
    }

    /// Six options: a menu, not a row of them.
    fn stage_menu(&self, current: Stage, cx: &mut Context<Self>) -> Dropdown {
        let at = Stage::ALL.iter().position(|&stage| stage == current).unwrap_or(0);
        let labels: Vec<SharedString> = Stage::KEYS.iter().map(|&label| t(cx, label)).collect();
        let (settings, view) = (self.settings.clone(), cx.weak_entity());
        let on_event = move |event, _: &mut gpui_kit::Window, cx: &mut App| {
            if let MenuEvent::Pick(at) = event {
                settings.update(cx, |settings, cx| settings.tweak(|knobs| knobs.set_stage(Stage::ALL[at]), cx));
            }
            view.update(cx, |view, cx| {
                view.menu = matches!(event, MenuEvent::Open(true)).then_some(Menu::Stage);
                cx.notify();
            })
            .ok();
        };
        Dropdown::new(|label| select_face("look-stage", label, cx).w(px(160.)), t(cx, key::LOOK_STAGE), labels, at, on_event)
            .open(self.menu == Some(Menu::Stage))
    }

    /// An image or video stage's file.
    fn file(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Anchored<Div> {
        let file = knobs.media.as_deref().and_then(|path| Path::new(path).file_name()).map(|name| name.to_string_lossy().into_owned());
        let file = file.map_or_else(|| t(cx, key::LOOK_MEDIA_NONE), SharedString::from);
        let settings = self.settings.clone();
        let choose = button("look-media", t(cx, key::LOOK_MEDIA_CHOOSE), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press(move |_, _, cx| choose_media(settings.clone(), cx));
        item(&LOOK_MEDIA, cx).child(
            div()
                .w(px(260.))
                .flex()
                .items_center()
                .gap(tokens(cx).u(1.5))
                .child(clipped("look-media-file", Text::Hint, file).flex_1().min_w_0())
                .child(choose),
        )
    }

    /// The media stage's knobs: the video's frame cap or the picture's blur, and the dim.
    fn backdrop(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Vec<Anchored<Div>> {
        let pace = match knobs.stage {
            // Whole frames: the knob takes the rounded value, so the stick snaps to it.
            Stage::Video => self.slider(&LOOK_FPS, knobs.fps, FPS, 0, |k, v| k.fps = v.round(), cx),
            _ => self.slider(&LOOK_BLUR, knobs.blur, BLUR, 0, |k, v| k.blur = v, cx),
        };
        vec![pace, self.slider(&LOOK_DIM, knobs.dim, (0., 1.), 2, |k, v| k.dim = v, cx)]
    }

    /// A knob as a bar on the row's line, its value in the bubble; its message id is its element id.
    pub(super) fn slider(
        &self,
        of: &Setting,
        value: f32,
        bounds: (f32, f32),
        decimals: usize,
        set: impl Fn(&mut Knobs, f32) + 'static,
        cx: &mut Context<Self>,
    ) -> Anchored<Div> {
        let (settings, id, mark) = (self.settings.clone(), of.title.0, t(cx, key::NUMBER_DECIMAL));
        let label = t(cx, of.title);
        let bar = Slider::new(id, label.clone(), value, bounds, move |value, _, cx| {
            settings.update(cx, |settings, cx| settings.tweak(|knobs| set(knobs, value), cx));
        })
        .look(SliderLook::Bar)
        .label(move |value| format!("{value:.decimals$}").replace('.', &mark))
        .h(px(HEIGHT))
        .w(px(WIDTH));
        item(of, cx).child(bar)
    }

    fn smooth(&self, full: bool, cx: &mut Context<Self>) -> Anchored<Div> {
        let view = cx.weak_entity();
        let value = self.settings.read(cx).prefs().smooth_scroll() as f32;
        let bar = Slider::new(LOOK_SMOOTH.title.0, t(cx, LOOK_SMOOTH.title), value, (0., MAX_GLIDE as f32), move |value, _, cx| {
            _ = view.update(cx, |view, cx| {
                view.settings.update(cx, |settings, cx| settings.set_smooth_scroll(value.round() as u32, cx));
                cx.notify();
            });
        })
        .look(SliderLook::Bar)
        .label(|value| format!("{value:.0}"))
        .muted(!full)
        .disabled(!full)
        .h(px(HEIGHT))
        .w(px(WIDTH));
        item(&LOOK_SMOOTH, cx).child(bar)
    }

    /// A press that sets knobs.
    pub(super) fn tweaker(
        &self,
        edit: impl Fn(&mut Knobs) + 'static,
    ) -> impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut App) + 'static {
        let settings = self.settings.clone();
        move |_, _, cx| settings.update(cx, |settings, cx| settings.tweak(&edit, cx))
    }
}

/// A stage's file, from the system's picker.
fn choose_media(settings: gpui_kit::Entity<super::Settings>, cx: &mut App) {
    let chosen = ask_paths(Pick::File, key::LOOK_MEDIA_CHOOSE, None, cx);
    cx.spawn(async move |cx| {
        if let Some(path) = chosen.await.first().and_then(|path| path.to_str()) {
            let path: Arc<str> = path.into();
            cx.update(|cx| settings.update(cx, |settings, cx| settings.tweak(|knobs| knobs.media = Some(path), cx)));
        }
    })
    .detach();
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
