use client::library::{
    TableAction,
    tables::{Column, Heading, Row, Section, Table},
};
use gpui_kit::{AnyElement, App, Context, Div, SharedString, Window, component::h_flex, hash, prelude::*};
use i18n::Arg;
use model::Trust;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Check, ColumnGrid, Columns, ContextMenu, Direction, GroupRow, Press, Size, Variant, WithTip, checkbox, clipped, columns, dot,
        group_row, icon, icon_button, keycap, list_option, picture, pressable, spinner, text, tip,
    },
};

use super::{Grid, Id};
use crate::{
    library::replace_file,
    ui::{
        assets::Icon,
        key,
        text::{day, t, tf},
    },
};

pub(super) struct Labels {
    name: SharedString,
    menu: SharedString,
    import: SharedString,
    detail: SharedString,
    cells: Option<Box<Cells>>,
}

impl Labels {
    fn new(grid: &Grid, row: &Row, at: usize, cx: &App) -> Self {
        let (name, detail, cells) = match row {
            Row::Heading(g) => {
                let count = if g.total == g.matched {
                    g.total.to_string().into()
                } else {
                    tf(cx, key::TABLES_OUT_OF, &[("count", Arg::Num(g.matched as f64)), ("total", Arg::Num(g.total as f64))])
                };
                (group_name(g, cx), count, None)
            }
            Row::Table(table) => {
                let named = grid.selection.section(at) == Some(&Section::Named);
                let cells = Cells::new(grid, table, named, cx);
                let detail = tf(
                    cx,
                    key::TABLES_DESCRIPTION,
                    &[("mods", Arg::Num(table.mods as f64)), ("code", Arg::Str(&cells.code)), ("usage", Arg::Str(&cells.usage))],
                );
                let detail = if table.reading { format!("{}, {detail}", t(cx, key::TABLES_READING)).into() } else { detail };
                (SharedString::from(table.name.clone()), detail, Some(Box::new(cells)))
            }
            Row::Plugin(entry) => (SharedString::from(entry.name.clone()), SharedString::from(entry.host.clone()), None),
        };
        let menu = tf(cx, key::TABLES_ACTIONS, &[("name", Arg::Str(&name))]);
        let import = if matches!(row, Row::Heading(_)) {
            tf(cx, key::GROUP_IMPORT_INTO, &[("group", Arg::Str(&name))])
        } else {
            SharedString::default()
        };
        Self { name, menu, detail, cells, import }
    }
}

struct Cells {
    matched: Option<std::ops::Range<usize>>,
    code: SharedString,
    full: SharedString,
    mods: SharedString,
    date: Option<SharedString>,
    usage: SharedString,
    hint: SharedString,
    place: Option<SharedString>,
    current: bool,
}

impl Cells {
    fn new(grid: &Grid, table: &Table, promoted: bool, cx: &App) -> Self {
        let group = table.group.and_then(|id| grid.library.read(cx).selections.groups().get(id));
        let current = table.in_use && group.is_some_and(|g| g.game.is_some());
        let named = table.games.iter().map(|g| g.name.as_ref()).collect::<Vec<_>>().join(", ");
        let usage = if table.running {
            t(cx, key::TABLES_RUNNING)
        } else if table.games.len() > 1 {
            tf(cx, key::TABLES_GAMES, &[("count", Arg::Num(table.games.len() as f64))])
        } else if current {
            t(cx, key::TABLES_IN_USE)
        } else if named.is_empty() {
            t(cx, key::TABLES_NO_GAME)
        } else {
            SharedString::from(named.clone())
        };
        let hint = if table.running {
            t(cx, key::SOURCES_HELD)
        } else if named.is_empty() {
            t(cx, key::SOURCES_TABLE_SERVES_NONE)
        } else {
            tf(cx, key::SOURCES_TABLE_SERVES, &[("games", Arg::Str(&named))])
        };
        Self {
            matched: super::matched(&table.name, &grid.query),
            code: t(
                cx,
                match table.code {
                    Some(Trust::Trusted) => key::SOURCES_TABLE_CODE_TRUSTED,
                    Some(_) => key::SOURCES_TABLE_CODE_OFF,
                    None => key::SOURCES_TABLE_CODE_NONE,
                },
            ),
            full: format!("{}\n{}", table.name, table.filename).into(),
            mods: table.mods.to_string().into(),
            date: if table.reading { Some(t(cx, key::TABLES_READING)) } else { table.imported.and_then(|secs| day(cx, secs)) },
            usage,
            hint,
            current,
            place: group.filter(|_| promoted).map(|g| tf(cx, key::TABLES_IN_GROUP, &[("group", Arg::Str(&g.name))])),
        }
    }
}

