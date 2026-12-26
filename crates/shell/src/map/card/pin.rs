//! The selected pin's card: its picture or clip, what it is, where, and the pins near it.

use client::map::state::Face;
use gpui_kit::{
    AnyElement, App, ClipboardItem, Context, Div, Role as Aria, SharedString, Stateful, Window, component::v_flex, div, img, prelude::*,
    px, rgb,
};
use i18n::Arg;
use model::{Map, PIN_LINK};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{ListBox, Press, clipped, collapsible, control, list_option, markdown, text, well},
};

use super::{
    Card, PICTURE, pages,
    parts::{action, badge, head, name, named, section, title},
};
use crate::{
    Load,
    map::{
        CARD_WIDTH,
        board::{Board, Place},
        group, kind,
        markers::{MarkerPalette, ink, legible},
        pictures::{fill, picture, stand_in},
        position_text, whole,
    },
    ui::{
        assets::Icon,
        flash::flash,
        key, open_web,
        text::{t, tf},
    },
};

const NEARBY: usize = 4;

/// What the open pin's card says of what is around it, made as any of it changes: the card redraws with each frame of
/// its clip.
#[derive(Default)]
pub(super) struct Details {
    /// The pins closest to it.
    near: Vec<usize>,
    /// HIDE ALL of its group.
    hide_group: SharedString,
    /// HIDDEN BY the user and the packs that hide it; `None` while it shows.
    hidden_by: Option<SharedString>,
}

impl Details {
    pub(super) fn of(board: &Board, cx: &App) -> Self {
        let (Load::Ready(map), Some(index)) = (&board.map, board.selected()) else { return Self::default() };
        let pin = &map.pins[index];
        let hidden_by = board.layers.hides(index).then(|| {
            let you = board.saved.hidden(&pin.id).then(|| t(cx, key::MAP_HIDDEN_BY_YOU));
            let packs = board.saved.hidden_by(&pin.id).map(|pack| pack.about.name.as_str());
            let who: Vec<&str> = you.as_deref().into_iter().chain(packs).collect();
            tf(cx, key::MAP_PIN_HIDDEN_BY, &[("who", Arg::Str(&who.join(", ")))])
        });
        let hide_group = tf(cx, key::MAP_HIDE_GROUP, &[("group", Arg::Str(&group(map, pin).name))]);
        Self { near: nearest(board), hide_group, hidden_by }
    }
}

/// The pins closest to the selected one, closest first: one pass, nothing the size of the map kept.
fn nearest(board: &Board) -> Vec<usize> {
    let (Load::Ready(map), Some(index)) = (&board.map, board.selected()) else { return Vec::new() };
    let at = map.pins[index].at;
    let mut near: Vec<(f64, usize)> = Vec::with_capacity(NEARBY + 1);
    for (other, pin) in map.pins.iter().enumerate().filter(|&(other, _)| other != index && !board.layers.hides(other)) {
        let distance = (pin.at.x - at.x).powi(2) + (pin.at.y - at.y).powi(2);
        if near.len() < NEARBY || distance < near[NEARBY - 1].0 {
            near.insert(near.partition_point(|&(closer, _)| closer <= distance), (distance, other));
            near.truncate(NEARBY);
        }
    }
    near.into_iter().map(|(_, other)| other).collect()
}

impl Card {
    /// A game position, copied on a click; the map's pins and the user's pins of the player's position show it.
    pub(super) fn coordinates(&self, position: [f64; 3], cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let hover_stroke = tk.color.stroke_3;
        let row = well(cx)
            .id("coordinates")
            .flex()
            .items_center()
            .px(tk.u(2.))
            .py(tk.u(1.))
            .gap(tk.u(2.))
            .cursor_pointer()
            .hover(move |style| style.border_color(hover_stroke))
            .child(text(Text::Code, position_text(position, whole, cx), cx).flex_1().text_color(tk.color.text_3))
            .child(text(Text::Tag, t(cx, if self.copied { key::MAP_COPIED } else { key::MAP_COPY }), cx).text_color(if self.copied {
                tk.color.accent.ink
            } else {
                tk.color.text_3
            }));
        control(row, Aria::Button, t(cx, key::MAP_COPY), cx)
            .on_press(cx.listener(move |card, _, _, cx| card.copy_position(position, whole, cx)))
    }

