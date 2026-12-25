//! Collections: the user's sets of mods, a chip each over the list. A press filters the list by one and turns nothing on;
//! turning on and editing are its strip's and its menu's.

pub(super) mod form;
pub(super) mod marks;
mod strip;

use client::{
    bindings::Target,
    profile::{COLLECTIONS_LIMIT, Collection},
};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, IntoElement, Stateful, Subscription, Window,
    component::{h_flex, input::InputState},
    div,
    prelude::*,
    px,
};
use model::Ref;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{ContextMenu, Item, Press, Size, Variant, WithTip, badge, button_with_icon, icon, popover, pressable, text},
};

use super::{CheatList, EditorClosed, owner::Owner, shown::Shown, view::Scope};
use crate::ui::{assets::Icon, dialog::ask, key, text::t};

/// By the key `games.json` keeps; an unknown key shows the first.
const ICONS: [(&str, Icon); 12] = [
    ("swords", Icon::Swords),
    ("shield", Icon::Shield),
    ("heart", Icon::Heart),
    ("zap", Icon::Zap),
    ("skull", Icon::Skull),
    ("crosshair", Icon::Crosshair),
    ("flame", Icon::Flame),
    ("gem", Icon::Gem),
    ("coins", Icon::Coins),
    ("rocket", Icon::Rocket),
    ("ghost", Icon::Ghost),
    ("crown", Icon::Crown),
];
const DEFAULT_ICON: &str = ICONS[0].0;

/// The collection the list is filtered by, of that trainer. The tab it was on is back after it.
pub(super) struct Chosen {
    trainer: Ref,
    id: u32,
    editing: Option<Editing>,
}

impl Chosen {
    pub fn edits(&self) -> bool {
        self.editing.is_some()
    }
}

struct Editing {
    name: Entity<InputState>,
    _typed: Subscription,
}

fn listed(key: &str) -> (&'static str, Icon) {
    *ICONS.iter().find(|(known, _)| *known == key).unwrap_or(&ICONS[0])
}

pub(super) fn hue(color: u8, cx: &App) -> Hsla {
    let hues = &tokens(cx).color.hues;
    hues[usize::from(color) % hues.len()]
}