impl Grid {
    fn layout(&self, cx: &App) -> ColumnGrid {
        let tk = tokens(cx);
        let large = tk.text(14.) > tk.px(15.);
        if self.game.is_some() && large {
            ColumnGrid::new(&[16., 0., 60., 102., 150.]).spacing(10., 12., 12.)
        } else if self.game.is_some() {
            ColumnGrid::new(&[16., 0., 44., 84., 142.]).spacing(10., 12., 12.)
        } else if large {
            ColumnGrid::new(&[16., 0., 60., 102., 150., 108., 28.])
        } else {
            ColumnGrid::new(&[16., 0., 44., 92., 142., 92., 28.])
        }
    }

    pub(super) fn columns(&self, cx: &Context<Self>) -> Columns {
        const FIELDS: [Column; 5] = [Column::Name, Column::Mods, Column::Code, Column::UsedBy, Column::Imported];
        let labels = [
            SharedString::default(),
            t(cx, key::TABLES_COL_NAME),
            t(cx, key::TABLES_COL_MODS),
            t(cx, key::TABLES_COL_CODE),
            t(cx, key::TABLES_COL_USED),
            t(cx, key::TABLES_COL_IMPORTED),
            SharedString::default(),
        ];
        let view = cx.entity();
        let at = FIELDS.iter().position(|c| *c == self.sort).unwrap() + 1;
        let direction = if self.descending { Direction::Descending } else { Direction::Ascending };
        let mut head = columns("table-columns", self.layout(cx), labels).sort(at, direction).on_sort(move |at, direction, _, cx| {
            view.update(cx, |grid, cx| grid.sort_by(FIELDS[at - 1], direction, cx));
        });
        if !self.selection.picked.is_empty() {
            let check = if self.selection.all_selected(&self.list.matches, &self.list.pack_matches) { Check::On } else { Check::Mixed };
            head = head.cell(
                0,
                checkbox("all", t(cx, key::PAGE_TABLES), check, cx).on_press(cx.listener(move |grid, _, _, cx| {
                    if matches!(check, Check::On) {
                        grid.selection.clear()
                    } else {
                        grid.select_all()
                    }
                    cx.notify();
                })),
            );
        }
        head
    }

