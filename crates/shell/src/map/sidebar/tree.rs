//! The sidebar's tree: the user's pins, the packs, the hidden ones, regions, then the categories (the map's and the
//! packs', then the user's), whose boxes show or hide all their groups and whose groups open their lists; what the packs
//! on change shows where it happens.

use std::rc::Rc;

use client::map::state::{Layers, Link, View};
use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, MouseButton, Role as Aria, Window, component::h_flex, div, hash, prelude::*, px, rgb,
};
use model::{Map, Region};
use rustc_hash::FxHashSet;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Check, Press, Shade, badge, checkbox, clipped, control, eyebrow, icon, list_row, rows as list_rows, text},
};

use super::{
    ICON, Results, Sidebar,
    menu::MenuTarget,
    parts::{changed, count_note, empty, mine_dot, section, tally, tri},
};
use crate::{
    map::{board::Board, markers::legible, named_regions, packs::pack_badge},
    ui::{assets::Icon, key, text::t},
};

impl Sidebar {
    pub(super) fn tree(&self, map: &Rc<Map>, board: &Board, sections: &Results, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        rows.extend(self.marks_section(board, sections, cx));
        rows.extend(self.packs_section(board, sections, cx));
        if self.manage || !sections.filtered {
            rows.extend(self.hidden_section(map, board, sections, cx));
            rows.extend(self.regions(map, board, cx));
        }
        let categories = &board.layers.categories;
        let mine = |index: &usize| categories[*index].id.mine().is_some();
        let visible = (0..categories.len()).filter(|&index| self.manage || !sections.categories[index].visible.is_empty());
        for index in visible.clone().filter(|index| !mine(index)) {
            rows.extend(self.category(board, index, sections, cx));
        }
        let mut own = visible.filter(mine).peekable();
        if own.peek().is_some() {
            let tk = tokens(cx);
            rows.push(eyebrow(t(cx, key::MAP_MY_MAP), cx).px(tk.u(3.5)).pt(tk.u(3.)).pb(tk.u(1.)).into_any_element());
        }
        for index in own {
            rows.extend(self.category(board, index, sections, cx));
        }
        if rows.is_empty() {
            rows.push(empty(board, cx));
        }
        rows
    }

    fn regions(&self, map: &Map, board: &Board, cx: &Context<Self>) -> Vec<AnyElement> {
        let named = named_regions(map);
        if named.is_empty() {
            return Vec::new();
        }
        let hidden = &board.saved.view().filters.hidden_regions;
        // The box is every region's, unnamed outlines too.
        let every: Vec<String> = map.regions.iter().map(|region| region.id.clone()).collect();
        let check = tri(every.iter().filter(|id| !hidden.contains(*id)).count(), every.len());
        let title = t(cx, key::MAP_REGIONS);
        let mark = checkbox("map-regions-check", title.clone(), check, cx).on_press(cx.listener(move |sidebar, _, _, cx| {
            flip(&sidebar.board, |view| &mut view.filters.hidden_regions, &every, check == Check::On, cx)
        }));
        let header = section(
            "map-regions",
            self.regions_open,
            None,
            title,
            count_note(named.len().to_string(), cx),
            Some(mark),
            cx.listener(|sidebar, _, _, cx| {
                sidebar.regions_open ^= true;
                cx.notify();
            }),
            cx,
        );
        let mut rows = vec![header.into_any_element()];
        if self.regions_open {
            rows.extend(named.into_iter().enumerate().map(|(index, (region, parts))| region_row(index, region, parts, hidden, cx)));
        }
        rows
    }

    fn category(&self, board: &Board, index: usize, results: &Results, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut rows = vec![self.category_header(board, index, results, cx)];
        if !self.folded.contains(&fold(index, &board.layers.categories[index].id)) {
            rows.push(self.groups(board, index, results, cx));
        }
        rows
    }

    fn category_header(&self, board: &Board, index: usize, results: &Results, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (category, matched) = (&board.layers.categories[index], &results.categories[index]);
        let fold = fold(index, &category.id);
        let (key, folded) = (hash(&fold), fold.clone());
        let check = tri(matched.shown, category.groups.len());
        let layers = board.layers.clone();
        let mark = checkbox(("map-category-check", key), category.name.clone(), check, cx)
            .on_press(cx.listener(move |sidebar, _, _, cx| sidebar.hide_category(&layers, index, check == Check::On, cx)));
        // A pack's own: its badge and NEW.
        let badge =
            category.id.pack().and_then(|pack| board.saved.pack(pack)).map(|pack| {
                h_flex().gap(tk.u(1.)).child(pack_badge(pack)).child(badge(t(cx, key::MAP_NEW), Role::Accent)).into_any_element()
            });
        let count = count_note(tally(matched.count), cx);
        section(
            ("map-category", key),
            !self.folded.contains(&fold),
            badge,
            category.name.clone(),
            h_flex().gap(tk.u(2.)).when(self.manage || !results.filtered, |row| row.child(changed(matched.diff, cx))).child(count),
            Some(mark),
            cx.listener(move |sidebar, _, _, cx| {
                if !sidebar.folded.remove(&folded) {
                    sidebar.folded.insert(folded.clone());
                }
                cx.notify();
            }),
            cx,
        )
        .on_mouse_down(MouseButton::Right, Self::on_right(MenuTarget::Category(fold), cx))
        .into_any_element()
    }

    /// Hides or shows all groups of category `index`, unless other layers came since its box was drawn.
    fn hide_category(&self, layers: &Rc<Layers>, index: usize, hide: bool, cx: &mut Context<Self>) {
        self.board.update(cx, |board, cx| {
            if Rc::ptr_eq(&board.layers, layers) {
                board.filter(|view| layers.categories[index].groups.iter().for_each(|group| view.hide(&group.id, hide)), cx);
            }
        });
    }

