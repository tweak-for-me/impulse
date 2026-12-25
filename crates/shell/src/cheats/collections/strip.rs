//! The strip over the list while a collection is chosen: what it is and turning it on, or while it is edited its name and
//! look.

use client::profile::{Collection, NAME_LENGTH};
use gpui_kit::{
    AnyElement, Context, Div, IntoElement, Window,
    base::Align,
    component::{
        h_flex,
        input::{InputEvent, InputState},
    },
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{Press, Size, Variant, WithTip, button, clipped, icon, popover, pressable, text, text_field, tip},
};

use super::{Editing, form, hue, listed};
use crate::{
    cheats::{CheatList, Menu, shown::Shown},
    hotkeys::collection_cap,
    ui::{
        key,
        text::{t, tf},
    },
};

const TILE: f32 = 28.;

impl CheatList {
    pub(super) fn editing(&self, id: u32, window: &mut Window, cx: &mut Context<Self>) -> Option<Editing> {
        let sheet = self.sheet(cx)?;
        let kept = self.trainers.read(cx).profiles().trainer(&sheet.trainer).collection(id)?.name.clone();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(kept).validate(|text, _| text.chars().count() <= NAME_LENGTH));
        let typed = cx.subscribe_in(&name, window, |list, name, event: &InputEvent, _, cx| match event {
            InputEvent::Change => {
                let typed = name.read(cx).value();
                list.to_edited(cx, |_, collection| collection.rename(&typed));
            }
            InputEvent::PressEnter { .. } => _ = list.leave_edit(cx),
            _ => {}
        });
        Some(Editing { name, _typed: typed })
    }

    pub(in crate::cheats) fn strip(&self, shown: &Shown, cx: &Context<Self>) -> Option<Div> {
        let collection = self.on_strip(cx)?;
        let tk = tokens(cx);
        let bar = h_flex()
            .flex_wrap()
            .min_h(px(46.))
            .px(tk.u(3.))
            .py(tk.u(1.5))
            .gap(tk.u(2.))
            .bg(hue(collection.color, cx).opacity(if shown.editing { 0.13 } else { 0.08 }));
        let name = self.chosen.as_ref().and_then(|chosen| Some(chosen.editing.as_ref()?.name.clone()));
        let Some(name) = name else {
            let id = collection.id;
            let edit = button("collection-edit", t(cx, key::CHEATS_EDIT), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(self.action(cx, move |list, _, window, cx| list.edit_collection(id, window, cx)));
            let title = clipped("collection-name", Text::Name, collection.name.clone()).flex_1().min_w_0().text_color(tk.color.text_1);
            let trainer = &self.sheet(cx)?.trainer;
            let cap = shown.caps.then(|| collection_cap(&self.hotkeys, trainer, collection, cx).flex_none());
            return Some(bar.child(tile(collection, cx)).child(title).children(cap).child(edit).child(self.power(collection, shown, cx)));
        };
        let live = self.sheet(cx).is_some_and(|sheet| shown.running && sheet.active() > 0);
        let take = button("collection-take", t(cx, key::CHEATS_TAKE), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press_unless(!live, self.action(cx, |list, _, _, cx| list.to_edited(cx, |sheet, collection| sheet.take_live(collection))))
            .tip(tip(t(cx, if shown.running { key::CHEATS_TAKE_TIP } else { key::CHEATS_START_FIRST })));
        let done = button("collection-done", t(cx, key::CHEATS_DONE), Variant::Solid, Role::Accent, Size::Sm, cx)
            .on_press(self.action(cx, |list, _, _, cx| _ = list.leave_edit(cx)));
        let name = text_field(&name, t(cx, key::CHEATS_NAME)).h(px(30.));
        let bar = bar.child(self.look(collection, cx));
        let bar = match self.narrow_depth {
            Some(_) => bar.child(name.flex_1().min_w(px(100.))),
            None => {
                let said = tf(cx, key::CHEATS_EDITED, &[("count", Arg::Num(collection.members().count() as f64))]);
                let said = text(Text::Meta, said, cx).text_color(tk.color.text_3);
                bar.child(name.w(px(190.))).child(div().flex_1().min_w_0().child(said))
            }
        };
        Some(bar.child(take).child(done))
    }

    fn power(&self, collection: &Collection, shown: &Shown, cx: &Context<Self>) -> AnyElement {
        let (id, on) = (collection.id, shown.on == Some(collection.id));
        let (label, variant, role) = match on {
            true => (key::CHEATS_TURN_OFF, Variant::Outline, Role::Neutral),
            false => (key::CHEATS_ACTIVATE, Variant::Solid, Role::Accent),
        };
        let power = button("collection-power", t(cx, label), variant, role, Size::Sm, cx).on_press_unless(
            !self.can_switch(collection, shown, cx),
            self.action(cx, move |list, _, _, cx| list.toggle_collection(id, cx)),
        );
        match shown.running {
            true => power.into_any_element(),
            false => power.tip(tip(t(cx, key::CHEATS_START_FIRST))).into_any_element(),
        }
    }

    /// Its tile, which opens its color and icon: a pick is kept at once.
    fn look(&self, collection: &Collection, cx: &Context<Self>) -> impl IntoElement + use<> {
        let label = t(cx, key::CHEATS_LOOK);
        let hue = hue(collection.color, cx);
        let face = pressable("collection-look", label.clone(), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .size(px(TILE))
            .px_0()
            .border_color(hue.opacity(0.55))
            .child(icon(listed(&collection.icon).1.path(), 15., hue));
        let (color, glyph, owner) = (collection.color, listed(&collection.icon).0, self.owner(cx));
        let picks = owner.clone();
        popover(label.clone(), face, move |_, _, cx| {
            let icons = picks.clone();
            let color_of = move |color: u8, _: &mut Window, cx: &mut gpui_kit::App| {
                picks.update(cx, |list, cx| list.to_edited(cx, |_, collection| collection.color = color));
            };
            let icon_of = move |icon: &'static str, _: &mut Window, cx: &mut gpui_kit::App| {
                icons.update(cx, |list, cx| list.to_edited(cx, |_, collection| collection.icon = icon.to_owned()));
            };
            form::look(color, glyph, color_of, icon_of, cx)
        })
        .align(Align::Start)
        .width(px(form::WIDTH))
        .open(self.menu == Some(Menu::Look))
        .on_open_change(move |open, _, cx| {
            owner.update(cx, |list, cx| {
                list.menu = open.then_some(Menu::Look);
                cx.notify();
            });
        })
        .tip(tip(label))
    }
}

fn tile(collection: &Collection, cx: &gpui_kit::App) -> Div {
    let hue = hue(collection.color, cx);
    let face = div().size(px(TILE)).flex().flex_none().items_center().justify_center().rounded(tokens(cx).radius(Radius::Sm));
    face.bg(hue.opacity(0.18)).child(icon(listed(&collection.icon).1.path(), 15., hue))
}
