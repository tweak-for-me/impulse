//! A primary mod and its hosted actions share one row and one hotkeys trigger.

use std::collections::HashMap;

use client::{profile::ModLayout, trainer::Sheet};
use gpui_kit::{
    ClickEvent, Context, Div, Hsla, IntoElement, MouseButton, MouseDownEvent, SharedString, Stateful,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Rows, Size, Variant, WithTip, anchor, badge, checkbox, clipped, icon, icon_button, indent, pressable, text, tip},
};

use super::{CheatList, Printed, collections::marks::own_press, controls::column, printed::Bindings, view::View};
use crate::{
    run::Readout,
    ui::{
        anchor,
        assets::Icon,
        key,
        text::{t, tf, why},
    },
};

pub(super) struct Draw<'a> {
    pub sheet: &'a Sheet,
    pub printed: &'a Printed,
    pub live: bool,
    pub caps: bool,
    pub first_cap: bool,
    /// The Save switch is on.
    pub saves: bool,
    /// Save passes over the row by the user's choice.
    pub never_saved: bool,
    /// Values shown in place of the game's (`Shown::kept`).
    pub kept: &'a HashMap<usize, f64>,
    /// The collections of a row (`Shown::members`).
    pub members: &'a HashMap<usize, Vec<u32>>,
    /// On the Saved tab.
    pub leaves: bool,
    /// Its collection is edited: a member's value is set, not the game's.
    pub editing: bool,
    pub game: Option<&'a Readout>,
    pub view: View,
    pub trail: Option<SharedString>,
}

impl Draw<'_> {
    pub fn list(&self) -> bool {
        self.view.layout == ModLayout::List
    }
    pub fn size(&self) -> Size {
        self.view.size()
    }

    /// The kept value, else the game's own report or the sheet's.
    pub fn value(&self, index: usize) -> f64 {
        let kept = self.kept.get(&index).copied();
        kept.unwrap_or_else(|| self.sheet.current(index, self.game.and_then(|game| game.value(index))))
    }

    pub fn on(&self, index: usize) -> bool {
        (self.live || self.kept.contains_key(&index)) && self.value(index) != 0.
    }
}

const GROUP: &str = "mod-row";

