//! A row's collections: their icons before its hotkeys, the list of checks, and the menu of the row or of all the picked ones.

use client::profile::{COLLECTIONS_LIMIT, Collection};
use gpui_kit::{App, Context, Div, IntoElement, MouseButton, SharedString, Stateful, base::Align, prelude::*, px};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{ContextMenu, Item, Menu as Popup, Size, Variant, icon, pressable, text},
};

use super::{hue, listed};
use crate::{
    cheats::{CheatList, Menu, owner::Owner, row::Draw},
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};

/// The most icons of a row, then of one in the HUD's dock.
const MOST: [usize; 2] = [3, 2];

impl CheatList {
    pub(in crate::cheats) fn marks(&self, draw: &Draw, index: usize, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let open = self.menu == Some(Menu::Marks(index));
        // The last check taken out, its list is still open.
        let ids = draw.members.get(&index).map(Vec::as_slice).or(open.then_some(&[]))?;
        let collections = &self.trainers.read(cx).profiles().trainer(&draw.sheet.trainer).collections;
        let own: Vec<&Collection> = collections.iter().filter(|collection| ids.contains(&collection.id)).collect();
        let narrow = draw.view.narrow_depth.is_some();
        let (most, side) = (MOST[usize::from(narrow)], if narrow { 11. } else { 13. });
        // More than there is room for: the last place counts them.
        let shown = if own.len() > most { most - 1 } else { own.len() };
        let more = (own.len() > shown).then(|| SharedString::from(format!("+{}", own.len() - shown)));
        let names: Vec<&str> = own.iter().map(|collection| collection.name.as_str()).collect();
        let names = SharedString::from(names.join(", "));
        let icons: Vec<_> = own[..shown].iter().map(|own| (listed(&own.icon).1.path(), hue(own.color, cx))).collect();
        let (name, owner) = (names.clone(), self.owner(cx));
        let trigger = move |_: bool, cx: &App| {
            let tk = tokens(cx);
            pressable(("marks", index), name.clone(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                .flex_none()
                .h(px(22.))
                .px(tk.u(1.))
                .gap(tk.u(1.25))
                .children(icons.iter().map(|&(path, ink)| icon(path, side, ink)))
                .children(more.clone().map(|more| text(Text::Meta, more, cx).text_color(tk.color.text_3)))
        };
        let items = {
            let owner = owner.clone();
            move |cx: &App| owner.current(cx).map(|list| list.read(cx).memberships(vec![index], &owner, cx)).unwrap_or_default()
        };
        // By its end, which stays as icons come and go.
        let menu = Popup::new(names, trigger, items).align(Align::End).tipped().open(open, move |open, _, cx| {
            owner.update(cx, |list, cx| {
                if !open {
                    _ = list.close_menu(cx);
                    return;
                }
                list.menu = Some(Menu::Marks(index));
                cx.notify();
            });
        });
        Some(menu)
    }

    /// A check a collection, on once all the `rows` are in it, then a new one of them.
    fn memberships(&self, rows: Vec<usize>, owner: &Owner, cx: &App) -> Vec<Item> {
        let Some(sheet) = self.sheet(cx) else { return Vec::new() };
        let collections = &self.trainers.read(cx).profiles().trainer(&sheet.trainer).collections;
        let mut items: Vec<Item> = collections
            .iter()
            .map(|collection| {
                let (id, all, rows) = (collection.id, rows.len(), rows.clone());
                let within = rows.iter().filter(|&&row| sheet.has_row(row, collection)).count();
                let item = Item::new(collection.name.clone()).icon(listed(&collection.icon).1.path()).tint(hue(collection.color, cx));
                let item = item.checked(within == all).stays();
                let item = item.when(within > 0 && within < all, |item| item.meta(format!("{within} / {all}")));
                owner
                    .picks(item, move |list, _, cx| list.to_collection(id, cx, |sheet, collection| sheet.toggle_members(&rows, collection)))
            })
            .collect();
        let new = Item::new(t(cx, key::CHEATS_NEW_COLLECTION_OF)).icon(Icon::Plus.path()).rule();
        let new = new.disabled(collections.len() >= COLLECTIONS_LIMIT);
        items.push(owner.picks(new, move |list, window, cx| list.open_form(Some(rows.clone()), window, cx)));
        items
    }

    /// The row under its menu, of a right press: on a picked row it is about all of them, on another about that one.
    pub(in crate::cheats) fn row_menu(&self, index: usize, row: Stateful<Div>, name: SharedString, cx: &Context<Self>) -> ContextMenu {
        let owner = self.owner(cx);
        let items = {
            let owner = owner.clone();
            move |cx: &App| owner.current(cx).map(|list| list.read(cx).row_items(index, &owner, cx)).unwrap_or_default()
        };
        ContextMenu::new(name, row, items).open(self.menu == Some(Menu::Row(index)), move |open, _, cx| {
            owner.update(cx, |list, cx| {
                if !open {
                    _ = list.close_menu(cx);
                } else if list.edited(cx).is_none() {
                    list.aim(index, cx);
                    list.menu = Some(Menu::Row(index));
                    cx.notify();
                }
            });
        })
    }

    fn row_items(&self, index: usize, owner: &Owner, cx: &App) -> Vec<Item> {
        let (Some(sheet), Some(shown)) = (self.sheet(cx), &self.shown) else { return Vec::new() };
        let mut rows = self.picked_rows(index);
        rows.retain(|&row| sheet.pinnable(row));
        if rows.is_empty() {
            return Vec::new();
        }
        let several = |label: SharedString, count: usize| match count {
            1 => label,
            n => tf(cx, key::CHEATS_SEVERAL, &[("name", Arg::Str(&label)), ("count", Arg::Num(n as f64))]),
        };
        let mut items = Vec::new();
        let leaving = rows.clone();
        if let Some(collection) = self.on_strip(cx) {
            let (id, label) = (collection.id, tf(cx, key::CHEATS_LEAVE, &[("name", Arg::Str(&collection.name))]));
            items.push(owner.picks(Item::new(several(label, rows.len())).icon(Icon::Minus.path()), move |list, _, cx| {
                list.to_collection(id, cx, |sheet, collection| sheet.drop_members(&leaving, collection));
            }));
        } else if shown.leaves {
            items.push(owner.picks(
                Item::new(several(t(cx, key::CHEATS_UNSAVE), rows.len())).icon(Icon::Minus.path()),
                move |list, _, cx| {
                    list.to_trainer(cx, |trainers, game, cx| trainers.unsave(game, &leaving, cx));
                },
            ));
        }
        let pinned = rows.iter().all(|row| sheet.pinned.contains(row));
        let pin = Item::new(several(t(cx, if pinned { key::CHEATS_UNPIN } else { key::CHEATS_PIN }), rows.len())).icon(Icon::Pin.path());
        let pinning = rows.clone();
        items.push(owner.picks(pin.rule(), move |list, _, cx| {
            list.to_trainer(cx, |trainers, game, cx| trainers.toggle_pins(game, &pinning, cx));
        }));
        let saved: Vec<usize> = rows.iter().copied().filter(|&row| shown.saves && sheet.savable(row)).collect();
        if !saved.is_empty() {
            let label = t(cx, key::CHEATS_NEVER_SAVE);
            let never = Item::new(several(label, saved.len())).icon(Icon::SaveOff.path());
            let never = never.checked(saved.iter().all(|row| shown.never_saved.contains(row)));
            items.push(owner.picks(never, move |list, _, cx| {
                list.to_trainer(cx, |trainers, game, cx| trainers.toggle_never_saved(game, &saved, cx));
            }));
        }
        let label = several(t(cx, key::CHEATS_COLLECTIONS), rows.len());
        items.push(Item::new(label).icon(Icon::Layers.path()).branch(self.memberships(rows, owner, cx)));
        items
    }
}

/// A press that is the element's alone, never its row's.
pub(in crate::cheats) fn own_press<E: InteractiveElement>(element: E) -> E {
    element.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}
