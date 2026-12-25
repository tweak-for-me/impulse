//! A value's actions stay on its line: a single one as its own button, more in one menu, as its hotkeys do.

use gpui_kit::{AnyElement, App, Context, IntoElement, base::Align, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Item, Menu, Press, Size, Variant, WithTip, clipped, icon, icon_button, pressable},
};

use super::Draw;
use crate::{
    cheats::CheatList,
    ui::{assets::Icon, key, text::t},
};

/// A label wider than this is cut; its tip says it whole.
const LABEL: f32 = 96.;

impl CheatList {
    pub(super) fn actions_button(&self, draw: &Draw, index: usize, cx: &Context<Self>) -> Option<AnyElement> {
        let (sheet, printed) = (draw.sheet, draw.printed);
        let freeze = printed.rows[index].freeze;
        let actions: Vec<usize> = sheet.actions(index).filter(|&at| Some(at) != freeze).collect();
        let tk = tokens(cx);
        if let [at] = actions[..] {
            let label = printed.rows[at].action_label();
            let role = if self.is_flashed(at) { Role::Accent } else { Role::Neutral };
            let face = pressable(("action", at), label.clone(), Variant::Outline, role, Size::Sm, cx)
                .flex_none()
                .max_w(px(LABEL))
                .px(tk.u(1.5))
                .child(clipped(("action-label", at), Text::Label, label).min_w_0())
                .on_press_unless(!draw.live || sheet.waits(at), self.action(cx, move |list, _, _, cx| list.run_action(at, cx)));
            return Some(face.tipped().into_any_element());
        }
        if actions.is_empty() {
            return None;
        }
        let label = t(cx, key::CHEATS_ACTIONS);
        let flashed = actions.iter().any(|&at| self.is_flashed(at));
        let ready: Vec<_> = actions.into_iter().filter(|&at| !sheet.waits(at)).map(|at| (at, printed.rows[at].action_label())).collect();
        let (idle, owner, name) = (ready.is_empty(), self.owner(cx), label.clone());
        let trigger = move |open: bool, cx: &App| {
            let c = &tokens(cx).color;
            let ink = if open || flashed { c.accent.ink } else { c.text_3 };
            icon_button(("actions", index), name.clone(), icon(Icon::Zap.path(), 14., ink), 24., cx)
        };
        let items = move |_: &App| {
            ready.into_iter().map(move |(at, name)| owner.picks(Item::new(name), move |list, _, cx| list.run_action(at, cx)))
        };
        let menu = Menu::new(label.clone(), trigger, items).align(Align::End).width(px(200.)).disabled(!draw.live || idle);
        Some(menu.tipped().into_any_element())
    }

    fn run_action(&mut self, at: usize, cx: &mut Context<Self>) {
        self.to_run(cx, |runs, run, cx| runs.press(run, at, cx));
    }
}
