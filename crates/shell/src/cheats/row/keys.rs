//! A single action binds inline. Multiple actions share a popover with the row's value keys.

use std::time::Duration;

use client::{
    bindings::Target,
    trainer::{Sheet, settle_key, takes_value_keys},
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, Entity, IntoElement, SharedString, Subscription, Window,
    base::Align,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use model::{Cheat, Chord, Kind};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Dropdown, MenuEvent, Press, Size, Variant, WithTip, button_with_icon, checkbox, clipped, dot, icon, icon_button, popover, rule,
        text, text_field, tip,
    },
};

use super::Draw;
use crate::{
    cheats::{
        CheatList, Menu,
        printed::{Bindings, Printed, Row, body, number_input},
    },
    hotkeys::{remark, slot, slot_target, value_cap},
    ui::{assets::Icon, key, select::select_face, text::t},
};

// Sooner than a name's tip: it is read in place of a press.
const PREVIEW: Duration = Duration::from_millis(250);

impl CheatList {
    /// A trigger aggregates clashes and flags, but each slot in its popover still owns its binding.
    pub(super) fn keys_button(&self, draw: &Draw, index: usize, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (sheet, printed) = (draw.sheet, draw.printed);
        let row = &printed.rows[index];
        if row.bindings == Bindings::Inline {
            return slot(&self.hotkeys, sheet, (index, 0), &row.keys[0], cx).into_any_element();
        }
        let (clash, flagged) = self.hotkeys.read(cx).marks(&sheet.trainer, &sheet.cheats()[index].id);
        let label = t(
            cx,
            match (clash, flagged) {
                (true, true) => key::HOTKEYS_CONFLICT_SPECIAL,
                (true, false) => key::HOTKEYS_CONFLICT,
                (false, true) => key::HOTKEYS_SPECIAL,
                (false, false) => key::HOTKEYS_BUTTON,
            },
        );
        let ink = if row.bound.is_some() { tk.color.text_3 } else { tk.color.text_4 };
        let face = icon_button(("keys", index), label.clone(), icon(Icon::Keyboard.path(), 14., ink), 24., cx)
            .relative()
            .when_some(row.bound.clone(), |face, count| {
                // Lower than the icon, and before it: the icons keep one right edge.
                let count = text(Text::Tag, count, cx).text_size(tk.text(9.)).text_color(ink);
                face.flex_row_reverse().w_auto().px(px(5.)).gap(px(3.)).child(count)
            })
            .when(clash, |face| face.child(dot(tk.color.warning.ink, 4., cx).absolute().top(px(2.)).right_0()))
            .when(flagged, |face| face.child(dot(tk.color.info.ink, 4., cx).absolute().bottom(px(2.)).right_0()));
        let open = matches!(self.menu, Some(Menu::Keys(at, _)) if at == index);
        let (list, seen, owner) = (cx.entity(), cx.entity(), self.owner(cx));
        let keys = popover(row.name.clone(), face, move |_, _, cx| list.read(cx).keys(index, cx).unwrap_or_else(div))
            .align(Align::End)
            .width(px(320.))
            .open(open)
            .on_open_change(move |open, window, cx| owner.update(cx, |list, cx| list.open_keys(index, open, window, cx)));
        if open {
            return keys.into_any_element();
        }
        keys.tip(tip(label).delay(PREVIEW).body(move |_, cx| seen.read(cx).preview(index, cx).unwrap_or_else(div))).into_any_element()
    }

    /// What its popover would list, only to read: each action, its keys, and what is wrong or special about them.
    fn preview(&self, index: usize, cx: &App) -> Option<Div> {
        let (printed, sheet) = (self.printed.as_ref()?, self.sheet(cx)?);
        let (tk, hotkeys) = (tokens(cx), self.hotkeys.read(cx));
        let row = printed.rows.get(index)?;
        let line = |said: SharedString, target: Target, chord: &Option<Chord>| {
            let remark = remark(hotkeys, &target, cx);
            let ink = match (&remark, chord) {
                (Some((role, _)), _) => tk.color.tone(*role).ink,
                (None, Some(_)) => tk.color.text_1,
                (None, None) => tk.color.text_4,
            };
            let said = text(Text::Hint, said, cx).text_color(tk.color.text_2);
            let line = h_flex().justify_between().gap(tk.u(4.)).child(said);
            v_flex()
                .child(line.child(text(Text::Tag, body(chord), cx).flex_none().text_color(ink)))
                .children(remark.map(|(_, said)| text(Text::Hint, said, cx).text_color(ink)))
        };
        let slots = slots(printed, sheet, index, cx).map(|(at, n, said)| line(said, slot_target(sheet, (at, n)), &sheet.hotkeys[at][n]));
        let values = sheet.value_keys[index].iter().zip(&row.values).map(|(value, (said, _))| {
            let target = Target::Value { trainer: sheet.trainer.clone(), cheat: sheet.cheats()[index].id.clone(), id: value.id };
            line(said.clone(), target, &value.chord)
        });
        Some(v_flex().gap(tk.u(1.)).children(slots).children(values))
    }