    /// Copied as shown: `number` writes each axis.
    pub(super) fn copy_position(&mut self, position: [f64; 3], number: fn(f64) -> String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(position_text(position, number, cx)));
        self.copied = true;
        self._flash = flash(cx, |card| card.copied = false);
        cx.notify();
    }

    pub(super) fn pin_card(&mut self, map: &Map, board: &Board, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let index = board.selected()?;
        let tk = tokens(cx);
        let pin = &map.pins[index];
        let color = map.categories[pin.group.0].color;
        let face = Face::Map(pin.group);
        let glyph = self.images.glyph(board.icon(Some(&face), cx), rgb(ink(color, MarkerPalette::of(cx))), 20., window, cx);
        // Under the lightbox the card's clip does not play.
        let clip = self.clip.as_ref().filter(|_| !self.lightbox.open).map(|clip| clip.view.clone().into_any_element());
        let preview = pin.image.as_ref().map(|image| fill(img(image.preview.clone()), ("pin-media", index)));
        let shown = (pin.image.is_some() || pin.video.is_some()).then(|| {
            let under = stand_in(pin.group, map, board, &mut self.images, window, cx);
            let box_ = div().id("pin-picture").relative().h(px(PICTURE)).flex_none().cursor_pointer().bg(tk.color.sunken).child(picture(
                ("pin-pictures", index),
                under,
                preview.into_iter().chain(clip),
                (CARD_WIDTH - 2., PICTURE),
            ));
            let open = control(box_, Aria::Button, t(cx, key::MAP_MEDIA), cx)
                .on_press(cx.listener(|card, _, window, cx| card.open_lightbox(window, cx)));
            self.pages("pin-pages", self.page_of(pin), pages(pin), |card, at| card.photo = at == 1, cx).child(open)
        });
        let title = title(name(pin.name.clone(), cx), kind(&board.layers, pin.group), cx);
        let head = head(shown, badge(color, glyph, cx), title, self.close_button(cx), cx);
        let coordinates = pin.position.map(|position| self.coordinates(position, cx).mx(tk.u(3.5)).into_any_element());
        let description = (!pin.description.is_empty()).then(|| {
            let board = self.board.downgrade();
            let body = markdown(("pin-text", index), pin.description.clone(), cx).on_link_click(move |url, _, _, cx| {
                match url.strip_prefix(PIN_LINK) {
                    Some(id) => {
                        let id = id.to_owned();
                        board.update(cx, |board, cx| board.select_id(&id, cx)).ok();
                    }
                    None => open_web(url, cx),
                }
            });
            div().px(tk.u(3.5)).child(body).into_any_element()
        });
        let this_pin = self.this_pin(map, board, index, cx);
        let parts = [Some(head.into_any_element()), coordinates, description, Some(this_pin), self.nearby(map, board, window, cx)];
        Some(self.frame("pin-card", parts.into_iter().flatten(), self.foot(&Place::Map(index), map, board, cx), cx))
    }

    /// HIDE THIS PIN (or SHOW it again; SHOW ANYWAY while a pack hides it, saying who does), HIDE ALL of its group, MAKE
    /// MY OWN COPY.
    fn this_pin(&self, map: &Map, board: &Board, index: usize, cx: &Context<Self>) -> AnyElement {
        let pin = &map.pins[index];
        let hidden = board.layers.hides(index);
        let packs = hidden && board.saved.hidden_by(&pin.id).next().is_some();
        let (glyph, name, hint) = match (hidden, packs) {
            (false, _) => (Icon::EyeOff, key::MAP_PIN_HIDE, key::MAP_PIN_HIDE_HINT),
            (true, false) => (Icon::Eye, key::MAP_PIN_UNHIDE, key::MAP_PIN_UNHIDE_HINT),
            (true, true) => (Icon::Eye, key::MAP_PIN_SHOW_ANYWAY, key::MAP_PIN_SHOW_ANYWAY_HINT),
        };
        let hide = action("pin-hide", glyph, t(cx, name), hint, Role::Neutral, cx).on_press(cx.listener(move |card, _, _, cx| {
            card.board.update(cx, |board, cx| if packs { board.show_anyway(index, cx) } else { board.toggle_hidden(index, cx) })
        }));
        let by = self.details.hidden_by.clone();
        let by = by.map(|words| text(Text::Hint, words, cx).px(tokens(cx).u(1.5)).text_color(tokens(cx).color.text_3));
        let group_id = board.layers.group(pin.group).id.clone();
        let hide_all = self.details.hide_group.clone();
        let hide_group = action("pin-hide-group", Icon::Layers, hide_all, key::MAP_HIDE_GROUP_HINT, Role::Neutral, cx).on_press(
            cx.listener(move |card, _, _, cx| card.board.update(cx, |board, cx| board.filter(|view| view.hide(&group_id, true), cx))),
        );
        // The copy stands in for the pin, which it hides.
        let copy = (!hidden).then(|| {
            action("pin-copy", Icon::Copy, t(cx, key::MAP_PIN_COPY), key::MAP_PIN_COPY_HINT, Role::Neutral, cx)
                .on_press(cx.listener(move |card, _, _, cx| card.board.update(cx, |board, cx| board.clone_pin(index, cx))))
        });
        section(cx).child(named(key::MAP_THIS_PIN, cx)).children(by).child(hide).child(hide_group).children(copy).into_any_element()
    }

    /// The pins closest to this one, folded until opened.
    fn nearby(&mut self, map: &Map, board: &Board, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        if self.details.near.is_empty() {
            return None;
        }
        let tk = tokens(cx);
        let rows: Vec<_> = self
            .details
            .near
            .iter()
            .map(|&other| {
                let pin = &map.pins[other];
                let color = legible(map.categories[pin.group.0].color, cx);
                list_option(("pin-nearby", other), pin.name.clone(), false, cx)
                    .px(tk.u(1.5))
                    .py(tk.u(1.))
                    .gap(tk.u(2.5))
                    .child(self.images.glyph(board.icon(Some(&Face::Map(pin.group)), cx), color, 14., window, cx))
                    .child(clipped(("pin-nearby-name", other), Text::Hint, pin.name.clone()).flex_1().min_w_0().text_color(tk.color.text_2))
                    .child(text(Text::Tag, group(map, pin).name.clone(), cx).text_color(tk.color.text_4))
                    .on_activate(cx.listener(move |card, _, _, cx| card.board.update(cx, |board, cx| board.select(other, true, cx))))
            })
            .collect();
        let name = t(cx, key::MAP_NEARBY);
        let card = cx.weak_entity();
        let header = text(Text::Name, name.clone(), cx).h(px(30.)).px(tk.u(1.5)).flex().items_center().text_color(tk.color.text_1);
        let fold = collapsible(header)
            .fold("pin-nearby-fold", name.clone(), self.near_open, move |open, _, cx| {
                card.update(cx, |card, cx| {
                    card.near_open = open;
                    cx.notify();
                })
                .ok();
            })
            .child(ListBox::new(v_flex().id("pin-nearby-list"), name, None).rows(rows));
        Some(section(cx).child(fold).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use std::{path::PathBuf, rc::Rc};

    use client::{map::state::Layers, storage::Paths};
    use model::{Category, Group, Map, Pin, Point, Text, TileSet, Tiles};

    use super::*;

    #[test]
    fn the_nearest_pins_come_closest_first() {
        let pin = |x: f64| Pin {
            id: String::new(),
            at: Point { x, y: 0.5 },
            name: String::new(),
            description: String::new(),
            group: (0, 0),
            image: None,
            video: None,
            position: None,
            level: None,
        };
        let tiles = Tiles { template: String::new(), flipped: false, size: 256, min_zoom: 0, max_zoom: 0, bounds: None };
        let pins = [0.5, 0.9, 0.52, 0.3, 0.45, 0.6, 0.51].map(pin).into();
        let groups = vec![Group { id: String::new(), name: String::new(), icon: None }];
        let map = Map {
            tile_sets: vec![TileSet { id: String::new(), name: Text::Plain(String::new()), tiles }],
            background: 0,
            categories: vec![Category { id: String::new(), name: String::new(), color: 0, shown: true, groups }],
            pins,
            regions: Vec::new(),
            labels: Vec::new(),
            frame: None,
            teleport: false,
            unfinished: false,
        };
        let mut board = Board::new(Paths::new(""), PathBuf::new());
        board.layers = Rc::new(Layers::new(&map, &board.saved));
        board.map = Load::Ready(Rc::new(map));
        assert!(nearest(&board).is_empty());
        board.card = Some(Place::Map(0));
        assert_eq!(nearest(&board), [6, 2, 4, 5]);
    }
}
