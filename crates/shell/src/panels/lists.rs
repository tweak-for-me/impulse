//! Lists, grids and shelves: what is in sight is drawn, from the rows as they were last read.

use std::cell::Cell;

use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, MouseButton, Pixels, SharedString, Stateful, Styled, Window, div, prelude::*, size,
};
use model::panels::{Body, Lay, Length, Pad, RowId, Rows, Sizing, WALKS};
use tweak_ui::{
    tokens,
    widgets::{PictureTile, Tiles, control, panel, picture, picture_tile, scroll_area},
};

use super::{
    Panel, Pictures, Space,
    draw::{At, Row, path, role, sized},
    page::{Drawn, EmptyFace, Face, Pressed, TileFace},
};

/// A list that says no height shows this many rows, then scrolls.
const MOST: f32 = 12.;
/// Between the lines of a grid of tiles.
const LINES: f32 = 16.;
/// Of one row: a few dozen are bound in a frame.
const ROW_WALKS: usize = WALKS / 32;

fn element(id: &RowId) -> ElementId {
    match id {
        RowId::Text(id) => (SharedString::from(id), 0usize).into(),
        RowId::Number(id) => ElementId::Integer(*id),
    }
}

impl Panel {
    pub(super) fn list(&mut self, key: SharedString, mut tall: Sizing, at: At, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let page = self.page.clone();
        let Some(rows) = page.lists.get(&key) else { return div().into_any_element() };
        let (list, count) = (rows.list.clone(), rows.ids.len());
        if count == 0 {
            let Some(empty) = &list.empty else { return div().into_any_element() };
            let empty = EmptyFace::bind(empty, model::panels::Scope::new(&page.topics));
            return sized(self.empty(&key, &empty, &at, window, cx), tall, true, &at, cx).into_any_element();
        }
        let tk = tokens(cx);
        let gap = tk.u(list.gap / 4.);
        let (owner, name) = (cx.weak_entity(), key.clone());
        let make = move |index: usize, window: &mut Window, cx: &mut App| {
            let drawn = owner.update(cx, |panel, cx| panel.row(&name, index, window, cx));
            drawn.unwrap_or_else(|_| div().id("gone"))
        };
        let unit = |n: f32| tk.u(n / 4.);
        let tiles = match list.lay {
            Lay::Rows { height } => Tiles::rows("rows", unit(height), gap, count, make),
            Lay::Grid { least, height } => {
                let least = unit(least);
                let tiles = |height| Tiles::grid("tiles", size(least, height), gap, count, make);
                match height.map(unit).ok_or(&list.template.body) {
                    Ok(height) => tiles(height),
                    Err(Body::Tile(tile)) => tiles(least / tile.ratio)
                        .foot(PictureTile::foot(!tile.notes.is_empty(), cx))
                        .line_gap(unit(LINES))
                        .when(super::page::lead(&list, rows.scope(&page.topics, 0)).is_some(), Tiles::lead),
                    Err(_) => return div().into_any_element(),
                }
            }
            Lay::Shelf { width, height } => {
                let width = unit(width);
                let own = || match &list.template.body {
                    Body::Tile(tile) => width / tile.ratio + PictureTile::foot(!tile.notes.is_empty(), cx),
                    _ => width,
                };
                Tiles::shelf("tiles", size(width, height.map(unit).unwrap_or_else(own)), gap, count, make)
            }
        };
        let tiles = tiles.current(self.kept.chosen(&key));
        let scrolls = !matches!(list.lay, Lay::Shelf { .. });
        let body: AnyElement = match (scrolls, tall.height, list.lay) {
            (false, _, _) => tiles.into_any_element(),
            (true, None | Some(Length::Fit), Lay::Rows { height }) if at.space != Space::Whole => {
                scroll_area("scroll").max_h(unit(height) * MOST).child(tiles).into_any_element()
            }
            _ => {
                tall.height = tall.height.or(Some(Length::Fill));
                scroll_area("scroll").size_full().child(tiles).into_any_element()
            }
        };
        let frame = if list.framed { panel(cx).overflow_hidden() } else { div() };
        let frame = frame.id(key).child(body);
        sized(frame, tall, true, &at, cx).into_any_element()
    }

    /// By the row's own id, as all it keeps: those of one line of a grid share the rest of their path.
    fn row(&mut self, list: &SharedString, index: usize, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let page = self.page.clone();
        let Some((rows, id)) = page.lists.get(list).and_then(|rows| Some((rows, rows.ids.get(index)?))) else { return div().id("gone") };
        let face = window.with_id(element(id), |window| self.face(list, rows, index, id, window, cx));
        let (owner, name, own) = (cx.weak_entity(), list.clone(), id.clone());
        div().id(element(id)).size_full().child(face).on_mouse_down(MouseButton::Right, move |_, _, cx| {
            let _ = owner.update(cx, |panel, cx| {
                panel.choose(&name, &own, cx);
                panel.pad(Pad::X, false, cx);
            });
        })
    }

