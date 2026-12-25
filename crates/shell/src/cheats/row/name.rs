//! A row's name and what stands beside it: the fold, what there is to say of the cheat, its pin, marks and freeze.

use client::trainer::Sheet;
use gpui_kit::{AnyElement, App, ClickEvent, Context, Div, Hsla, IntoElement, SharedString, component::h_flex, div, prelude::*, px};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, WithTip, badge, clipped, icon, icon_button, indent, pressable, tip},
};

use super::{Draw, GROUP, Standing, trail};
use crate::{
    cheats::CheatList,
    ui::{
        assets::Icon,
        key,
        text::{t, tf, why},
    },
};

impl CheatList {
    pub(super) fn name_line(&self, draw: &Draw, index: usize, state: Standing, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (row, sheet) = (&draw.printed.rows[index], draw.sheet);
        let ink = if state.live || sheet.branch(index).is_some() && !state.blocked {
            tk.color.text_1
        } else if state.blocked {
            tk.color.text_3
        } else {
            tk.color.text_2
        };
        let (mut before, mut after) = (None, None);
        if draw.trail.is_some() {
            before = Some(self.reveal(index, cx).into_any_element());
        } else if let Some(id) = sheet.branch(index) {
            let fold = Some(self.fold(index, row.name.clone(), sheet.folded.contains(id), cx).into_any_element());
            if draw.list() { after = fold } else { before = fold }
        } else if draw.printed.nested && !draw.list() {
            before = Some(div().w(indent(1, cx)).flex_none().into_any_element());
        }
        let line = h_flex()
            .relative()
            .min_w_0()
            .gap(tk.u(1.))
            .children(before)
            .child(self.name(index, row.name.clone(), ink, cx))
            .children(after)
            .children(self.remarks(draw, index, cx))
            .children(trail(draw, index, false, cx))
            .child(div().flex_1())
            .children((sheet.pinnable(index) && !draw.editing).then(|| self.pin(sheet, index, cx)));
        let marks = self.marks(draw, index, cx);
        let freeze = row.freeze.filter(|&at| !draw.editing || [index, at].iter().any(|at| draw.kept.contains_key(at)));
        if marks.is_none() && freeze.is_none() {
            return line;
        }
        // Outside the line, at whose end the pin comes in.
        let after = h_flex().min_w_0().gap(tk.u(1.)).child(line.flex_1()).children(marks);
        after.children(freeze.map(|at| self.freeze(draw, at, cx)))
    }

