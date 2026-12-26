//! A hotkey's menu at a right press on its cap: new keys, none, its default, and none for each hotkey that fires with it.
//! Its items are made only while it is open.

use client::{
    bindings::{Choice, Target},
    profile::Collection,
};
use gpui_kit::{App, Context, Div, Entity, SharedString, Stateful};
use i18n::Arg;
use model::{Chord, Key, Kind};
use tweak_ui::widgets::{ContextMenu, Item};

use super::Hotkeys;
use crate::ui::{
    assets::Icon,
    key,
    text::{t, tf},
};

/// `area`, the cap or the button that holds it, with `target`'s menu.
pub(super) fn keys_menu(hotkeys: &Entity<Hotkeys>, target: &Target, area: Stateful<Div>, cx: &App) -> ContextMenu {
    let open = hotkeys.read(cx).menu.as_ref() == Some(target);
    let (offered, opened) = (hotkeys.clone(), hotkeys.clone());
    let (of, shown) = (target.clone(), target.clone());
    ContextMenu::new(t(cx, key::HOTKEYS_MENU), area, move |cx: &App| items(&offered, of, cx))
        .open(open, move |open, _, cx| opened.update(cx, |hotkeys, cx| hotkeys.show_menu(open.then(|| shown.clone()), cx)))
}

fn items(hotkeys: &Entity<Hotkeys>, target: Target, cx: &App) -> Vec<Item> {
    let (view, hotkeys) = (hotkeys.downgrade(), hotkeys.read(cx));
    let (now, default, kind) = hotkeys.keys(&target, cx);
    let required = |target: &Target| matches!(target, Target::Global(global) if global.required());
    let item = |label: SharedString, icon: Icon| Item::new(label).icon(icon.path());
    let choose = |item: Item, target: &Target, choice: Choice| {
        let target = target.clone();
        item.on_pick_in(&view, move |hotkeys, _, cx| hotkeys.choose(&target, choice, cx))
    };
    let of = target.clone();
    let change = item(t(cx, key::HOTKEYS_CHANGE), Icon::Keyboard)
        .on_pick_in(&view, move |hotkeys, window, cx| hotkeys.capture(of.clone(), window, cx));
    let unset = item(t(cx, key::HOTKEYS_UNSET), Icon::Close).disabled(required(&target) || now.is_none());
    let mut items = vec![change, choose(unset, &target, Choice::Unbound)];
    let valued = matches!(target, Target::Value { .. });
    // The user made the others: they have no default.
    if matches!(target, Target::Global(_) | Target::Cheat { .. }) {
        let keys = default.map_or_else(|| t(cx, key::HOTKEYS_NONE).to_string(), |chord| chord.to_string());
        let reset = item(tf(cx, key::HOTKEYS_DEFAULT, &[("keys", Arg::Str(&keys))]), Icon::Undo).disabled(now == default);
        items.push(choose(reset, &target, Choice::Default));
    }
    let flags = hotkeys.flags(&target);
    if !matches!(target, Target::Global(_)) {
        let of = target.clone();
        let block = item(t(cx, key::HOTKEYS_BLOCK), Icon::EyeOff).checked(flags.block).rule();
        items.push(block.on_pick_in(&view, move |hotkeys, _, cx| hotkeys.set_blocks(&of, !flags.block, cx)));
    }
    if kind == Some(Kind::Toggle) {
        let of = target.clone();
        let hold = item(t(cx, key::HOTKEYS_HOLD), Icon::HandGrab).checked(flags.hold);
        items.push(hold.on_pick_in(&view, move |hotkeys, _, cx| hotkeys.set_holds(&of, !flags.hold, cx)));
    }
    if valued {
        let of = target.clone();
        let remove = item(t(cx, key::HOTKEYS_REMOVE), Icon::Trash).danger();
        items.push(remove.on_pick_in(&view, move |hotkeys, _, cx| hotkeys.remove_value_key(&of, cx)));
    }
    let with = hotkeys.clash(&target).map_or(&[][..], |clash| &clash.with[..]);
    items.extend(with.iter().enumerate().map(|(at, (other, name))| {
        let unset = item(tf(cx, key::HOTKEYS_UNSET_OTHER, &[("name", Arg::Str(name))]), Icon::Unlink).disabled(required(other));
        choose(if at == 0 { unset.rule() } else { unset }, other, Choice::Unbound)
    }));
    items
}

impl Hotkeys {
    /// The cap that must stay mounted while its menu or capture is open.
    pub fn active_cap(&self) -> Option<&Target> {
        self.menu.as_ref().or_else(|| self.capturing())
    }

    /// `target`'s keys now, its default and its cheat's kind.
    fn keys(&self, target: &Target, cx: &App) -> (Option<Chord>, Option<Chord>, Option<Kind>) {
        let chord = |key: Option<Key>| key.and_then(|key| Chord::from_vks(&key.vks().map(u16::from).collect::<Vec<_>>()));
        let (trainer, cheat) = match target {
            Target::Global(global) => return (chord(self.global(*global)), chord(Some(global.default_key())), None),
            Target::Collection { trainer, id } => {
                let kept = self.trainers.read(cx).profiles().trainer(trainer).collection(*id);
                return (kept.and_then(Collection::chord), None, None);
            }
            Target::Cheat { trainer, cheat, .. } | Target::Value { trainer, cheat, .. } => (trainer, cheat),
        };
        let trainers = self.trainers.read(cx);
        let sheet = trainers.sheets().find(|sheet| sheet.trainer == *trainer);
        let found = sheet.and_then(|sheet| Some((sheet, sheet.cheats().iter().position(|found| found.id == *cheat)?)));
        let Some((sheet, at)) = found else { return (None, None, None) };
        let cheat = &sheet.cheats()[at];
        let (now, default) = match target {
            Target::Cheat { slot, .. } => {
                let slot = |slots: &[Option<Chord>]| slots.get(*slot).copied().flatten();
                (slot(&sheet.hotkeys[at]), slot(&cheat.hotkeys))
            }
            Target::Value { id, .. } => (sheet.value_keys[at].iter().find(|key| key.id == *id).and_then(|key| key.chord), None),
            Target::Global(_) | Target::Collection { .. } => (None, None),
        };
        (now, default, Some(cheat.kind))
    }

    /// Opens `target`'s menu, or closes the one open; a capture ends either way.
    fn show_menu(&mut self, target: Option<Target>, cx: &mut Context<Self>) {
        self.cancel(cx);
        self.menu = target;
        cx.notify();
    }
}
