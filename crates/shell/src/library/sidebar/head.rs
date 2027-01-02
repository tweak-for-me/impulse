//! The list's head: how many games it lists, the `⋮` menu of how it lists them (a right press off the rows opens it
//! too), the filter.

use gpui_kit::{
    App, Context, Div, IntoElement, MouseButton,
    base::Align,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Item, Menu, Press, Size, Variant, WithTip, button, clipped, icon, icon_button, text, text_field, tip},
};

use super::{
    Sidebar,
    entries::{HIDDEN, Listing},
};
use crate::{
    settings::{Badges, Prefs, Sort, Switch},
    ui::{
        assets::Icon,
        input::{clear_filter, slash},
        key,
        menu::{choices, list_options},
        text::{t, tf},
    },
};

/// The menu's least width.
const MENU: f32 = 220.;

impl Sidebar {
    pub(super) fn head(&self, shown: usize, total: usize, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let count = if shown < total {
            tf(cx, key::LIBRARY_FILTERED, &[("shown", Arg::Num(shown as f64)), ("total", Arg::Num(total as f64))])
        } else {
            total.to_string().into()
        };
        let title = h_flex()
            .min_w_0()
            .gap(tk.u(1.75))
            .child(text(Text::Meta, t(cx, key::LIBRARY_GAMES), cx).text_color(tk.color.text_3))
            .child(text(Text::Meta, "/", cx).text_color(tk.color.text_4))
            .child(clipped("library-count", Text::Meta, count).min_w_0().text_color(tk.color.text_2));
        let bar = h_flex().h(px(44.)).pl(tk.u(4.)).pr(tk.u(2.5)).justify_between().border_b_1().border_color(tk.color.stroke_1);
        let bar = bar.on_mouse_down(MouseButton::Right, Self::on_right_off(cx));
        let filter = text_field(&self.filter, t(cx, key::LIBRARY_FILTER)).mx(tk.u(3.)).mt(tk.u(2.5)).mb(tk.u(1.5)).leading(slash(cx));
        let filter = filter.when(!self.query.is_empty(), |field| field.trailing(clear_filter("clear-games", &self.filter, cx)));
        v_flex().flex_none().child(bar.child(title).child(self.list_menu(cx))).child(filter)
    }

    pub(super) fn no_matches(&self, rail: bool, filtered: bool, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let message = if filtered { key::LIBRARY_NO_TRAINERS } else { key::LIBRARY_NO_MATCH };
        let panel = v_flex().items_start().gap(tk.u(2.)).py(tk.u(2.5));
        let name = t(cx, key::LIBRARY_SHOW_ALL);
        let show = cx.listener(|sidebar, _, _, cx| {
            sidebar.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.set_switch(Switch::WithTrainerOnly, false), cx))
        });
        if rail {
            return panel.child(
                icon_button("all-games", name, icon(Icon::Filter.path(), 15., tk.color.accent.ink), 28., cx).on_press(show).tipped(),
            );
        }
        panel
            .px(tk.u(4.))
            .child(text(Text::Meta, t(cx, message), cx).text_color(tk.color.text_3))
            .when(filtered, |panel| panel.child(button("all-games", name, Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(show)))
    }

    /// The `⋮` button, lit while the trainer filter is on.
    fn list_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let filtered = self.listing.trainer_only;
        let label = t(cx, key::LIBRARY_MENU);
        let tip = tip(if filtered { t(cx, key::LIBRARY_TRAINER_ONLY) } else { label.clone() });
        let (view, name) = (cx.entity(), label.clone());
        let trigger = move |open: bool, cx: &App| list_options("library-menu", &name, Icon::MoreVertical, filtered, open, cx);
        Menu::new(label, trigger, move |cx: &App| view.read(cx).list_items(cx)).align(Align::End).width(px(MENU)).tip(tip)
    }

    /// `Badges ▸` while two or more engines are on, `Sort ▸`, the trainer filter, and the hidden games' switch while
    /// there are any.
    pub(super) fn list_items(&self, cx: &App) -> Vec<Item> {
        let Listing { badges, sort, show_hidden, .. } = self.listing;
        let hidden = self.sections[HIDDEN].len();
        let mut items = Vec::new();
        if self.library.read(cx).engines(cx).enabled().nth(1).is_some() {
            let item = Item::new(t(cx, key::BADGES)).icon(Icon::Badges.path());
            items.push(self.pref(item, &Badges::CHOICES, badges, |prefs, badges| prefs.badges = badges, cx));
        }
        let item = Item::new(t(cx, key::LIBRARY_SORT)).icon(Icon::Sort.path());
        items.push(self.pref(item, &Sort::CHOICES, sort, |prefs, sort| prefs.sort = sort, cx));
        items.push(self.trainer_filter(cx));
        if hidden > 0 {
            let item = Item::new(t(cx, key::LIBRARY_SHOW_HIDDEN)).icon(Icon::EyeOff.path()).checked(show_hidden).meta(hidden.to_string());
            items.push(self.sets(item, |prefs| prefs.show_hidden = !prefs.show_hidden));
        }
        items
    }

    /// The trainer filter, a command of a game without a trainer too.
    pub(super) fn trainer_filter(&self, cx: &App) -> Item {
        let item = Item::new(t(cx, key::LIBRARY_TRAINER_ONLY)).icon(Icon::Filter.path()).checked(self.listing.trainer_only);
        self.sets(item, |prefs| prefs.set_switch(Switch::WithTrainerOnly, !prefs.is_on(Switch::WithTrainerOnly)))
    }

    fn sets(&self, item: Item, set: impl Fn(&mut Prefs) + 'static) -> Item {
        item.on_pick_in(&self.settings.downgrade(), move |settings, _, cx| settings.edit(&set, cx))
    }

    /// `item` with `all` beside it, `now` marked and named at its end.
    fn pref<T: Copy + PartialEq + 'static>(&self, item: Item, all: &[(Key, T)], now: T, set: fn(&mut Prefs, T), cx: &App) -> Item {
        let here = all.iter().find(|(_, choice)| *choice == now).map(|&(label, _)| t(cx, label));
        let picks = |row, choice| self.sets(row, move |prefs| set(prefs, choice));
        choices(item, all.iter().copied(), now, picks, cx).when_some(here, Item::meta)
    }
}
