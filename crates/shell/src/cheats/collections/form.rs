//! A new collection's form, over the button that makes one or at the row menu's point.

use client::{
    profile::{Collection, NAME_LENGTH},
    trainer::Sheet,
};
use gpui_kit::{
    App, Bounds, Context, Div, Entity, IntoElement, Render, Role as Aria, Subscription, Window,
    base::Align,
    component::{h_flex, input::InputState, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, checkbox, icon, popover_at, pressable, swatch, text, text_field},
};

use super::{DEFAULT_ICON, ICONS, hue};
use crate::{
    cheats::{CheatList, Menu, owner::Owner},
    ui::{
        dialog::captioned,
        input::{form_input, trimmed},
        key,
        text::{t, tf},
    },
};

pub(super) const WIDTH: f32 = 300.;
const TILE: f32 = 38.;

pub(in crate::cheats) struct Form {
    owner: Owner,
    name: Entity<InputState>,
    color: u8,
    icon: &'static str,
    /// With the mods that are on.
    take: bool,
    /// Of these rows, from their menu.
    rows: Option<Vec<usize>>,
    fresh: bool,
    _typed: Subscription,
}

impl CheatList {
    /// Opens the form over the button; with `rows` at the pointer, for a collection of them.
    pub(super) fn open_form(&mut self, rows: Option<Vec<usize>>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.sheet(cx) else { return };
        let color = self.trainers.read(cx).profiles().trainer(&sheet.trainer).free_color();
        let owner = self.owner(cx);
        if rows.is_some() {
            self.form_at = window.mouse_position();
        }
        let form = cx.new(|cx| {
            let (name, typed) = form_input(key::CHEATS_NAME_FIELD, Form::create, window, cx);
            name.update(cx, |name, cx| name.set_validator(|text, _| text.chars().count() <= NAME_LENGTH, cx));
            Form { owner, name, color, icon: DEFAULT_ICON, take: true, rows, fresh: true, _typed: typed }
        });
        self.menu = Some(Menu::New(form));
        cx.notify();
    }

    /// The open form: of rows, or of the button.
    pub(super) fn form(&self, of_rows: bool, cx: &App) -> Option<Entity<Form>> {
        let Some(Menu::New(form)) = &self.menu else { return None };
        Some(form.clone()).filter(|form| form.read(cx).rows.is_some() == of_rows)
    }

    /// The form a row's menu opened, which is gone by then: it points at nothing. Closed, it is still on its way back.
    pub(in crate::cheats) fn form_at_point(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (form, owner) = (self.form(true, cx), self.owner(cx));
        let point = Bounds { origin: self.form_at, size: Default::default() };
        let open = form.is_some();
        popover_at(t(cx, key::CHEATS_NEW_COLLECTION), "new-collection", point, move |_, _, _| div().children(form))
            .absolute()
            .bare()
            .align(Align::Start)
            .width(px(WIDTH))
            .open(open)
            .on_open_change(move |open, _, cx| {
                if !open {
                    owner.update(cx, |list, cx| _ = list.close_menu(cx));
                }
            })
    }
}

impl Form {
    fn create(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = trimmed(&self.name, cx) else { return };
        let (color, icon, take) = (self.color, self.icon, self.take);
        let rows = self.rows.clone();
        self.owner.update(cx, |list, cx| {
            let mut made = None;
            let fill = |sheet: &Sheet, collection: &mut Collection| match &rows {
                Some(rows) => sheet.toggle_members(rows, collection),
                None if take => sheet.take_live(collection),
                None => {}
            };
            list.to_trainer(cx, |trainers, game, cx| made = trainers.collect(game, (&name, icon, color), fill, cx));
            list.close_menu(cx);
            // One made of rows leaves the list where it is, for the next.
            if rows.is_none() && made.is_some() {
                list.choose_collection(made, cx);
            }
        });
    }

    fn live(&self, cx: &App) -> usize {
        self.owner.current(cx).and_then(|list| list.read(cx).sheet(cx).map(Sheet::active)).unwrap_or_default()
    }
}

impl Render for Form {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.fresh) {
            // After the popover took the focus for itself.
            let name = self.name.clone();
            window.defer(cx, move |window, cx| name.update(cx, |name, cx| name.focus(window, cx)));
        }
        let tk = tokens(cx);
        let set_color = cx.weak_entity();
        let set_icon = set_color.clone();
        let look = look(
            self.color,
            self.icon,
            move |color, _, cx| _ = set_color.update(cx, |form, cx| (form.color = color, cx.notify())),
            move |icon, _, cx| _ = set_icon.update(cx, |form, cx| (form.icon = icon, cx.notify())),
            cx,
        );
        let of = match &self.rows {
            Some(rows) => {
                let said = tf(cx, key::CHEATS_COLLECTION_WITH, &[("count", Arg::Num(rows.len() as f64))]);
                Some(text(Text::Hint, said, cx).text_color(tk.color.text_3).into_any_element())
            }
            None => Some(self.live(cx)).filter(|live| *live > 0).map(|live| {
                let said = tf(cx, key::CHEATS_COLLECT_LIVE, &[("count", Arg::Num(live as f64))]);
                let flip = cx.listener(|form, _, _, cx| {
                    form.take = !form.take;
                    cx.notify();
                });
                checkbox("collection-live", said, self.take, cx).labelled().on_press(flip).into_any_element()
            }),
        };
        let owner = self.owner.clone();
        let buttons = h_flex()
            .justify_end()
            .gap(tk.u(2.))
            .child(
                button("collection-cancel", t(cx, key::CHEATS_CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, _, cx| owner.update(cx, |list, cx| _ = list.close_menu(cx))),
            )
            .child(
                button("collection-create", t(cx, key::CHEATS_CREATE), Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press_unless(trimmed(&self.name, cx).is_none(), cx.listener(|form, _, window, cx| form.create(window, cx))),
            );
        v_flex()
            .gap(tk.u(4.))
            .child(captioned(key::CHEATS_NAME, cx).child(text_field(&self.name, t(cx, key::CHEATS_NAME))))
            .child(look)
            .children(of)
            .child(buttons)
    }
}

/// The swatches and the icon tiles, the picked ones lit.
pub(super) fn look(
    color: u8,
    glyph: &'static str,
    on_color: impl Fn(u8, &mut Window, &mut App) + Clone + 'static,
    on_icon: impl Fn(&'static str, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> Div {
    let tk = tokens(cx);
    let own = hue(color, cx);
    let swatches = (0..tk.color.hues.len() as u8).map(|at| {
        let pick = on_color.clone();
        swatch(("collection-color", usize::from(at)), (at + 1).to_string(), hue(at, cx), at == color, cx)
            .on_press(move |_, window, cx| pick(at, window, cx))
    });
    let tiles = ICONS.map(|(key, icon_of)| {
        let (picked, pick) = (key == glyph, on_icon.clone());
        pressable(key, key, Variant::Outline, Role::Neutral, Size::Md, cx)
            .role(Aria::RadioButton)
            .aria_toggled(picked.into())
            .size(px(TILE))
            .px_0()
            .when(picked, |tile| tile.bg(own.opacity(0.14)).border_color(own))
            .child(icon(icon_of.path(), 16., if picked { own } else { tk.color.text_3 }))
            .on_press(move |_, window, cx| pick(key, window, cx))
    });
    v_flex()
        .gap(tk.u(4.))
        .child(captioned(key::CHEATS_COLOR, cx).child(h_flex().justify_between().children(swatches)))
        .child(captioned(key::CHEATS_ICON, cx).child(h_flex().flex_wrap().gap(tk.u(2.)).children(tiles)))
}