    fn open_keys(&mut self, index: usize, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !open {
            if matches!(self.menu, Some(Menu::Keys(at, _)) if at == index) {
                self.close_menu(cx);
            }
            return;
        }
        let Some((cheat, now)) = self.current(index, cx) else { return };
        let option = (cheat.kind == Kind::Selection).then(|| Fields::Options { picked: [cheat.args.option_index(now), None], open: None });
        let owner = self.owner(cx);
        let adding = takes_value_keys(cheat.kind).then(|| cx.new(|cx| Adding::new(owner, index, option, now, window, cx)));
        self.menu = Some(Menu::Keys(index, adding));
        self.hotkeys.update(cx, |hotkeys, cx| hotkeys.cancel(cx));
        cx.notify();
    }

    fn keys(&self, index: usize, cx: &App) -> Option<Div> {
        let Some(Menu::Keys(at, adding)) = &self.menu else { return None };
        let (printed, sheet) = (self.printed.as_ref().filter(|_| index == *at)?, self.sheet(cx)?);
        let tk = tokens(cx);
        let (row, cheat) = (printed.rows.get(index)?, &sheet.cheats()[index]);
        let line = |said: AnyElement, cap: Div| h_flex().gap(tk.u(2.)).child(div().flex_1().min_w_0().child(said)).child(cap);
        let lines = slots(printed, sheet, index, cx).map(|(at, n, said)| {
            let cap = slot(&self.hotkeys, sheet, (at, n), &printed.rows[at].keys[n], cx);
            line(text(Text::Name, said, cx).into_any_element(), cap)
        });
        let values = adding.as_ref().map(|draft| {
            let keys = sheet.value_keys[index].iter().zip(&row.values);
            let rows = keys.map(|(value, (said, label))| {
                let target = Target::Value { trainer: sheet.trainer.clone(), cheat: cheat.id.clone(), id: value.id };
                let (hotkeys, removed) = (self.hotkeys.clone(), target.clone());
                let remove =
                    icon_button(("remove", value.id), t(cx, key::HOTKEYS_REMOVE), icon(Icon::Trash.path(), 12., tk.color.text_3), 22., cx)
                        .on_press(move |_, _, cx| hotkeys.update(cx, |hotkeys, cx| hotkeys.remove_value_key(&removed, cx)));
                let name = clipped(("value-key", value.id), Text::Name, said.clone()).min_w_0();
                line(name.into_any_element(), value_cap(&self.hotkeys, target, value, label, cx)).child(remove)
            });
            v_flex()
                .gap(tk.u(2.))
                .child(rule(cx))
                .children(rows)
                .when(!row.values.is_empty(), |body| body.child(rule(cx)))
                .child(Adding::editor(draft, cheat, row, cx))
        });
        Some(v_flex().gap(tk.u(2.)).children(lines).children(values))
    }
}

/// The key slots of the row, its own, then its actions': the cheat's index, the slot and what a press does.
fn slots<'a>(printed: &'a Printed, sheet: &'a Sheet, index: usize, cx: &'a App) -> impl Iterator<Item = (usize, usize, SharedString)> + 'a {
    let own = move |n: usize| match (sheet.cheats()[index].kind, n) {
        (Kind::Toggle, _) => key::CHEATS_TOGGLE,
        (Kind::Button, _) => key::CHEATS_EXECUTE,
        (Kind::Selection, 0) => key::PREVIOUS,
        (Kind::Selection, _) => key::NEXT,
        (_, 0) => key::DECREASE,
        _ => key::INCREASE,
    };
    let count = |at: usize| 0..sheet.hotkeys[at].len().min(printed.rows[at].keys.len());
    let actions = sheet.actions(index).flat_map(move |at| count(at).map(move |n| (at, n, printed.rows[at].action_label())));
    count(index).map(move |n| (index, n, t(cx, own(n)))).chain(actions)
}

pub(in crate::cheats) struct Adding {
    owner: crate::cheats::owner::Owner,
    index: usize,
    toggle: bool,
    fields: Fields,
}