    fn name(&self, index: usize, name: SharedString, ink: Hsla, cx: &Context<Self>) -> impl IntoElement {
        let title = clipped(("name", index), Text::Name, name.clone()).min_w_0().text_color(ink);
        pressable(("pick", index), name, Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .px_0()
            .min_w_0()
            .flex_initial()
            .justify_start()
            .no_hover()
            .child(title)
            .on_press(self.action(cx, move |list, event: &ClickEvent, window, cx| list.press_name(index, event.modifiers(), window, cx)))
    }

    /// Leads from a searched row to its place in the outline.
    fn reveal(&self, index: usize, cx: &Context<Self>) -> impl IntoElement {
        let glyph = icon(Icon::ChevronRight.path(), 14., tokens(cx).color.text_3);
        icon_button(("reveal", index), t(cx, key::CHEATS_REVEAL), glyph, 20., cx)
            .on_press(self.action(cx, move |list, _, window, cx| list.show_row(index, window, cx)))
            .tipped()
    }

    fn fold(&self, index: usize, name: SharedString, folded: bool, cx: &Context<Self>) -> impl IntoElement {
        let glyph = if folded { Icon::ChevronRight } else { Icon::ChevronDown };
        icon_button(("branch", index), name, icon(glyph.path(), 14., tokens(cx).color.text_2), indent(1, cx).into(), cx)
            .aria_expanded(!folded)
            .on_press(self.action(cx, move |list, _, window, cx| list.pick_row(index, window, cx)))
    }

    /// What there is to say of the cheat. Never shrunk, so the name is cut before it.
    fn remarks(&self, draw: &Draw, index: usize, cx: &Context<Self>) -> Vec<AnyElement> {
        let tk = tokens(cx);
        let (row, sheet) = (&draw.printed.rows[index], draw.sheet);
        let mut remarks = Vec::new();
        let refused = self.refusal(draw, index, cx);
        let note = if refused.is_some() { tk.color.warning.ink } else { tk.color.text_3 };
        if let Some(why) = refused {
            let badge = badge(t(cx, key::CHEATS_NOT_APPLIED), Role::Warning).small();
            remarks.push(div().id(("refused", index)).flex_none().child(badge).tip(tip(why)).into_any_element());
        }
        if !sheet.unsupported(index)
            && !draw.editing
            && sheet.waits(index)
            && let Some(parent) = sheet.parent(index)
        {
            let said = tf(cx, key::CHEATS_WAITS, &[("name", Arg::Str(&draw.printed.rows[parent].name))]);
            let lock = icon_button(("lock", index), said, icon(Icon::Lock.path(), 13., tk.color.text_3), 18., cx)
                .on_press(self.action(cx, move |list, _, window, cx| list.show_row(parent, window, cx)))
                .tipped();
            remarks.push(lock.into_any_element());
        }
        let (unsaved, unsaved_ink) = match draw.never_saved {
            true => (Some(t(cx, key::CHEATS_NEVER_SAVED)), tk.color.accent.ink),
            false => ((draw.saves && sheet.unsaved(index)).then(|| t(cx, key::CHEATS_UNSAVED)), tk.color.text_3),
        };
        for (id, said, glyph, ink) in [
            ("note", &row.tip, Icon::Info, note),
            ("reason", &row.unsupported, Icon::Info, tk.color.warning.ink),
            ("unsaved", &unsaved, Icon::SaveOff, unsaved_ink),
        ] {
            if let Some(said) = said {
                let mark = div().id((id, index)).flex_none().child(icon(glyph.path(), 13., ink)).tip(tip(said.clone()));
                remarks.push(mark.into_any_element());
            }
        }
        remarks
    }

    /// Why the last write of the cheat, or of an action beside it, was not applied.
    fn refusal(&self, draw: &Draw, index: usize, cx: &App) -> Option<SharedString> {
        let runs = self.runs.read(cx);
        let refused = draw.live.then(|| draw.sheet.on_row(index).find_map(|at| runs.refusal(&draw.printed.game, at, cx)))??;
        Some(why(cx, refused))
    }

    /// Pins the row, or takes the pin back; shown on hover or focus until pinned.
    fn pin(&self, sheet: &Sheet, index: usize, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let pinned = sheet.pinned.contains(&index);
        let label = t(cx, if pinned { key::CHEATS_UNPIN } else { key::CHEATS_PIN });
        let ink = if pinned { tk.color.accent.ink } else { tk.color.text_3 };
        icon_button(("pin", index), label, icon(Icon::Pin.path(), 13., ink), 22., cx)
            .when(!pinned, |pin| {
                pin.absolute().right_0().opacity(0.).group_hover(GROUP, |s| s.relative().opacity(1.)).focus(|s| s.relative().opacity(1.))
            })
            .on_press(self.action(cx, move |list, _, _, cx| {
                list.to_trainer(cx, |trainers, game, cx| trainers.toggle_pins(game, &[index], cx));
            }))
            .tipped()
    }

    /// The freeze of a value, cheat `at`: a toggle drawn as a snowflake at the end of the value's line.
    fn freeze(&self, draw: &Draw, at: usize, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let active = draw.on(at);
        let label = draw.printed.rows[at].action_label();
        let (variant, ink) = if active { (Variant::Soft, tk.color.info.ink) } else { (Variant::Ghost, tk.color.text_2) };
        pressable(("freeze", at), label, variant, Role::Info, Size::Sm, cx)
            .px_0()
            .w(px(tk.character.controls[Size::Sm as usize].height))
            .aria_toggled(active.into())
            .child(icon(Icon::Snowflake.path(), 15., ink))
            .on_press_unless(
                !draw.editing && (!draw.live || draw.sheet.waits(at)),
                self.action(cx, move |list, _, _, cx| list.flip(at, cx)),
            )
            .tipped()
    }
}
