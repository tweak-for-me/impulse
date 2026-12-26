//! The sidebar's list of the map's pins hidden, by the user or a pack (its badge): a row opens its pin, whose card
//! shows it again.

use std::rc::Rc;

use gpui_kit::{AnyElement, Context, Div, IntoElement, MouseButton, Stateful, component::v_flex, div, prelude::*, px, rgb};
use model::Map;
use tweak_ui::{
    Text, tokens,
    widgets::{ListBox, Press, clipped, list_option, text},
};

use super::{
    Results, Sidebar,
    menu::MenuTarget,
    parts::{count_note, hiding_pack, pin_key, section},
};
use crate::{
    map::{board::Board, group, packs::pack_badge},
    ui::{key, text::t},
};

impl Sidebar {
    pub(super) fn hidden_section(&self, map: &Rc<Map>, board: &Board, sections: &Results, cx: &Context<Self>) -> Vec<AnyElement> {
        let hidden = &sections.hidden;
        if hidden.is_empty() {
            return Vec::new();
        }
        let header = section(
            "map-hidden",
            self.hidden_open,
            None,
            t(cx, key::MAP_HIDDEN_PINS),
            count_note(hidden.len().to_string(), cx),
            None,
            cx.listener(|sidebar, _, _, cx| {
                sidebar.hidden_open ^= true;
                cx.notify();
            }),
            cx,
        );
        let mut rows = vec![header.into_any_element()];
        if !self.hidden_open {
            return rows;
        }
        let current = board.selected().and_then(|index| hidden.binary_search(&index).ok());
        let (keys, hidden) = (hidden.clone(), hidden.clone());
        let (ids, map) = (map.clone(), map.clone());
        let list = ListBox::windowed(
            v_flex().id("map-hidden-list"),
            t(cx, key::MAP_HIDDEN_PINS),
            current,
            hidden.len(),
            |i| px(28. * i as f32),
            move |i, _| pin_key(&ids, keys[i]),
            cx.processor(move |sidebar, i: usize, _, cx| sidebar.hidden_row(&map, hidden[i], cx)),
        );
        rows.push(list.into_any_element());
        rows
    }

    fn hidden_row(&self, map: &Map, index: usize, cx: &Context<Self>) -> Stateful<Div> {
        let (tk, board, pin) = (tokens(cx), self.board.read(cx), &map.pins[index]);
        list_option("map-hidden-pin", pin.name.clone(), board.selected() == Some(index), cx)
            .on_mouse_down(MouseButton::Right, Self::on_right(MenuTarget::Hidden(index), cx))
            .pl(tk.u(8.))
            .pr(tk.u(3.5))
            .gap(tk.u(2.5))
            .child(div().size(px(10.)).flex_none().bg(rgb(map.categories[pin.group.0].color)))
            .child(clipped("map-hidden-name", Text::Name, pin.name.clone()).flex_1().min_w_0().text_color(tk.color.text_4))
            .child(text(Text::Tag, group(map, pin).name.clone(), cx).text_color(tk.color.text_4))
            .children(hiding_pack(board, map, index).map(pack_badge))
            .on_activate(cx.listener(move |sidebar, _, _, cx| sidebar.board.update(cx, |board, cx| board.select(index, true, cx))))
    }
}