    pub(super) fn row(&self, at: usize, row: &Row, window: &Window, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let id = Id::of(row);
        let edit = self.edit.as_ref().filter(|edit| edit.id.as_ref() == Some(&id));
        let choose = self.game.is_some();
        let labels = self.labels[at].get_or_init(|| Labels::new(self, row, at, cx));
        let label = labels.name.clone();
        let picked = self.selection.selected(&id);
        let focus = self.selection.active().filter(|_| choose || self.focus.is_focused(window));
        let active = !cx.has_active_drag()
            && edit.is_none()
            && (self.menu.as_ref().or(self.hovered.as_ref()).or(focus) == Some(&id) || self.choosing(&id));
        let outer = h_flex().min_w_0().w_full().h(tk.px(if choose { 36. } else { 35. }));
        let show_menu = !choose || self.menu.as_ref() == Some(&id);
        let face = if let Row::Heading(group) = row {
            let mut heading = self.heading(group, labels, cx).h_full().w_full().when(active, |head| head.bg(tk.color.accent.soft));
            if let Some(edit) = edit {
                return outer.child(heading.editor(self.editor(edit, cx)));
            }
            if self.choosing(&id) {
                let face = icon_button("owner", t(cx, key::GROUP_GAME), icon(Icon::ChevronDown.path(), 14., tk.color.text_2), 24., cx);
                heading = heading.trailing(self.game_menu(face, Some(id.clone()), cx));
            }
            if !matches!(group.id, Section::Group(Some(_))) {
                return outer.child(heading);
            }
            if show_menu {
                heading = heading.trailing(self.menu(&id, labels.menu.clone(), cx));
            }
            h_flex().id(("heading", hash(&id))).group("table-group").size_full().child(heading)
        } else {
            let hover = id.clone();
            let click = id.clone();
            let mut face = list_option(("table", hash(&id)), label.clone(), picked || active, cx)
                .aria_selected(picked)
                .aria_description(labels.detail.clone())
                .on_hover(cx.listener(move |grid, on: &bool, _, cx| {
                    if *on {
                        grid.hovered = Some(hover.clone());
                    } else if grid.hovered.as_ref() == Some(&hover) {
                        grid.hovered = None;
                    } else {
                        return;
                    }
                    cx.notify();
                }))
                .size_full()
                .min_w_0()
                .on_activate(cx.listener(move |grid, event: &gpui_kit::ClickEvent, window, cx| {
                    grid.press(click.clone(), event.modifiers(), false, window, cx)
                }));
            let glyph = id.clone();
            let pick = cx.listener(move |grid, event: &gpui_kit::ClickEvent, window, cx| {
                grid.press(glyph.clone(), event.modifiers(), true, window, cx)
            });
            let mark = if self.selection.picked.is_empty() {
                let glyph = match row {
                    Row::Table(t) if t.running => icon(Icon::Play.path(), 14., tk.color.accent.ink),
                    Row::Table(t) if t.reading => spinner(Icon::Loader.path(), 14., tk.color.accent.ink, cx),
                    _ => icon(Icon::Table.path(), 14., tk.color.text_3),
                };
                icon_button("select", label.clone(), glyph, 16., cx).on_press(pick).into_any_element()
            } else {
                checkbox("check", label.clone(), picked, cx).on_press(pick).into_any_element()
            };
            let Row::Table(table) = row else {
                return outer.child(
                    face.px(tk.u(2.5))
                        .gap(tk.u(3.))
                        .child(mark)
                        .child(clipped("name", Text::Name, label).flex_1().min_w_0())
                        .child(text(Text::Hint, t(cx, key::CHOOSE_PLUGIN), cx).text_color(tk.color.text_3))
                        .child(clipped("pack", Text::Hint, labels.detail.clone())),
                );
            };
            if !choose && edit.is_none() {
                face = self.draggable(face, &id, label, cx);
            }
            let menu = show_menu.then(|| self.menu(&id, labels.menu.clone(), cx));
            let mut cells = Vec::with_capacity(if choose { 5 } else { 7 });
            cells.push(mark);
            self.table(&mut cells, table, labels.cells.as_ref().unwrap(), active, cx);
            if let Some(edit) = edit {
                cells[1] = self.editor(edit, cx).into_any_element();
                cells.extend(menu.map(IntoElement::into_any_element));
                return outer.child(self.layout(cx).row(cells, cx).w_full());
            }
            if choose {
                face.child(self.layout(cx).row(cells, cx).flex_1().min_w_0()).children(menu)
            } else {
                cells.extend(menu.map(IntoElement::into_any_element));
                face.child(self.layout(cx).row(cells, cx).w_full())
            }
        };
        let view = cx.entity();
        outer.child(ContextMenu::new(labels.menu.clone(), face, move |cx| view.read(cx).items(&view, &id, cx)))
    }

    fn heading(&self, g: &Heading, labels: &Labels, cx: &Context<Self>) -> GroupRow {
        let tk = tokens(cx);
        let id = g.id.clone();
        let view = cx.entity();
        let mut face = group_row(("group", hash(&id)), labels.name.clone(), labels.detail.clone()).folded(g.folded).on_toggle(
            move |next, window, cx| {
                view.update(cx, |grid, cx| {
                    grid.focus.focus(window, cx);
                    grid.fold(&id, Some(next), window, cx);
                });
            },
        );
        if matches!(g.id, Section::Group(Some(_))) {
            face = if let Some(game) = g.game.as_ref().and_then(|game| self.library.read(cx).game(game)) {
                let art = game.thumbnail.clone().map(crate::ui::art::source);
                face.lead(picture(SharedString::from(game.name.clone()), art).size(18.).decoration())
            } else {
                face.lead(icon(Icon::Folder.path(), 16., tk.color.text_2))
            };
        }
        if g.running && g.folded {
            let ink = tk.color.accent.ink;
            let running = t(cx, key::TABLES_RUNNING);
            face = face
                .aria_description(running.clone())
                .trailing(h_flex().gap(tk.u(1.5)).child(dot(ink, 6., cx)).child(text(Text::Hint, running, cx).text_color(ink)));
        } else {
            face = face.aria_description(labels.detail.clone());
        }
        if self.game.is_none()
            && let Section::Group(group) = g.id
        {
            face = self.target(face, group, g.game.is_some(), cx);
            if group.is_none() {
                return face;
            }
            if g.total == 0 && !cx.has_active_drag() {
                face = face.trailing(text(Text::Hint, t(cx, key::GROUP_EMPTY), cx));
            }
            face = face.trailing(
                icon_button("into", labels.import.clone(), icon(Icon::Plus.path(), 14., tk.color.text_3), 24., cx)
                    .when(cx.has_active_drag(), |button| {
                        button
                            .group_drag_over::<super::drag::Dragged>("table-group", |s| s.opacity(0.))
                            .group_drag_over::<gpui_kit::ExternalPaths>("table-group", |s| s.opacity(0.))
                    })
                    .on_press(cx.listener(move |grid, _, _, cx| {
                        cx.stop_propagation();
                        grid.import_group(group, cx)
                    }))
                    .tipped(),
            );
        }
        face
    }