enum Fields {
    Numbers([(Entity<InputState>, Subscription); 2]),
    Options { picked: [Option<usize>; 2], open: Option<usize> },
}

impl Adding {
    fn new(
        owner: crate::cheats::owner::Owner,
        index: usize,
        option: Option<Fields>,
        now: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let fields = option.unwrap_or_else(|| {
            Fields::Numbers(std::array::from_fn(|at| {
                let input = cx.new(|cx| {
                    let input = number_input(window, cx);
                    if at == 0 { input.default_value(now.to_string()) } else { input.placeholder(t(cx, key::HOTKEYS_SECOND_VALUE)) }
                });
                let typed = cx.subscribe_in(&input, window, move |draft, _, event: &InputEvent, window, cx| match event {
                    InputEvent::Change => cx.notify(),
                    InputEvent::PressEnter { .. } if at == 0 || draft.toggle => draft.submit(window, cx),
                    _ => {}
                });
                (input, typed)
            }))
        });
        Self { owner, index, toggle: false, fields }
    }

    fn values(&self, cx: &App) -> Option<(f64, Option<f64>)> {
        let value = |at: usize| match &self.fields {
            Fields::Numbers(fields) => fields[at].0.read(cx).value().trim().parse().ok(),
            Fields::Options { picked, .. } => {
                let list = self.owner.current(cx)?;
                list.read(cx).sheet(cx)?.cheats().get(self.index)?.args.option_value(picked[at]?)
            }
        };
        Some((value(0)?, if self.toggle { Some(value(1)?) } else { None }))
    }

    fn submit(&self, window: &Window, cx: &mut App) {
        let (Some((first, second)), Some(list)) = (self.values(cx), self.owner.current(cx)) else { return };
        let (Some(game), hotkeys) = (list.read(cx).selected(cx), list.read(cx).hotkeys.clone()) else { return };
        hotkeys.update(cx, |keys, cx| keys.add_value_key(&game, self.index, first, second, window, cx));
    }

    fn editor(draft: &Entity<Self>, cheat: &Cheat, row: &Row, cx: &App) -> Div {
        let (state, toggle, add) = (draft.read(cx), draft.downgrade(), draft.downgrade());
        let gap = tokens(cx).u(2.);
        let valid = state.values(cx).and_then(|(a, b)| settle_key(cheat, a, b)).is_some();
        let check = checkbox("toggle-values", t(cx, key::CHEATS_TOGGLE), state.toggle, cx).labelled().on_press(move |_, _, cx| {
            _ = toggle.update(cx, |state, cx| {
                state.toggle = !state.toggle;
                cx.notify();
            });
        });
        let check = h_flex().h(px(tokens(cx).character.controls[Size::Md as usize].height)).child(check);
        let add =
            button_with_icon("add-value", t(cx, key::HOTKEYS_ADD_VALUE), Icon::Plus.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press_unless(!valid, move |_, window, cx| _ = add.update(cx, |state, cx| state.submit(window, cx)));
        let fields = v_flex()
            .flex_1()
            .min_w_0()
            .gap(gap)
            .child(Self::field(draft, 0, row, cx))
            .when(state.toggle, |fields| fields.child(Self::field(draft, 1, row, cx)));
        v_flex().gap(gap).child(h_flex().items_start().gap(gap).child(fields).child(check)).child(add)
    }

    fn field(draft: &Entity<Self>, at: usize, row: &Row, cx: &App) -> AnyElement {
        let name = t(cx, if at == 0 { key::CHEATS_VALUE } else { key::HOTKEYS_SECOND_VALUE });
        let (picked, open) = match &draft.read(cx).fields {
            Fields::Numbers(fields) => return text_field(&fields[at].0, name).w_full().into_any_element(),
            Fields::Options { picked, open, .. } => (picked[at], *open == Some(at)),
        };
        let edit = draft.downgrade();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            _ = edit.update(cx, |state, cx| {
                let Fields::Options { picked, open, .. } = &mut state.fields else { return };
                match event {
                    MenuEvent::Open(true) if at == 0 || state.toggle => *open = Some(at),
                    MenuEvent::Open(false) if *open == Some(at) => *open = None,
                    MenuEvent::Pick(option) if *open == Some(at) => {
                        picked[at] = Some(option);
                        *open = None;
                    }
                    _ => return,
                }
                cx.notify();
            });
        };
        let face = |label| select_face(("key-option", at), if picked.is_some() { label } else { name.clone() }, cx).w_full();
        Dropdown::windowed(face, name.clone(), row.options.clone(), picked, px(288.), on_event).open(open).into_any_element()
    }
}
