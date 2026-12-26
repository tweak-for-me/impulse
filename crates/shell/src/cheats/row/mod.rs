//! A primary mod and its hosted actions share one row and one hotkeys trigger.

mod actions;
mod controls;
mod keys;
mod name;

use std::collections::HashMap;

use client::{profile::ModLayout, trainer::Sheet};
use gpui_kit::{
    App, Context, Div, IntoElement, MouseButton, MouseDownEvent, SharedString, Stateful,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Rows, Size, anchor, badge, checkbox, clipped, indent, text},
};

use super::{CheatList, Printed, collections::marks::own_press, printed::Bindings, view::View};
use crate::{
    run::Readout,
    ui::{anchor, key, text::t},
};
pub(super) use controls::column;
pub(super) use keys::Adding;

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

/// How a row stands, from which come its looks and what it lets do.
#[derive(Clone, Copy)]
struct Standing {
    live: bool,
    unsupported: bool,
    /// In the collection being edited.
    member: bool,
    /// Its value is not to be set now.
    blocked: bool,
}

impl CheatList {
    pub(super) fn cheat_row(
        &self,
        draw: &Draw,
        index: usize,
        level: usize,
        number: Option<SharedString>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (row, view) = (&draw.printed.rows[index], draw.view);
        let state = self.standing(draw, index, cx);
        let name = v_flex().flex_1().min_w_0().child(self.name_line(draw, index, state, cx)).children(trail(draw, index, true, cx));
        let report = if draw.editing { None } else { self.report(draw, index, cx) };
        let actions = if state.unsupported || draw.editing { None } else { self.actions_button(draw, index, cx) };
        let keys = (draw.caps && row.bindings != Bindings::None).then(|| {
            let trigger = self.keys_button(draw, index, cx);
            let trigger = if draw.first_cap { anchor(anchor::CAP, trigger).into_any_element() } else { trigger };
            h_flex().min_w_0().max_w(px(view.key_width())).justify_end().child(trigger)
        });
        let body = h_flex()
            .flex_1()
            .min_w_0()
            .gap(px(view.gap()))
            .map(|body| {
                // A table keeps one line: its badge clips the name instead.
                if view.narrow_depth.is_some() && draw.list() {
                    body.child(name.children(report))
                } else {
                    body.child(name).children(report)
                }
            })
            .children(actions)
            .children(keys)
            .child(self.value(draw, index, state, cx));
        self.face(draw, index, level, state, number, cx).child(body)
    }

    fn standing(&self, draw: &Draw, index: usize, cx: &App) -> Standing {
        let sheet = draw.sheet;
        let unsupported = sheet.unsupported(index);
        let member = draw.editing && self.edited(cx).is_some_and(|collection| sheet.has_row(index, collection));
        let blocked = unsupported || if draw.editing { !member } else { sheet.waits(index) };
        Standing { live: draw.live && sheet.lit(index), unsupported, member, blocked }
    }

    /// The row's frame, up to its name: its ground, the guides or the mark before it, its check and its number.
    fn face(
        &self,
        draw: &Draw,
        index: usize,
        level: usize,
        Standing { live, unsupported, member, .. }: Standing,
        number: Option<SharedString>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (tk, view) = (tokens(cx), draw.view);
        let depth = if draw.trail.is_some() { 0 } else { view.indent(level + usize::from(!draw.list())) };
        h_flex()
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
                if self.is_picked(index) {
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
                let check = checkbox(("member", index), draw.printed.rows[index].name.clone(), member, cx)
                    .on_press(self.action(cx, move |list, _, _, cx| list.toggle_member(index, cx)));
                face.child(own_press(div().flex_none().mr(tk.u(2.)).child(check)))
            })
            .when_some(number, |face, number| {
                let ink = if live { tk.color.accent.ink } else { tk.color.text_3 };
                face.child(text(Text::Meta, number, cx).w(view.gutter(cx)).flex_none().text_color(ink))
            })
            .when(!draw.list(), |face| {
                // Too narrow to move in as far as it is nested: the last line takes the empty place of a chevron.
                let printed = draw.printed;
                let squeezed = draw.trail.is_none() && printed.nested && draw.sheet.branch(index).is_none() && level >= depth;
                let last = Rows::guides(usize::from(squeezed), cx).map(|line| line.mr(-indent(1, cx)));
                face.children(Rows::guides(depth, cx)).children(last)
            })
    }

    /// The row's last cell: its value and what sets it.
    fn value(&self, draw: &Draw, index: usize, state: Standing, cx: &Context<Self>) -> Div {
        let cell = h_flex().min_w(px(column(draw.printed, tokens(cx), draw.size()))).flex_none().justify_end();
        if state.unsupported {
            cell.child(badge(t(cx, key::CHEATS_UNSUPPORTED), Role::Neutral).small().outline(None))
        } else if draw.editing {
            own_press(cell).children(state.member.then(|| self.member_value(draw, index, cx)))
        } else if draw.leaves {
            cell.child(self.saved_value(draw, index, cx))
        } else {
            cell.child(self.control(draw, index, draw.live && !state.blocked, cx))
        }
    }
}

/// Where a searched row stands in the outline: under its name in a `narrow` view, else at the end of the name's line.
fn trail(draw: &Draw, index: usize, narrow: bool, cx: &App) -> Option<impl IntoElement> {
    let trail = draw.trail.clone().filter(|_| draw.view.narrow_depth.is_some() == narrow)?;
    Some(clipped(("trail", index), Text::Hint, trail).min_w_0().text_color(tokens(cx).color.text_3))
}
