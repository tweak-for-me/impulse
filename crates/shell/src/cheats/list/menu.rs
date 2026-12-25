//! List settings: categories, display, keyboard and resets.

use client::{library::GameId, profile::ModLayout, trainer::Sheet};
use gpui_kit::{App, Context, IntoElement, Window, base::Align, prelude::*, px};
use i18n::{Arg, Key};
use tweak_ui::{
    Role,
    widgets::{Item, Menu, badge},
};

use crate::{
    cheats::{CheatList, owner::Owner},
    ui::{
        assets::Icon,
        dialog::ask,
        key,
        menu::list_options,
        text::{t, tf},
    },
};

/// The menu's least width.
const MENU: f32 = 260.;
const LAYOUTS: [(ModLayout, Key, Icon); 3] = [
    (ModLayout::Auto, key::CHEATS_AUTO, Icon::Auto),
    (ModLayout::List, key::CHEATS_LIST, Icon::Mods),
    (ModLayout::Table, key::CHEATS_GRID, Icon::Table),
];

impl CheatList {
    pub(super) fn list_menu(&self, sheet: &Sheet, hidden: usize, cx: &Context<Self>) -> impl IntoElement + use<> {
        let clashes = self.hotkeys.read(cx).clash_count(&sheet.trainer);
        let label = match (clashes, hidden) {
            (0, 0) => t(cx, key::CHEATS_MENU),
            (0, n) => tf(cx, key::CHEATS_HIDDEN, &[("count", Arg::Num(n as f64))]),
            (n, _) => tf(cx, key::CHEATS_CLASHES, &[("count", Arg::Num(n as f64))]),
        };
        let (owner, name, id) = (self.owner(cx), label.clone(), ("list-menu", self.edition));
        // The clashes' count takes the corner the filter's dot would.
        let trigger = move |open: bool, cx: &App| {
            list_options(id, &name, Icon::Settings, hidden > 0 && clashes == 0, open, cx).when(clashes > 0, |trigger| {
                let count = badge(clashes.to_string(), Role::Warning).small().absolute().top(px(-4.)).right(px(-4.));
                trigger.relative().child(count)
            })
        };
        let items = move |cx: &App| owner.current(cx).map(|list| list.read(cx).list_items(&owner, cx)).unwrap_or_default();
        Menu::new(label, trigger, items).align(Align::End).width(px(MENU)).tipped()
    }

    /// The categories, the layout, the numpad, then the resets, each while it would do something.
    fn list_items(&self, owner: &Owner, cx: &App) -> Vec<Item> {
        let (Some(printed), Some(sheet), Some(shown)) = (&self.printed, self.sheet(cx), &self.shown) else { return Vec::new() };
        let profile = self.trainers.read(cx).trainer_profile(&printed.game);
        // A category's pick keeps the menu open: the user may hide several.
        let category = |(id, first, count): (&str, usize, usize)| {
            let row = Item::new(printed.rows[first].section.clone()).checked(!profile.hidden.contains(id)).meta(count.to_string());
            let id = id.to_owned();
            owner.picks(row, move |list, _, cx| list.to_trainer(cx, |trainers, game, cx| trainers.toggle_hidden(game, Some(&id), cx)))
        };
        let categories: Vec<Item> = sheet.sections().map(category).collect();
        let mut items = Vec::new();
        if !categories.is_empty() {
            let (total, hidden) = (categories.len(), shown.listing.hidden);
            let shown = format!("{} / {total}", total - hidden);
            items.push(row(key::CHEATS_MENU_CATEGORIES, Icon::Mods, cx).meta(shown).branch(categories));
        }
        let auto = ModLayout::Auto.resolve(shown.listing.total);
        for (layout, label, icon) in LAYOUTS {
            let row = row(label, icon, cx).checked(profile.layout == layout);
            let row = match LAYOUTS.iter().find(|(now, ..)| layout == ModLayout::Auto && *now == auto) {
                Some((_, now, _)) => row.group(t(cx, key::CHEATS_LAYOUT)).meta(t(cx, *now)),
                None => row,
            };
            let set = move |list: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                list.to_trainer(cx, |trainers, game, cx| trainers.set_layout(game, layout, cx));
            };
            items.push(owner.picks(row, set));
        }
        if self.hotkeys.read(cx).adaptable(&printed.game, cx) {
            let row = row(key::CHEATS_MENU_NUMPAD, Icon::Keyboard, cx).group(t(cx, key::CHEATS_MENU_KEYBOARD));
            let game = printed.game.clone();
            items.push(owner.picks(row, move |list, window, cx| {
                list.hotkeys.update(cx, |hotkeys, cx| hotkeys.adapt_numpad(&game, window, cx));
            }));
        }
        let mut resets = self.resets(owner, &printed.game, sheet, shown.listing.hidden, cx).into_iter();
        items.extend(resets.next().map(Item::rule));
        items.extend(resets);
        items
    }

    fn resets(&self, owner: &Owner, game: &GameId, sheet: &Sheet, hidden: usize, cx: &App) -> Vec<Item> {
        let mut resets = Vec::new();
        if self.hotkeys.read(cx).chose(game, cx) {
            let row = row(key::CHEATS_MENU_RESET_HOTKEYS, Icon::Undo, cx);
            resets.push(owner.picks(row, |list, window, cx| list.ask_hotkeys(false, window, cx)));
        }
        let keyed = self.trainers.read(cx).profiles().trainer(&sheet.trainer).keyed().next().is_some();
        let bound = sheet.hotkeys.iter().flatten().any(Option::is_some);
        if keyed || bound || sheet.value_keys.iter().flatten().any(|key| key.chord.is_some()) {
            let row = row(key::CHEATS_MENU_UNSET_HOTKEYS, Icon::Close, cx);
            resets.push(owner.picks(row, |list, window, cx| list.ask_hotkeys(true, window, cx)));
        }
        if hidden > 0 {
            let row = row(key::CHEATS_MENU_RESET_FILTERS, Icon::Eye, cx);
            resets.push(owner.picks(row, |list, _, cx| list.to_trainer(cx, |trainers, game, cx| trainers.toggle_hidden(game, None, cx))));
        }
        resets
    }

    /// Asks, then turns every key of the open game's trainer back to the trainer's own, or off (`unset`).
    fn ask_hotkeys(&self, unset: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else { return };
        let (hotkeys, id) = (self.hotkeys.clone(), game.id.clone());
        let words = match unset {
            false => (key::CHEATS_MENU_RESET_HOTKEYS, key::CHEATS_RESET_HOTKEYS_ASK, key::CHEATS_RESET),
            true => (key::CHEATS_MENU_UNSET_HOTKEYS, key::CHEATS_UNSET_HOTKEYS_ASK, key::HOTKEYS_UNSET),
        };
        let owner = self.owner(cx);
        ask(
            words,
            &game.name,
            move |_, cx| {
                if owner.current(cx).is_some() {
                    hotkeys.update(cx, |hotkeys, cx| hotkeys.renew_game(&id, unset, cx));
                }
            },
            window,
            cx,
        );
    }
}

fn row(label: Key, icon: Icon, cx: &App) -> Item {
    Item::new(t(cx, label)).icon(icon.path())
}
