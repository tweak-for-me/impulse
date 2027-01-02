//! The looks to load as cards: the season's, the built-in presets and the user's own, and the field that saves one.

use client::looks::Refused;
use gpui_kit::{Context, Div, ImageSource, SharedString, Window, div, prelude::*};
use i18n::Arg;
use tweak_theme::{BASE, Motion, extending};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, add_tile, badge, button, hint, icon, icon_button, picture, picture_tile, text},
};

use crate::{
    settings::{SettingsView, look::seasons},
    ui::{
        assets::Icon,
        input::field,
        key,
        text::{t, tf},
    },
};

/// What a look card loads: a built-in preset, or the saved look with this id.
#[derive(Clone)]
enum Card {
    Preset(&'static str),
    Saved(u32),
    Plugin(String),
    Season(bool),
}

impl SettingsView {
    /// The field that saves the look on screen as a new one; the button has the field's height, so they are one line.
    pub(super) fn save_field(&self, cx: &Context<Self>) -> Div {
        div()
            .w(tokens(cx).px(260.))
            .flex()
            .items_center()
            .gap(tokens(cx).u(1.5))
            .child(field(&self.look_fields.name, t(cx, key::LOOK_NAME), cx).flex_1())
            .child(button("look-save", t(cx, key::LOOK_SAVE), Variant::Soft, Role::Accent, Size::Md, cx).on_press_unless(
                self.look_fields.name.read(cx).value().trim().is_empty(),
                cx.listener(|view, _, window, cx| view.save_look(window, cx)),
            ))
    }

    pub(super) fn cards(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let covers = window.use_keyed_state("look-art", cx, |_, _| std::cell::RefCell::new(std::collections::HashMap::new()));
        let mut covers = covers.read(cx).borrow_mut();
        let tk = tokens(cx);
        let active = self.settings.read(cx).active_look();
        let mut choices = Vec::new();
        let own = t(cx, key::LOOK_BY_IMPULSE);
        let mut tile = |name: SharedString,
                        card: Card,
                        cover: ImageSource,
                        author: SharedString,
                        author_icon: Option<ImageSource>,
                        selected: bool| {
            let at = choices.len();
            let chosen = card.clone();
            let mut face = picture_tile(("look", at), picture(name.clone(), Some(cover)).ratio(1.6), name.clone())
                .selected(selected)
                .by(author_icon.map(|icon| picture(author.clone(), Some(icon)).size(16.)), author)
                .on_press(cx.listener(move |view, _, window, cx| {
                    view.settings.update(cx, |settings, cx| match chosen {
                        Card::Preset(preset) => settings.pick(preset, cx),
                        Card::Saved(id) => settings.load_look(id, cx),
                        Card::Plugin(ref id) => settings.pick_plugin(id, cx),
                        Card::Season(on) => settings.set_seasonal(!on, cx),
                    });
                    view.fields_follow(window, cx);
                }));
            if selected {
                face = face.badge(badge(t(cx, key::LOOK_IN_USE), Role::Accent).solid().glyph(Icon::Check.path()));
            }
            let mut cell = div().min_w_0().child(face);
            if let Card::Saved(id) = card {
                if self.renaming == Some(id) {
                    cell = cell.child(field(&self.look_fields.rename, t(cx, key::LOOK_NAME), cx));
                } else {
                    let edit =
                        icon_button(("look-edit", at), t(cx, key::LOOK_RENAME), icon(Icon::Edit.path(), 11., tk.color.text_3), 22., cx)
                            .on_press(cx.listener(move |view, _, window, cx| view.start_rename(id, name.clone(), window, cx)));
                    let remove =
                        icon_button(("look-delete", at), t(cx, key::LOOK_DELETE), icon(Icon::Close.path(), 11., tk.color.text_3), 22., cx)
                            .on_press(cx.listener(move |view, _, _, cx| view.settings.update(cx, |s, cx| s.remove_look(id, cx))));
                    cell = cell.child(gpui_kit::component::h_flex().child(edit).child(remove));
                }
            }
            choices.push(cell);
        };
        let mut cover = |id: SharedString, patch: &client::looks::Patch| {
            let image = covers.entry(id).or_insert_with(|| (patch.clone(), crate::plugins::miniature(patch)));
            if &image.0 != patch {
                *image = (patch.clone(), crate::plugins::miniature(patch));
            }
            image.1.clone()
        };
        for preset in seasons::regular() {
            let label = match preset {
                BASE => key::LOOK_PRESET_DEFAULT,
                "hud" => key::LOOK_PRESET_HUD,
                _ => key::LOOK_PRESET_WEB,
            };
            tile(t(cx, label), Card::Preset(preset), cover(preset.into(), &extending(preset)), own.clone(), None, active == preset);
        }
        if let Some((preset, label, on)) = self.settings.read(cx).seasonal() {
            tile(t(cx, label), Card::Season(on), cover(preset.into(), &extending(preset)), own, None, on);
        }
        let mut effects = false;
        let plugins = self.plugins.read(cx);
        for (plugin, look) in plugins.looks() {
            let chosen = active == look.id;
            effects |= chosen && !look.changes.effects.is_empty();
            let art = look
                .picture
                .as_ref()
                .map(|url| ImageSource::from(SharedString::from(plugins.client().own_picture(plugin, url))))
                .unwrap_or_else(|| cover(look.id.clone().into(), &look.patch));
            tile(look.title.clone().into(), Card::Plugin(look.id.clone()), art, plugin.name.clone().into(), plugins.icon(plugin), chosen);
        }
        for saved in self.settings.read(cx).looks().list() {
            let id = saved.id.to_string();
            tile(
                saved.name.clone().into(),
                Card::Saved(saved.id),
                cover(id.clone().into(), &saved.look),
                t(cx, key::LOOK_YOURS),
                None,
                active == id,
            );
        }
        let more = add_tile("browse-themes", Icon::Plus.path(), 1.6, t(cx, key::LOOK_MORE))
            .by(None, t(cx, key::LOOK_BROWSE))
            .on_press(cx.listener(|view, _, _, cx| view.plugins.update(cx, |p, cx| p.browse(model::market::Kind::Themes, cx))));
        let refused = self.refused.map(|refused| {
            let why = match refused {
                Refused::Name => key::LOOK_REFUSED_NAME,
                Refused::Full => key::LOOK_REFUSED_FULL,
                Refused::TooBig => key::LOOK_REFUSED_BIG,
            };
            text(Text::Hint, t(cx, why), cx).text_color(tk.color.danger.ink)
        });
        let motion = match tweak_ui::look::knobs(cx).motion {
            Motion::Full => key::LOOK_MOTION_FULL,
            Motion::Reduced => key::LOOK_MOTION_REDUCED,
            Motion::None => key::LOOK_MOTION_NONE,
        };
        div()
            .flex()
            .flex_col()
            .children(refused)
            .child(div().grid().grid_cols(5).px(tk.u(0.5)).pb(tk.u(2.)).gap_x(tk.u(3.)).gap_y(tk.u(3.5)).children(choices).child(more))
            .when(effects, |list| {
                list.child(
                    gpui_kit::component::h_flex()
                        .gap(tk.u(2.))
                        .min_h(tk.px(30.))
                        .child(icon(Icon::Zap.path(), 14., tk.color.text_3))
                        .child(hint(tf(cx, key::LOOK_EFFECTS, &[("motion", Arg::Str(&t(cx, motion)))]), cx)),
                )
            })
    }
}
