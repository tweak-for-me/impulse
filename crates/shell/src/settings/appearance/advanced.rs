//! The APPEARANCE tab's folds: a surface's details, the color's fine knobs and ADVANCED (nose, fonts, the theme file).
//! A fold is made only while it is open, and a knob only while it does something.

use gpui_kit::{AnyElement, ClipboardItem, Context, Div, IntoElement, div, prelude::*, px};
use i18n::Key;
use tweak_theme::{Accent, CONTRAST, FROST, GROUND, Knobs, LENS, LIFT, Oklch, Surface, VEIL};
use tweak_ui::{
    Role, Text, look, tokens,
    widgets::{Anchored, Press, Size, Variant, button, collapsible, hint, switch, text},
};

use super::{fields::COLORS, rows::item};
use crate::{
    settings::{Setting, SettingsView, index::Fold},
    ui::{input::field, key, text::t},
};

const LOOK_VEIL: Setting = Setting::new(key::LOOK_VEIL, key::LOOK_VEIL_HINT);
const LOOK_FROST: Setting = Setting::new(key::LOOK_FROST, key::LOOK_FROST_HINT);
const LOOK_POP_VEIL: Setting = Setting::new(key::LOOK_POP_VEIL, key::LOOK_POP_VEIL_HINT);
const LOOK_POP_FROST: Setting = Setting::new(key::LOOK_POP_FROST, key::LOOK_POP_FROST_HINT);
const LOOK_LENS: Setting = Setting::new(key::LOOK_LENS, key::LOOK_LENS_HINT);
const LOOK_LIGHTNESS: Setting = Setting::new(key::LOOK_LIGHTNESS, key::LOOK_LIGHTNESS_HINT);
const LOOK_CHROMA: Setting = Setting::new(key::LOOK_CHROMA, key::LOOK_CHROMA_HINT);
const LOOK_HUE: Setting = Setting::new(key::LOOK_HUE, key::LOOK_HUE_HINT);
pub(super) const LOOK_CONTRAST: Setting = tuned(key::LOOK_CONTRAST, key::LOOK_CONTRAST_HINT);
pub(super) const LOOK_GROUND: Setting = tuned(key::LOOK_GROUND, key::LOOK_GROUND_HINT);
pub(super) const LOOK_LIFT: Setting = tuned(key::LOOK_LIFT, key::LOOK_LIFT_HINT);
pub(super) const LOOK_POP_LIFT: Setting = tuned(key::LOOK_POP_LIFT, key::LOOK_POP_LIFT_HINT);
pub(super) const LOOK_TINT: Setting = tuned(key::LOOK_TINT, key::LOOK_TINT_HINT);
pub(super) const LOOK_COLORS: Setting = tuned(key::LOOK_COLORS, key::LOOK_COLORS_HINT);
pub(super) const LOOK_NOSE: Setting = Setting::new(key::LOOK_NOSE, key::LOOK_NOSE_HINT).folded(Fold::Advanced);
pub(super) const LOOK_FILE: Setting = Setting::new(key::LOOK_FILE, key::LOOK_FILE_HINT).folded(Fold::Advanced);

/// A row of the Color section's fold.
const fn tuned(title: Key, hint: Key) -> Setting {
    Setting::new(title, hint).under(key::LOOK_COLOR).folded(Fold::Color)
}

impl SettingsView {
    /// A fold: its name with a chevron, and under it the rows `rows` makes while it is open.
    pub(super) fn fold(
        &self,
        id: &'static str,
        name: Key,
        fold: Fold,
        rows: impl FnOnce(&Self, &mut Context<Self>) -> Vec<Anchored<Div>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let header = text(Text::Eyebrow, t(cx, name), cx);
        let view = cx.weak_entity();
        let open = self.folds.is_open(fold);
        let row = collapsible(header).fold(id, t(cx, name), open, move |open, _, cx| {
            view.update(cx, |view, cx| {
                view.folds.set(fold, open);
                cx.notify();
            })
            .ok();
        });
        let body = if open { rows(self, cx) } else { Vec::new() };
        row.py(tokens(cx).u(3.)).children(body).into_any_element()
    }