impl CheatList {
    pub(super) fn cheat_row(
        &self,
        draw: &Draw,
        index: usize,
        level: usize,
        number: Option<SharedString>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let tk = tokens(cx);
        let (sheet, printed, view) = (draw.sheet, draw.printed, draw.view);
        let row = &printed.rows[index];
        let live = draw.live && sheet.lit(index);
        let unsupported = sheet.unsupported(index);
        let member = draw.editing && self.edited(cx).is_some_and(|collection| sheet.has_row(index, collection));
        let blocked = unsupported || if draw.editing { !member } else { sheet.waits(index) };
        let settable = draw.live && !blocked;
        let ink = if live || sheet.branch(index).is_some() && !blocked {
            tk.color.text_1
        } else if blocked {
            tk.color.text_3
        } else {
            tk.color.text_2
        };
        let selected = self.is_picked(index);
        let runs = self.runs.read(cx);
        let refused = draw
            .live
            .then(|| std::iter::once(index).chain(sheet.actions(index)).find_map(|i| runs.refusal(&printed.game, i, cx)))
            .flatten();
        let mut name = v_flex().flex_1().min_w_0().child(self.name_line(draw, index, ink, refused.map(|failure| why(cx, failure)), cx));
        if let Some(trail) = &draw.trail
            && view.narrow_depth.is_some()
        {
            name = name.child(clipped(("trail", index), Text::Hint, trail.clone()).min_w_0().text_color(tk.color.text_3));
        }
        let report = if draw.editing { None } else { self.report(draw, index, cx) };
        let actions = if unsupported || draw.editing { None } else { self.actions_button(draw, index, cx) };
        let depth = if draw.trail.is_some() { 0 } else { view.indent(level + usize::from(!draw.list())) };
        let face = h_flex()
            .id(("cheat", index))
            .group(GROUP)
            .relative()
            .flex_none()
            .min_h(px(view.pitch(cx)))
            .px(px(view.inset()))
            .on_mouse_down(
                MouseButton::Left,
                self.action(cx, move |list, event: &MouseDownEvent, window, cx| {
                    // A control under the pointer took the press, and the focus with it.
                    if !window.default_prevented() {
                        window.prevent_default();
                        list.press_row(index, event.modifiers, window, cx);
                    }
                }),
            )
            .when(self.cursor() == Some(index), |face| face.track_focus(&self.tree_focus))
            .map(|face| {
                if selected {
                    face.bg(tk.color.selected).when(!draw.list(), |face| {
                        face.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(tk.color.accent.ink))
                    })
                } else if live {
                    face.bg(tk.color.accent.soft)
                } else {
                    face.when(draw.list(), |face| face.hover(move |s| s.bg(tk.color.hover)))
                }
            })
            .when(draw.list(), |face| {
                let square = div()
                    .size(px(7.))
                    .flex_none()
                    .border_1()
                    .border_color(tk.color.stroke_2)
                    .when(live, |mark| mark.bg(tk.color.accent.base).border_color(tk.color.accent.base));
                face.pl(px(view.inset()) + indent(depth, cx)).when(!draw.editing, |face| face.child(square.mr(tk.u(2.))))
            })
            .when(draw.editing && !unsupported, |face| {
                let check = checkbox(("member", index), row.name.clone(), member, cx)
                    .on_press(self.action(cx, move |list, _, _, cx| list.toggle_member(index, cx)));
                face.child(own_press(div().flex_none().mr(tk.u(2.)).child(check)))
            })
            .when_some(number, |face, number| {
                let ink = if live { tk.color.accent.ink } else { tk.color.text_3 };
                face.child(text(Text::Meta, number, cx).w(view.gutter(cx)).flex_none().text_color(ink))
            })
            .when(!draw.list(), |face| {
                // Too narrow to move in as far as it is nested: the last line takes the empty place of a chevron.
                let squeezed = draw.trail.is_none() && printed.nested && sheet.branch(index).is_none() && level >= depth;
                let last = Rows::guides(usize::from(squeezed), cx).map(|line| line.mr(-indent(1, cx)));
                face.children(Rows::guides(depth, cx)).children(last)
            });
        let mut body = h_flex().flex_1().min_w_0().gap(px(view.gap())).map(|body| {
            // A table keeps one line: its badge clips the name instead.
            if view.narrow_depth.is_some() && draw.list() { body.child(name.children(report)) } else { body.child(name).children(report) }
        });
        body = body.children(actions);
        if draw.caps && row.bindings != Bindings::None {
            let trigger = self.keys_button(draw, index, cx);
            let trigger = if draw.first_cap { anchor(anchor::CAP, trigger).into_any_element() } else { trigger };
            body = body.child(h_flex().min_w_0().max_w(px(view.key_width())).justify_end().child(trigger));
        }
        let value = h_flex().min_w(px(column(printed, tk, draw.size()))).flex_none().justify_end();
        face.child(body.child(if unsupported {
            value.child(badge(t(cx, key::CHEATS_UNSUPPORTED), Role::Neutral).small().outline(None))
        } else if draw.editing {
            own_press(value).children(member.then(|| self.member_value(draw, index, cx)))
        } else if draw.leaves {
            value.child(self.saved_value(draw, index, cx))
        } else {
            value.child(self.control(draw, index, settable, cx))
        }))
    }

    /// `refused`: why its last write was not applied, said in its badge's tip.
    fn name_line(&self, draw: &Draw, index: usize, color: Hsla, refused: Option<SharedString>, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (row, sheet) = (&draw.printed.rows[index], draw.sheet);
        let mut line = h_flex().relative().min_w_0().gap(tk.u(1.));
        let step = indent(1, cx);
        let mut after = None;
        if draw.trail.is_some() {
            line = line.child(
                icon_button(("reveal", index), t(cx, key::CHEATS_REVEAL), icon(Icon::ChevronRight.path(), 14., tk.color.text_3), 20., cx)
                    .on_press(self.action(cx, move |list, _, window, cx| list.show_row(index, window, cx)))
                    .tipped(),
            );
        } else if let Some(id) = sheet.branch(index) {
            let glyph = if sheet.folded.contains(id) { Icon::ChevronRight } else { Icon::ChevronDown };
            let branch = icon_button(("branch", index), row.name.clone(), icon(glyph.path(), 14., tk.color.text_2), step.into(), cx)
                .aria_expanded(!sheet.folded.contains(id))
                .on_press(self.action(cx, move |list, _, window, cx| list.pick_row(index, window, cx)));
            if draw.list() {
                after = Some(branch);
            } else {
                line = line.child(branch);
            }
        } else if draw.printed.nested && !draw.list() {
            line = line.child(div().w(step).flex_none());
        }
        let title = clipped(("name", index), Text::Name, row.name.clone()).min_w_0().text_color(color);
        let name = pressable(("pick", index), row.name.clone(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .px_0()
            .min_w_0()
            .flex_initial()
            .justify_start()
            .no_hover()
            .child(title)
            .on_press(self.action(cx, move |list, event: &ClickEvent, window, cx| list.press_name(index, event.modifiers(), window, cx)));
        line = line.child(name).children(after);
        // Beside the name and never shrunk, so the name is cut before it.
        let note = if refused.is_some() { tk.color.warning.ink } else { tk.color.text_3 };
        if let Some(why) = refused {
            let badge = badge(t(cx, key::CHEATS_NOT_APPLIED), Role::Warning).small();
            line = line.child(div().id(("refused", index)).flex_none().child(badge).tip(tip(why)));
        }
        if !sheet.unsupported(index)
            && !draw.editing
            && sheet.waits(index)
            && let Some(parent) = sheet.parent(index)
        {
            let said = tf(cx, key::CHEATS_WAITS, &[("name", Arg::Str(&draw.printed.rows[parent].name))]);
            line = line.child(
                icon_button(("lock", index), said, icon(Icon::Lock.path(), 13., tk.color.text_3), 18., cx)
                    .on_press(self.action(cx, move |list, _, window, cx| list.show_row(parent, window, cx)))
                    .tipped(),
            );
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
                line = line.child(div().id((id, index)).flex_none().child(icon(glyph.path(), 13., ink)).tip(tip(said.clone())));
            }
        }
        if let Some(trail) = &draw.trail
            && draw.view.narrow_depth.is_none()
        {
            line = line.child(clipped(("trail", index), Text::Hint, trail.clone()).min_w_0().text_color(tk.color.text_3));
        }
        line = line.child(div().flex_1());
        if sheet.pinnable(index) && !draw.editing {
            line = line.child(self.pin(sheet, index, cx));
        }
        let marks = self.marks(draw, index, cx);
        let freeze = row.freeze.filter(|&at| !draw.editing || [index, at].iter().any(|at| draw.kept.contains_key(at)));
        if marks.is_none() && freeze.is_none() {
            return line;
        }
        // Outside the line, at whose end the pin comes in.
        let after = h_flex().min_w_0().gap(tk.u(1.)).child(line.flex_1()).children(marks);
        after.children(freeze.map(|at| self.freeze(draw, at, cx)))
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