    fn table(&self, cells: &mut Vec<AnyElement>, table: &Table, labels: &Cells, active: bool, cx: &Context<Self>) {
        let tk = tokens(cx);
        let choose = self.game.is_some();
        let mut title = h_flex().flex_1().min_w_0().gap(tk.u(2.)).child(
            clipped("name", Text::Name, SharedString::from(table.name.clone()))
                .min_w_0()
                .when_some(labels.matched.clone(), |title, range| title.highlight(range))
                .tip(tip(labels.full.clone())),
        );
        if let Some(place) = labels.place.clone() {
            title = title.child(clipped("place", Text::Hint, place).min_w_0().text_color(tk.color.text_3));
        }
        cells.push(title.into_any_element());
        cells.push(clipped("mods", Text::Field, labels.mods.clone()).text_color(tk.color.text_2).into_any_element());
        let mut cell = h_flex().min_w_0().w_full();
        let trusted = table.code == Some(Trust::Trusted);
        let ink = if trusted {
            tk.color.success.ink
        } else if table.code.is_some() {
            tk.color.text_2
        } else {
            tk.color.text_4
        };
        let state = h_flex()
            .gap(tk.u(1.5))
            .min_w_0()
            .when(table.code.is_some(), |row| row.child(icon(if trusted { Icon::Check } else { Icon::Lock }.path(), 12., ink)))
            .child(clipped("trust", Text::Hint, labels.code.clone()).min_w_0().text_color(ink));
        if !choose && table.code.is_some() && !table.running && !table.reading {
            let id = table.id.clone();
            let revision = self.library.read(cx).imported(&id).and_then(|i| i.offer.revision.clone());
            let name = t(cx, if trusted { key::SOURCES_TABLE_CODE_KEEP_OFF } else { key::SOURCES_TABLE_CODE_TRUST });
            cell = cell.child(
                pressable("code", name.clone(), if active { Variant::Outline } else { Variant::Ghost }, Role::Neutral, Size::Sm, cx)
                    .min_w_0()
                    .h(tk.px(24.))
                    .ml(-tk.px(7.))
                    .px(tk.px(6.))
                    .child(state)
                    .when(active, |row| row.child(icon(Icon::ChevronDown.path(), 12., ink)))
                    .on_press(cx.listener(move |grid, _, w, cx| {
                        cx.stop_propagation();
                        grid.trust(&id, revision.as_deref(), w, cx)
                    }))
                    .tip(tip(name)),
            );
        } else {
            cell = cell.child(state);
        }
        cells.push(cell.into_any_element());
        cells.push(self.used_by(table, labels, active, cx).into_any_element());
        if !choose {
            let mut end = h_flex().w_full();
            if active && !table.running && !table.reading {
                let id = table.id.clone();
                let library = self.library.clone();
                let delete = Id::Local(table.id.clone());
                let act =
                    |id, label, glyph: Icon| icon_button(id, t(cx, label), icon(glyph.path(), 14., tk.color.text_3), 28., cx).tipped();
                end = end
                    .child(act("replace", key::SOURCES_TABLE_REPLACE, Icon::FileImport).on_press(move |_, _, cx| {
                        cx.stop_propagation();
                        replace_file(&library, id.clone(), cx)
                    }))
                    .when_some(table.file.clone(), |row, file| {
                        row.child(act("show", key::SOURCES_TABLE_SHOW, Icon::Folder).on_press(move |_, _, cx| {
                            cx.stop_propagation();
                            cx.reveal_path(&file)
                        }))
                    })
                    .child(act("delete", key::SOURCES_TABLE_DELETE, Icon::Trash).on_press(cx.listener(move |grid, _, w, cx| {
                        cx.stop_propagation();
                        grid.confirm(delete.clone(), w, cx)
                    })));
            } else if let Some(day) = labels.date.clone() {
                end = end.child(clipped("date", Text::Hint, day).text_color(tk.color.text_3));
            }
            cells.push(end.into_any_element());
        }
    }

