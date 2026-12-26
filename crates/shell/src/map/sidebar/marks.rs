//! The sidebar's ungrouped pins, under My map or their pack.

use std::rc::Rc;

use client::map::state::{UserPin, View};
use gpui_kit::{AnyElement, App, Context, ElementId, IntoElement, MouseButton, SharedString, component::v_flex, div, hash, prelude::*, px};
use i18n::Arg;
use tweak_ui::{
    Text, tokens,
    widgets::{ListBox, Press, checkbox, clipped, hint, list_option},
};

use super::{
    ICON, Results, Sidebar,
    menu::MenuTarget,
    parts::{count_note, section},
};
use crate::{
    map::{
        board::{Board, Place},
        markers::legible,
    },
    ui::{
        key,
        text::{t, tf},
    },
};

type Ids = Rc<[Rc<str>]>;

impl Sidebar {
    pub(super) fn marks_section(&self, board: &Board, sections: &Results, cx: &Context<Self>) -> Vec<AnyElement> {
        let tk = tokens(cx);
        let loose = &sections.mine;
        let (count, shown) = (loose.len(), board.saved.view().pins_shown());
        if count == 0 && !self.manage {
            return Vec::new();
        }
        let toggle = checkbox("marks-check", t(cx, key::MAP_MY_PINS), shown, cx).on_press(cx.listener(|sidebar, _, _, cx| {
            sidebar.board.update(cx, |board, cx| board.filter(View::toggle_pins, cx));
        }));
        let header = section(
            "map-marks",
            self.marks_open,
            None,
            t(cx, key::MAP_MY_PINS),
            count_note(count.to_string(), cx),
            Some(toggle),
            cx.listener(|sidebar, _, _, cx| {
                sidebar.marks_open ^= true;
                cx.notify();
            }),
            cx,
        );
        let mut rows = vec![header.into_any_element()];
        if !self.marks_open {
            return rows;
        }
        if count == 0 {
            let empty = hint(t(cx, key::MAP_NO_PINS), cx).px(tk.u(8.)).pb(tk.u(2.));
            rows.push(empty.into_any_element());
            return rows;
        }
        rows.push(self.pins_list(("map-marks-list", t(cx, key::MAP_MY_PINS)), loose, shown, sections.selected(board, loose), cx));
        rows
    }

    pub(super) fn pins_list(
        &self,
        (id, label): (impl Into<ElementId>, SharedString),
        pins: &Ids,
        shown: bool,
        current: Option<usize>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let (keys, pins) = (pins.clone(), pins.clone());
        ListBox::windowed(
            v_flex().id(id),
            label,
            current,
            pins.len(),
            |i| px(28. * i as f32),
            move |i, _| hash(&keys[i]).into(),
            cx.processor(move |sidebar, index: usize, window, cx| {
                let board = sidebar.board.read(cx);
                let id = pins[index].clone();
                let Some(mark) = board.saved.pin(&id) else { return div().id("gone") };
                let tk = tokens(cx);
                let label = title(index, mark, cx);
                let color = legible(board.layers.color_of(mark), cx);
                let glyph = sidebar.images.glyph(board.icon(board.layers.face_of(mark), cx), color, ICON, window, cx);
                list_option("map-mark", label.clone(), current == Some(index), cx)
                    .on_mouse_down(MouseButton::Right, Self::on_right(MenuTarget::Place(Place::Mine(id.clone())), cx))
                    .pl(tk.u(8.))
                    .pr(tk.u(3.5))
                    .gap(tk.u(2.5))
                    .child(glyph)
                    .child(clipped("map-mark-name", Text::Name, label).flex_1().min_w_0().text_color(if shown {
                        tk.color.text_2
                    } else {
                        tk.color.text_4
                    }))
                    .on_activate(
                        cx.listener(move |sidebar, _, _, cx| sidebar.board.update(cx, |board, cx| board.select_mark(id.clone(), true, cx))),
                    )
            }),
        )
        .into_any_element()
    }
}

/// An unnamed mark goes by its place in the list.
fn title(index: usize, mark: &UserPin, cx: &App) -> SharedString {
    if mark.name.trim().is_empty() {
        let number = (index + 1).to_string();
        tf(cx, key::MAP_PIN_NAME, &[("number", Arg::Str(&number)), ("count", Arg::Num((index + 1) as f64))])
    } else {
        mark.name.clone().into()
    }
}