    /// What a surface that is not flat has: its veil and blur, the menus' own, and the glass's bend.
    pub(super) fn details(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Option<AnyElement> {
        if knobs.surface == Surface::Flat {
            return None;
        }
        let glass = knobs.surface == Surface::Glass;
        Some(self.fold(
            "look-details",
            key::LOOK_DETAILS,
            Fold::Details,
            move |view, cx| {
                let mut rows = vec![
                    view.slider(&LOOK_VEIL, knobs.veil, VEIL, 2, |k, v| k.veil = v, cx),
                    view.slider(&LOOK_FROST, knobs.frost, FROST, 0, |k, v| k.frost = v, cx),
                    view.slider(&LOOK_POP_VEIL, knobs.pop_veil, VEIL, 2, |k, v| k.pop_veil = v, cx),
                    view.slider(&LOOK_POP_FROST, knobs.pop_frost, FROST, 0, |k, v| k.pop_frost = v, cx),
                ];
                if glass {
                    rows.push(view.slider(&LOOK_LENS, knobs.lens, LENS, 0, |k, v| k.lens = v, cx));
                }
                rows
            },
            cx,
        ))
    }

    /// The color's fine knobs: the accent's own (`Auto` follows the theme and has none), the greys and the colors by hand.
    pub(super) fn tuning(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Vec<Anchored<Div>> {
        let accent = look::accent(cx);
        let mut rows = Vec::new();
        if knobs.accent != Accent::AUTO {
            rows.extend([
                self.slider(&LOOK_LIGHTNESS, accent.l, (0.3, 0.95), 2, move |k, v| k.accent = Accent::Set(accent.with_l(v)), cx),
                self.slider(&LOOK_CHROMA, accent.c, (0., 0.37), 3, move |k, v| k.accent = Accent::Set(accent.with_c(v)), cx),
                self.slider(&LOOK_HUE, accent.h, (0., 360.), 0, move |k, v| k.accent = Accent::Set(Oklch { h: v, ..accent }), cx),
            ]);
        }
        rows.extend([
            self.slider(&LOOK_CONTRAST, knobs.contrast, CONTRAST, 2, |k, v| k.contrast = v, cx),
            self.slider(&LOOK_GROUND, knobs.ground, GROUND, 3, |k, v| k.ground = v, cx),
            self.slider(&LOOK_LIFT, knobs.lift, LIFT, 2, |k, v| k.lift = v, cx),
            self.slider(&LOOK_POP_LIFT, knobs.pop_lift, LIFT, 2, |k, v| k.pop_lift = v, cx),
            self.slider(&LOOK_TINT, knobs.tint, (0., 1.), 2, |k, v| k.tint = v, cx),
            self.colors(cx),
        ]);
        rows
    }

    /// What is not color: the pointers, the fonts and the theme file.
    pub(super) fn advanced(&self, knobs: &Knobs, cx: &mut Context<Self>) -> AnyElement {
        let nose = knobs.nose;
        self.fold(
            "look-advanced",
            key::LOOK_ADVANCED,
            Fold::Advanced,
            move |view, cx| {
                let [ui, mono] = view.fonts(cx);
                vec![
                    item(&LOOK_NOSE, cx).child(
                        switch("look-nose", t(cx, key::LOOK_NOSE), nose, cx).on_press(view.tweaker(move |knobs| knobs.nose = !nose)),
                    ),
                    ui,
                    mono,
                    item(&LOOK_FILE, cx).child(view.theme_file(cx)),
                ]
            },
            cx,
        )
    }

    /// The colors set by hand, as `#RRGGBB`.
    fn colors(&self, cx: &mut Context<Self>) -> Anchored<Div> {
        let tk = tokens(cx);
        let fields = COLORS.iter().zip(&self.look_fields.colors).map(|(&(_, name, _), state)| {
            div().flex().items_center().gap(tk.u(2.)).child(hint(t(cx, name), cx).w(px(90.))).child(field(state, t(cx, name), cx).flex_1())
        });
        let fields: Vec<_> = fields.collect();
        item(&LOOK_COLORS, cx).items_start().py(tk.u(3.)).child(div().w(px(260.)).flex().flex_col().gap(tk.u(1.5)).children(fields))
    }

    /// The theme file to the clipboard, from it, or back to the base preset.
    fn theme_file(&self, cx: &mut Context<Self>) -> Div {
        let copy = button("look-copy", t(cx, key::LOOK_COPY), Variant::Soft, Role::Accent, Size::Sm, cx).on_press(|_, _, cx| {
            if let Some(json) = look::json(cx) {
                cx.write_to_clipboard(ClipboardItem::new_string(json));
            }
        });
        let paste = button("look-paste", t(cx, key::LOOK_PASTE), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
            |view, _, window, cx| {
                if let Some(json) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    view.settings.update(cx, |settings, cx| settings.paste(&json, cx));
                    view.fields_follow(window, cx);
                }
            },
        ));
        let reset = button("look-reset", t(cx, key::LOOK_RESET), Variant::Ghost, Role::Danger, Size::Sm, cx).on_press(cx.listener(
            |view, _, window, cx| {
                view.settings.update(cx, |settings, cx| settings.reset_look(cx));
                view.fields_follow(window, cx);
            },
        ));
        div().flex().flex_wrap().gap(tokens(cx).u(1.5)).child(copy).child(paste).child(reset)
    }
}