impl CheatList {
    pub(super) fn collection<'a>(&self, cx: &'a App) -> Option<&'a Collection> {
        let (chosen, sheet) = (self.chosen.as_ref()?, self.sheet(cx)?);
        self.trainers.read(cx).profiles().trainer(&sheet.trainer).collection(chosen.id).filter(|_| chosen.trainer == sheet.trainer)
    }

    /// The one the strip is of.
    pub(super) fn on_strip<'a>(&self, cx: &'a App) -> Option<&'a Collection> {
        self.collection(cx).filter(|_| !self.only_refused)
    }

    fn can_switch(&self, collection: &Collection, shown: &Shown, cx: &App) -> bool {
        shown.running && (shown.on == Some(collection.id) || self.sheet(cx).is_some_and(|sheet| sheet.applies(collection)))
    }

    /// The collection whose members and values the rows show and set, in place of the game's.
    pub(super) fn edited<'a>(&self, cx: &'a App) -> Option<&'a Collection> {
        self.chosen.as_ref().filter(|chosen| chosen.edits())?;
        self.collection(cx)
    }

    /// Filters the list by a collection; none, and it is back on its tab.
    pub(super) fn choose_collection(&mut self, id: Option<u32>, cx: &mut Context<Self>) {
        self.leave_edit(cx);
        let Some(trainer) = self.sheet(cx).map(|sheet| sheet.trainer.clone()) else { return };
        self.chosen = id.map(|id| Chosen { trainer, id, editing: None });
        self.rows_turned(false, cx);
    }

    /// The rows are other ones, or show other values; `whose`: their controls set another owner's.
    fn rows_turned(&mut self, whose: bool, cx: &mut Context<Self>) {
        let running = self.is_running(cx);
        if let Some(printed) = self.printed.as_mut().filter(|_| whose || !running) {
            printed.attempt(printed.run);
        }
        self.edition += usize::from(whose);
        (self.only_refused, self.shown, self.menu) = (false, None, None);
        cx.notify();
    }

    fn edit_collection(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_text(window, cx);
        self.choose_collection(Some(id), cx);
        let editing = self.editing(id, window, cx);
        if let Some(chosen) = &mut self.chosen {
            chosen.editing = editing;
        }
        self.rows_turned(true, cx);
    }

    /// `false` when nothing was edited.
    pub(super) fn leave_edit(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(chosen) = self.chosen.as_mut().filter(|chosen| chosen.edits()) else { return false };
        chosen.editing = None;
        self.rows_turned(true, cx);
        cx.emit(EditorClosed);
        true
    }

    /// Deleted here or by a device: another may take its id.
    pub(super) fn chosen_is_gone(&self, cx: &App) -> bool {
        let open = |chosen: &Chosen| self.sheet(cx).is_some_and(|sheet| sheet.trainer == chosen.trainer);
        self.chosen.as_ref().is_some_and(open) && self.collection(cx).is_none()
    }

    /// The edited collection changed.
    pub(super) fn show_edited(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(collection), Some(sheet), Some(printed)) = (self.edited(cx), self.sheet(cx), &self.printed) else { return };
        let values: Vec<_> = printed.fields.keys().map(|&index| (index, sheet.member_value(index, collection))).collect();
        for (index, value) in values {
            if let Some(field) = self.printed.as_mut().and_then(|printed| printed.fields.get_mut(&index))
                && field.shown != value
            {
                field.put(value, window, cx);
            }
        }
    }

    fn to_collection(&self, id: u32, cx: &mut Context<Self>, change: impl FnOnce(&client::trainer::Sheet, &mut Collection)) {
        self.to_trainer(cx, |trainers, game, cx| trainers.edit_collection(game, id, change, cx));
    }

    /// `to_collection`, of the one being edited.
    pub(super) fn to_edited(&self, cx: &mut Context<Self>, change: impl FnOnce(&client::trainer::Sheet, &mut Collection)) {
        if let Some(id) = self.edited(cx).map(|collection| collection.id) {
            self.to_collection(id, cx, change);
        }
    }

    fn toggle_collection(&mut self, id: u32, cx: &mut Context<Self>) {
        let Some(game) = self.selected(cx) else { return };
        self.runs.update(cx, |runs, cx| runs.toggle_collection(&game, id, cx));
    }

    fn ask_delete(&self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.sheet(cx) else { return };
        let Some(collection) = self.trainers.read(cx).profiles().trainer(&sheet.trainer).collection(id) else { return };
        let (name, owner) = (collection.name.clone(), self.owner(cx));
        let words = (key::CHEATS_DELETE_COLLECTION, key::CHEATS_DELETE_COLLECTION_ASK, key::CHEATS_DELETE);
        let delete = move |_: &mut Window, cx: &mut App| {
            owner.update(cx, |list, cx| list.to_trainer(cx, |trainers, game, cx| trainers.delete_collection(game, id, cx)));
        };
        ask(words, &name, delete, window, cx);
    }

    pub(super) fn collections_bar(&self, shown: &Shown, collections: &[Collection], cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let label = t(cx, key::CHEATS_COLLECTION);
        // Beside the chips the plus says it alone, where room is short.
        let bare = self.narrow_depth.is_some() && !collections.is_empty();
        let add = match bare {
            true => {
                let plus = pressable("collection-add", t(cx, key::CHEATS_NEW_COLLECTION), Variant::Outline, Role::Neutral, Size::Sm, cx);
                plus.px(tk.u(2.)).child(icon(Icon::Plus.path(), 13., tk.color.text_2))
            }
            false => button_with_icon("collection-add", label, Icon::Plus.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .gap(tk.u(1.5))
                .px(tk.u(2.)),
        };
        let bar =
            h_flex().id("collections").flex_1().min_w_0().h(px(32.)).gap(tk.u(1.5)).overflow_x_scroll().track_scroll(&self.chips_scroll);
        let bar = match collections.len() < COLLECTIONS_LIMIT {
            true => bar.child(self.form_popover(add, bare, cx)),
            false => bar.child(add.unavailable()),
        };
        let scroll = self.chips_scroll.clone();
        // Wider than its place, the wheel moves the chips alone, as the game's bar.
        bar.on_scroll(move |_, _, cx| {
            if scroll.max_offset().x > px(0.) {
                cx.stop_propagation();
            }
        })
        .children(collections.iter().map(|collection| self.chip(collection, shown, cx)))
    }

    fn form_popover(&self, add: Stateful<Div>, tipped: bool, cx: &Context<Self>) -> AnyElement {
        let (form, owner) = (self.form(false, cx), self.owner(cx));
        let open = form.is_some();
        let form = popover(t(cx, key::CHEATS_NEW_COLLECTION), add, move |_, _, _| div().children(form))
            .align(gpui_kit::base::Align::Start)
            .width(px(form::WIDTH))
            .open(open)
            .on_open_change(move |open, window, cx| {
                owner.update(cx, |list, cx| match open {
                    true => list.open_form(None, window, cx),
                    false => _ = list.close_menu(cx),
                });
            });
        if tipped { form.tipped().into_any_element() } else { form.into_any_element() }
    }

    fn chip(&self, collection: &Collection, shown: &Shown, cx: &Context<Self>) -> impl IntoElement + use<> {
        let tk = tokens(cx);
        let (id, hue) = (collection.id, hue(collection.color, cx));
        let chosen = shown.scope == Scope::Collection(id);
        let hotkey = collection.chord().filter(|_| self.shows_keys()).map(|chord| {
            let trainer = self.sheet(cx).map(|sheet| sheet.trainer.clone());
            let clashes = trainer.is_some_and(|trainer| self.hotkeys.read(cx).clash(&Target::Collection { trainer, id }).is_some());
            let ink = if clashes { tk.color.warning.ink } else { tk.color.text_3 };
            text(Text::Tag, chord.to_string(), cx).text_color(ink)
        });
        let chip = pressable(("collection", id), collection.name.clone(), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .px(tk.u(2.25))
            .gap(tk.u(1.75))
            .aria_toggled(chosen.into())
            .text_color(if chosen { tk.color.text_1 } else { tk.color.text_2 })
            .when(chosen, |chip| chip.bg(hue.opacity(0.16)).border_color(hue.opacity(0.55)))
            .on_press(self.action(cx, move |list, _, _, cx| list.choose_collection((!chosen).then_some(id), cx)))
            .child(icon(listed(&collection.icon).1.path(), 13., hue))
            .child(text(Text::Tag, collection.name.clone(), cx))
            .children(hotkey)
            .when(shown.on == Some(id), |chip| chip.child(badge(t(cx, key::ON), Role::Accent).small()));
        let owner = self.owner(cx);
        let items = move |cx: &App| owner.current(cx).map(|list| list.read(cx).chip_items(id, &owner, cx)).unwrap_or_default();
        ContextMenu::new(collection.name.clone(), chip, items)
    }

    fn chip_items(&self, id: u32, owner: &Owner, cx: &App) -> Vec<Item> {
        let (Some(shown), Some(sheet)) = (&self.shown, self.sheet(cx)) else { return Vec::new() };
        let Some(collection) = self.trainers.read(cx).profiles().trainer(&sheet.trainer).collection(id) else { return Vec::new() };
        let on = shown.on == Some(id);
        let power = Item::new(t(cx, if on { key::CHEATS_TURN_OFF } else { key::CHEATS_ACTIVATE })).icon(Icon::Zap.path());
        let edit = Item::new(t(cx, key::CHEATS_EDIT)).icon(Icon::Edit.path());
        let delete = Item::new(t(cx, key::CHEATS_DELETE)).icon(Icon::Trash.path()).danger().rule();
        vec![
            owner.picks(power, move |list, _, cx| list.toggle_collection(id, cx)).disabled(!self.can_switch(collection, shown, cx)),
            owner.picks(edit, move |list, window, cx| list.edit_collection(id, window, cx)),
            owner.picks(delete, move |list, window, cx| list.ask_delete(id, window, cx)),
        ]
    }
}
