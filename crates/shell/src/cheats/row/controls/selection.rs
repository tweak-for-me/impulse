//! A list with an action keeps the choice until the next pick, even after applying it.

use std::collections::HashMap;

use gpui_kit::{AnyElement, App, Context, IntoElement, Window, base::Align, component::h_flex, prelude::*, px};
use model::{Apply, Args};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Dropdown, MenuEvent, Press, Size, Variant, clipped, pressable},
};

use super::{CheatList, Draw, Widths, gap, height};
use crate::{
    cheats::Menu,
    ui::{key, select::select_face, text::t},
};

impl CheatList {
    pub(super) fn selection(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> AnyElement {
        let (printed, size, tk) = (draw.printed, draw.size(), tokens(cx));
        let (row, cheat) = (&printed.rows[index], &draw.sheet.cheats()[index]);
        let (action, staged) = (cheat.args.button, printed.picks.get(&index).copied());
        let current = staged.unwrap_or_else(|| {
            if action.is_some() && cheat.args.once {
                return row.options.len();
            }
            cheat.args.option_index(draw.value(index)).unwrap_or(row.options.len())
        });
        let owner = self.owner(cx);
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            owner.update(cx, |list, cx| {
                list.menu = matches!(event, MenuEvent::Open(true)).then_some(Menu::Cheat(index));
                if let MenuEvent::Pick(option) = event
                    && running
                {
                    list.choose(index, current, Some(option), cx);
                }
                cx.notify();
            });
        };
        let widths = Widths::of(draw.list());
        let height = px(height(tk, size));
        let face = |label| {
            let label = if current >= row.options.len() { t(cx, key::CHEATS_CHOOSE) } else { label };
            select_face(("select", index), label, cx).w(px(widths.select)).h(height).when(size != Size::Md, |face| face.px(tk.u(1.5)))
        };
        let menu = Dropdown::windowed(face, row.name.clone(), row.options.clone(), current, px(260.), on_event)
            .align(Align::End)
            .open(self.menu == Some(Menu::Cheat(index)))
            .disabled(!running || row.options.is_empty());
        let Some(action) = action else { return menu.into_any_element() };
        let caption = match action {
            Apply::Add => key::CHEATS_ADD,
            Apply::Set => key::CHEATS_APPLY,
        };
        let label = t(cx, caption);
        let ready = running && staged.is_some();
        let apply =
            pressable(("apply", index), label.clone(), Variant::Outline, if ready { Role::Accent } else { Role::Neutral }, size, cx)
                .w(px(widths.apply))
                .h(height)
                .px(tk.u(1.))
                .child(clipped(("apply-label", index), Text::Label, label).min_w_0())
                .on_press_unless(!ready, self.action(cx, move |list, _, _, cx| list.choose(index, current, None, cx)));
        h_flex().gap(gap(tk, size)).child(menu).child(apply).into_any_element()
    }

    fn choose(&mut self, index: usize, current: usize, pick: Option<usize>, cx: &mut Context<Self>) {
        let Some(sheet) = self.sheet(cx) else { return };
        let value = self.edited(cx).map_or(sheet.values[index], |collection| sheet.member_value(index, collection));
        let Some(printed) = &mut self.printed else { return };
        let args = &sheet.cheats()[index].args;
        if let Some(option) = choice(&mut printed.picks, index, args, current, value, pick)
            && let Some(value) = args.option_value(option)
        {
            self.set_value(index, value, cx);
        }
    }
}

/// `None` is an explicit press, never a dropdown dismissal.
fn choice(picks: &mut HashMap<usize, usize>, index: usize, args: &Args, shown: usize, value: f64, pick: Option<usize>) -> Option<usize> {
    let option = pick.or_else(|| picks.get(&index).copied())?;
    if option >= args.options.len() {
        return None;
    }
    if args.button.is_some() {
        if pick.is_some() {
            picks.insert(index, option);
            return None;
        }
        return Some(option);
    }
    // The displayed game report can differ from the sheet.
    pick.filter(|&at| at != shown || args.option_value(at) != Some(value) || args.once)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_only_stages_and_each_apply_sends_the_same_index_even_zero() {
        let args = Args { options: vec!["A".into(), "B".into()], button: Some(Apply::Set), ..Args::default() };
        let mut picks = HashMap::new();
        let mut act = |row, pick| choice(&mut picks, row, &args, 0, 0., pick);
        assert_eq!(act(1, None), None);
        assert_eq!(act(1, Some(0)), None);
        assert_eq!(act(1, None), Some(0));
        assert_eq!(act(1, None), Some(0));
        assert_eq!(act(2, None), None);
        assert_eq!(act(1, Some(1)), None);
        assert_eq!(act(1, Some(2)), None);
        assert_eq!(act(1, None), Some(1));
    }

    #[test]
    fn ordinary_picks_follow_the_game_and_one_time_writes_can_repeat() {
        let mut args = Args { options: vec!["A".into(), "B".into()], ..Args::default() };
        let mut picks = HashMap::new();
        assert_eq!(choice(&mut picks, 1, &args, 0, 0., Some(0)), None);
        assert_eq!(choice(&mut picks, 1, &args, 1, 0., Some(0)), Some(0));
        assert_eq!(choice(&mut picks, 1, &args, 0, 0., Some(1)), Some(1));
        args.once = true;
        assert_eq!(choice(&mut picks, 1, &args, 0, 0., Some(0)), Some(0));
        assert!(picks.is_empty());
    }
}
