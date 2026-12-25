//! The looks to load as cards: the season's, the built-in presets and the user's own, and the field that saves one.

use client::looks::Refused;
use gpui_kit::{Context, Div, SharedString, div, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, clipped, frame, icon, icon_button, pressable, text, toggle_look},
};

use crate::{
    settings::{
        SettingsView,
        look::{BASE, seasons},
    },
    ui::{
        assets::Icon,
        input::{field, tint},
        key,
        text::t,
    },
};

/// What a look card loads: a built-in preset, or the saved look with this id.
#[derive(Clone, Copy)]
enum Card {
    Preset(&'static str),
    Saved(u32),
}

impl SettingsView {
    /// The field that saves the look on screen as a new one; the button has the field's height, so they are one line.
    pub(super) fn save_field(&self, cx: &Context<Self>) -> Div {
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

    /// The current seasonal offer, regular presets, then the user's saved looks.
    pub(super) fn cards(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let settings = self.settings.read(cx);
        let offer = settings.seasonal().map(|(label, on)| {
            let ((variant, role), name) = (toggle_look(on), t(cx, label));
            pressable("look-season", name.clone(), variant, role, Size::Md, cx)
                .aria_toggled(on.into())
                .justify_start()
                .child(text(Text::Name, name, cx))
                .on_press(cx.listener(move |view, _, window, cx| {
                    view.settings.update(cx, |settings, cx| settings.set_seasonal(!on, cx));
                    view.fields_follow(window, cx);
                }))
        });
        let built_in = seasons::regular().map(|preset| {
            let name = match preset {
                BASE => t(cx, key::LOOK_PRESET_DEFAULT),
                "oled" => t(cx, key::LOOK_PRESET_OLED),
                "web" => t(cx, key::LOOK_PRESET_WEB),
                other => SharedString::new(other),
            };
            (name, Card::Preset(preset))
        });
        let saved = settings.looks().list().iter().map(|saved| (SharedString::from(saved.name.clone()), Card::Saved(saved.id)));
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
            .child(div().grid().grid_cols(2).gap(tk.u(1.5)).children(offer).children(cards))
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
}