    /// The row's cells are read once per revision; a row that has an action is one button.
    fn face(
        &mut self,
        list: &SharedString,
        rows: &Rows,
        index: usize,
        id: &RowId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = self.page.clone();
        let revision = rows.revision;
        let cells = window.use_keyed_state((list.clone(), revision), cx, |_, _| {
            let walks = Cell::new(ROW_WALKS);
            Drawn::bind(&rows.list.template, rows.scope(&page.topics, index).within(&walks))
        });
        let chosen = self.kept.chosen(list) == Some(index);
        let at = At::row(self.space, Row { list: list.clone(), id: id.clone(), leads: chosen });
        let press =
            rows.list.action.as_ref().map(|action| Pressed { action: action.clone(), value: id.into(), disabled: false, reason: None });
        let drawn = cells.update(cx, |cells, _| cells.take());
        let face = match (&drawn, &press) {
            (Some(Drawn { key, face: Face::Tile(tile), .. }), _) => {
                let lead = (index == 0).then(|| super::page::lead(&rows.list, rows.scope(&page.topics, 0))).flatten();
                let gap = tokens(cx).u(rows.list.gap / 4.);
                let drawn = tile.draw(key.clone(), &self.pictures, lead.map(|words| (gap, words)), cx);
                match press.as_ref().or(tile.press.as_ref()) {
                    Some(press) => self.pressed(drawn, list, press, &at, window, cx),
                    None => drawn.into_any_element(),
                }
            }
            (Some(drawn), press) => {
                let child = match &drawn.face {
                    Face::Group(_, children) if children.len() == 1 => &children[0].face,
                    face => face,
                };
                let switch = matches!(child, Face::Control(face) if self.switch_line(face));
                let body = self.draw(drawn, at.clone(), window, cx);
                let tk = tokens(cx);
                let (fill, hover, line) = (tk.color.selected, tk.color.hover, tk.color.stroke_1);
                let face = div().id(element(id)).flex().items_center().size_full().min_w_0().child(body);
                let face = match rows.list.lay {
                    Lay::Rows { .. } => face
                        .when(!switch, |face| face.px(tk.u(if rows.list.framed { 3.5 } else { 2. })))
                        .when(index > 0, |face| face.border_t_1().border_color(line))
                        .when(chosen && press.is_some(), |face| face.bg(fill)),
                    _ => face,
                };
                match press {
                    Some(press) => {
                        let name = drawn.words().unwrap_or_default();
                        let face = control(face, gpui_kit::Role::Button, name, cx).hover(move |style| style.bg(hover));
                        self.pressed(face, list, press, &at, window, cx)
                    }
                    None => face.into_any_element(),
                }
            }
            (None, _) => div().into_any_element(),
        };
        cells.update(cx, |cells, _| *cells = drawn);
        face
    }

    /// The row the focus or a press is on leads: what reads it follows.
    pub(super) fn choose(&mut self, list: &SharedString, id: &RowId, cx: &mut Context<Self>) {
        let page = self.page.clone();
        let Some(rows) = page.lists.get(list) else { return };
        let Some(at) = rows.ids.iter().position(|row| row == id) else { return };
        if self.kept.choose(list, rows, at) {
            self.follow(model::panels::FOCUS, cx);
            cx.notify();
        }
    }
}

impl TileFace {
    /// `lead`: the gap to its words beside it, and those.
    pub fn draw(
        &self,
        key: SharedString,
        pictures: &Pictures,
        lead: Option<(Pixels, (SharedString, Option<SharedString>))>,
        cx: &App,
    ) -> PictureTile {
        let source = self.picture.as_ref().and_then(|name| pictures(name, cx));
        let tile = picture_tile(key, picture(self.title.clone(), source).ratio(self.ratio), self.title.clone()).selected(self.selected);
        let tile = tile.when_some(self.corner.as_ref().and_then(|corner| corner.icon), |tile, glyph| tile.corner(path(glyph)));
        let tile = tile.when_some(lead, |tile, (gap, (label, text))| tile.lead(gap, label, text));
        match &self.note {
            Some(note) => tile.note(note.icon.map(path), note.text.clone().unwrap_or_default(), role(note.tone)),
            None => tile,
        }
    }
}