    /// The category's groups, two in a row: those with places the view shows, all of them while they are managed.
    fn groups(&self, board: &Board, index: usize, results: &Results, cx: &Context<Self>) -> AnyElement {
        let category = &board.layers.categories[index];
        let slots: Rc<[usize]> = match self.manage {
            true => (0..category.groups.len()).collect(),
            false => results.categories[index].visible.clone(),
        };
        let (count, layers, first) = (slots.len(), board.layers.clone(), slots.clone());
        let pair = move |i: usize, _: &App| ("map-pair", hash(&layers.group((index, first[2 * i])).id)).into();
        let row = cx.processor(move |sidebar, i: usize, window, cx| {
            let board = sidebar.board.clone();
            let board = board.read(cx);
            let cells = (2 * i..(2 * i + 2).min(count)).map(|i| sidebar.group_cell(board, (index, slots[i]), window, cx));
            div().grid().grid_cols(2).gap_x(tokens(cx).u(1.)).children(cells)
        });
        let id = ("map-groups", hash(&fold(index, &category.id)));
        let grid = list_rows().flush().uniform(id, count.div_ceil(2), px(32.), pair, row);
        let tk = tokens(cx);
        div().px(tk.u(2.5)).pb(tk.u(1.5)).child(grid).into_any_element()
    }

    /// A group: its mark, name and count (a dot: it holds the user's pins), a crossed eye while hidden; a press opens
    /// its list.
    fn group_cell(&mut self, board: &Board, at: (usize, usize), window: &Window, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let group = board.layers.group(at);
        let Some(results) = &self.results else { return div().into_any_element() };
        let shown = !board.saved.view().hides(&group.id);
        let color = if shown { legible(group.color, cx) } else { tk.color.text_4 };
        let glyph = self.images.glyph(board.icon(group.face.as_ref(), cx), color, ICON, window, cx);
        let dim = if shown { tk.color.text_3 } else { tk.color.text_4 };
        let id = group.id.clone();
        let key = hash(&id);
        let row = list_row(("map-group", key), false, cx)
            .h(px(32.))
            .px(tk.u(1.5))
            .gap(tk.u(1.5))
            .text_color(if shown { tk.color.text_2 } else { tk.color.text_4 })
            .child(glyph)
            .child(clipped(("map-group-name", key), tk.character.compact_name, group.name.clone()).flex_1().min_w_0())
            .when(!shown, |row| row.child(icon(Icon::EyeOff.path(), 12., dim)))
            .when(group.mine, |row| row.child(mine_dot(cx)))
            .when_some(group.id.pack().and_then(|pack| board.saved.pack(pack)), |row, pack| row.child(pack_badge(pack)))
            .when(self.manage || !results.filtered, |row| row.child(changed(group.diff, cx)))
            .child(text(Text::Meta, tally(results.groups[at.0][at.1]), cx).text_color(dim))
            .child(icon(Icon::ChevronRight.path(), 9., dim));
        control(row, Aria::Button, group.name.clone(), cx)
            .on_press(cx.listener(move |sidebar, _, window, cx| {
                if let Some(at) = sidebar.board.read(cx).layers.at(&id) {
                    sidebar.open_group(Some(at), window, cx);
                }
            }))
            .on_mouse_down(MouseButton::Right, Self::on_right(MenuTarget::Group(group.id.clone()), cx))
            .into_any_element()
    }
}

/// Region `index` of the named ones: one row for all its `parts`, shown while any of them shows.
fn region_row(index: usize, region: &Region, parts: Vec<String>, hidden: &FxHashSet<String>, cx: &Context<Sidebar>) -> AnyElement {
    let tk = tokens(cx);
    let shown = parts.iter().any(|part| !hidden.contains(part));
    let row = list_row(("map-region", index), false, cx)
        .h(px(28.))
        .pl(tk.u(8.))
        .pr(tk.u(3.5))
        .gap(tk.u(2.5))
        .text_color(if shown { tk.color.text_2 } else { tk.color.text_4 })
        .child(checkbox(("map-region-box", index), region.name.clone(), shown, cx))
        .child(Shade::Solid(rgb(region.color).into()).square(8.))
        .child(clipped(("map-region-name", index), Text::Name, region.name.clone()).flex_1().min_w_0());
    let toggle = cx.listener(move |sidebar, _, _, cx| flip(&sidebar.board, |view| &mut view.filters.hidden_regions, &parts, shown, cx));
    control(row, Aria::CheckBox, region.name.clone(), cx).aria_toggled(shown.into()).on_press(toggle).into_any_element()
}

/// A category's fold key: the map's by place, the others by id, which stays as packs come and go.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum FoldKey {
    Map(usize),
    Own(Link),
}

pub(super) fn fold(index: usize, id: &Link) -> FoldKey {
    if matches!(id, Link::Map(_)) { FoldKey::Map(index) } else { FoldKey::Own(id.clone()) }
}

/// A box's press: `ids` hide when all show, else they all show.
fn flip(board: &Entity<Board>, set: fn(&mut View) -> &mut FxHashSet<String>, ids: &[String], all_shown: bool, cx: &mut App) {
    let apply = |view: &mut View| {
        let set = set(view);
        if all_shown {
            set.extend(ids.iter().cloned());
        } else {
            ids.iter().for_each(|id| {
                set.remove(id);
            });
        }
    };
    board.update(cx, |board, cx| board.filter(apply, cx));
}
