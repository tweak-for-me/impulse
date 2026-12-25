//! The saved bar over the rows, the game's save switch and the reset, and a row's value on the Saved tab.

use client::library::GameId;
use gpui_kit::{AnyElement, Context, IntoElement, component::h_flex, div, prelude::*};
use model::Kind;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, WithTip, button, clipped, icon, icon_button, separator, switch, text, tip},
};

use crate::{
    cheats::{CheatList, printed::worded, row::Draw},
    ui::{assets::Icon, key, text::t},
};

impl CheatList {
    fn reset_mods(&mut self, cx: &mut Context<Self>) {
        let Some(game) = self.selected(cx) else { return };
        self.runs.update(cx, |runs, cx| runs.reset(&game, cx));
    }

    pub(in crate::cheats) fn saved_bar(&self, game: &GameId, shown: &crate::cheats::shown::Shown, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let profile = self.trainers.read(cx).trainer_profile(game);
        let (save, running) = (profile.save_mods, shown.running);
        let resettable = if running { shown.can_reset } else { !profile.values.is_empty() };
        let ink = if save { tk.color.text_3 } else { tk.color.text_4 };
        let save_tip = t(cx, key::CHEATS_SAVE_TIP);
        h_flex()
            .flex_none()
            .gap(tk.u(2.5))
            .child(separator(cx).h(tk.u(4.)).mx_0())
            .when(shown.can_save, |bar| {
                bar.child(
                    h_flex().gap(tk.u(2.)).child(text(Text::Meta, t(cx, key::CHEATS_SAVE), cx).text_color(ink)).child(
                        switch("save-mods", t(cx, key::CHEATS_SAVE), save, cx)
                            .on_press(self.action(cx, move |list, _, _, cx| {
                                list.to_trainer(cx, |trainers, game, cx| trainers.set_save_mods(game, !save, cx));
                            }))
                            .tip(tip(save_tip)),
                    ),
                )
            })
            .child(
                // Live, every mod, filtered or not; idle, the saved ones.
                button(
                    "reset-mods",
                    t(cx, if running { key::CHEATS_RESET_ALL } else { key::CHEATS_CLEAR_SAVED }),
                    Variant::Outline,
                    Role::Neutral,
                    Size::Sm,
                    cx,
                )
                .on_press_unless(!resettable, self.action(cx, |list, _, _, cx| list.reset_mods(cx))),
            )
    }

    /// A member's value while its collection is edited: a switch is on by being one, an action is only shown.
    pub(in crate::cheats) fn member_value(&self, draw: &Draw, index: usize, cx: &Context<Self>) -> AnyElement {
        let said = match draw.sheet.cheats()[index].kind {
            _ if !draw.sheet.collects(index) => key::CHEATS_ONLY_SHOWN,
            Kind::Toggle => match draw.kept.get(&index) {
                Some(&value) if value != 0. => key::ON,
                Some(_) => key::CHEATS_ONLY_SHOWN,
                None => return div().into_any_element(),
            },
            _ => return self.control(draw, index, true, cx),
        };
        text(Text::Meta, t(cx, said), cx).text_color(tokens(cx).color.text_3).into_any_element()
    }

    /// What it comes back with, and the way out. A value whose freeze alone is saved has the way out only.
    pub(in crate::cheats) fn saved_value(&self, draw: &Draw, index: usize, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let (cheat, row) = (&draw.sheet.cheats()[index], &draw.printed.rows[index]);
        let said = draw.kept.get(&index).map(|&value| worded(cheat, value, |at| row.options[at].clone(), cx));
        let said = said.map(|said| clipped(("saved", index), Text::Name, said).min_w_0().text_color(tk.color.accent.ink));
        let leave = icon_button(("unsave", index), t(cx, key::CHEATS_UNSAVE), icon(Icon::Close.path(), 13., tk.color.text_3), 24., cx)
            .on_press(self.action(cx, move |list, _, _, cx| list.to_trainer(cx, |trainers, game, cx| trainers.unsave(game, &[index], cx))))
            .tipped();
        h_flex().min_w_0().gap(tk.u(1.5)).children(said).child(leave)
    }
}