    fn used_by(&self, table: &Table, labels: &Cells, active: bool, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let lib = self.library.read(cx);
        let owner = table.group.and_then(|id| lib.selections.groups().get(id)).and_then(|g| g.game.clone());
        let cell = h_flex().w_full().min_w_0().gap(tk.u(1.5));
        let ink = if table.running || labels.current {
            tk.color.accent.ink
        } else if table.games.is_empty() {
            tk.color.text_4
        } else {
            tk.color.text_2
        };
        let thumb = table
            .games
            .first()
            .filter(|_| !table.running && (table.games.len() > 1 || owner.is_none()))
            .and_then(|game| lib.game(&game.id));
        let usage = h_flex()
            .id("usage")
            .min_w_0()
            .max_w_full()
            .gap(tk.u(1.5))
            .when_some(thumb, |row, game| {
                row.child(picture(labels.usage.clone(), game.thumbnail.clone().map(crate::ui::art::source)).size(18.).decoration())
            })
            .when(table.running || labels.current, |row| row.child(dot(ink, 6., cx)))
            .child(clipped("used", Text::Hint, labels.usage.clone()).min_w_0().text_color(ink));
        let id = Id::Local(table.id.clone());
        let choosing = self.choosing(&id);
        if !choosing && (self.game.is_some() || table.running || table.reading) {
            return cell
                .justify_between()
                .child(usage.tip(tip(labels.hint.clone())))
                .when(self.game.is_some() && active && self.selection.picked.is_empty(), |row| {
                    row.child(keycap("use", t(cx, key::RUN_ENTER), cx))
                });
        }
        if !choosing
            && let Some(game) = owner
            && table.games.len() <= 1
        {
            if labels.current {
                return cell.child(usage.tip(tip(labels.hint.clone())));
            }
            let id = table.id.clone();
            let label = t(cx, key::TABLES_USE_IT);
            return cell.child(
                pressable("use", label.clone(), if active { Variant::Outline } else { Variant::Ghost }, Role::Neutral, Size::Sm, cx)
                    .h(tk.px(24.))
                    .ml(-tk.px(7.))
                    .px(tk.px(6.))
                    .when(active, |row| row.child(text(Text::Hint, label, cx)))
                    .when(!active, |row| row.child(icon(Icon::Minus.path(), 10., tk.color.text_3)))
                    .on_press(cx.listener(move |grid, _, w, cx| {
                        cx.stop_propagation();
                        grid.library
                            .update(cx, |lib, cx| lib.edit_tables(TableAction::Use(game.clone()), std::slice::from_ref(&id), &[], w, cx));
                    }))
                    .tip(tip(labels.hint.clone())),
            );
        }
        let face =
            pressable("games", labels.usage.clone(), if active { Variant::Outline } else { Variant::Ghost }, Role::Neutral, Size::Sm, cx)
                .min_w_0()
                .max_w_full()
                .h(tk.px(24.))
                .ml(-tk.px(7.))
                .px(tk.px(6.))
                .justify_start()
                .child(usage)
                .on_click(|_, _, cx| cx.stop_propagation())
                .when(active, |row| row.child(icon(Icon::ChevronDown.path(), 12., tk.color.text_3)));
        cell.child(self.game_menu(face, Some(id), cx).min_w_0().tip(tip(labels.hint.clone())))
    }
}

fn group_name(g: &Heading, cx: &App) -> SharedString {
    g.name
        .clone()
        .map(SharedString::from)
        .unwrap_or_else(|| t(cx, if g.id == Section::Named { key::PAGE_TABLES_WITH_NAME } else { key::GROUP_NONE }))
}
