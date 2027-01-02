mod actions;
mod choose;
mod drag;
mod edit;
mod games;
mod rows;
mod selection;
mod toolbar;

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
    sync::Arc,
};

use client::library::{
    GameId,
    tables::{Column, Row, Section, TableList},
};
use gpui_kit::{
    App, Context, Entity, FocusHandle, IntoElement, KeyDownEvent, Modifiers, Render, ScrollStrategy, SharedString, Task,
    UniformListScrollHandle, Window,
    component::{
        input::{InputEvent, InputState},
        scroll::ScrollableElement,
        v_flex,
    },
    hash,
    prelude::*,
    uniform_list,
};
use model::{Ref, discovery::Finder};
use tweak_ui::{
    Text, tokens,
    widgets::{Anchor, DialogHandle, Dismiss, PinnedRows, anchor, rows, text},
};

use super::{Indexed, Library, tables::failed};
use crate::ui::{
    input::filter_with,
    key,
    text::{t, unfolded},
};
use edit::Edit;
use selection::{Id, Selection};

pub struct TablesList {
    library: Entity<Library>,
    scroll: gpui_kit::ScrollHandle,
    edge: Option<(gpui_kit::Pixels, gpui_kit::Pixels)>,
}

impl TablesList {
    pub const ANCHOR: Anchor = Anchor::new("owned-tables");

    pub fn new(library: Entity<Library>, page: &gpui_kit::ScrollHandle, _: &mut Context<Self>) -> Self {
        Self { library, scroll: page.clone(), edge: None }
    }
}

impl Render for TablesList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let library = self.library.clone();
        let grid = window
            .use_keyed_state("owned-tables", cx, |window, cx| Grid::new(library, None, Some(PinnedRows::new(&self.scroll)), window, cx));
        // A short filter result must not pull the search field away from the pointer.
        let page = v_flex()
            .id("table-page")
            .flex_none()
            .min_h(self.scroll.bounds().size.height)
            .child(grid)
            .on_drag_move::<drag::Dragged>(cx.listener(Self::dragged))
            .on_drag_move::<gpui_kit::ExternalPaths>(cx.listener(Self::dragged));
        anchor(Self::ANCHOR, page)
    }
}

struct Grid {
    library: Entity<Library>,
    game: Option<(GameId, String)>,
    dialog: Option<DialogHandle>,
    question: Option<DialogHandle>,
    filter: Entity<InputState>,
    focus: FocusHandle,
    selection: Selection,
    scroll: UniformListScrollHandle,
    page: Option<PinnedRows>,
    labels: Vec<std::cell::OnceCell<rows::Labels>>,
    drop_hint: std::cell::OnceCell<Option<SharedString>>,
    language: u64,
    sort: Column,
    descending: bool,
    query: String,
    count: SharedString,
    folded: HashSet<Section>,
    list: Rc<TableList>,
    packs: HashMap<Ref, (Arc<dyn Finder>, Arc<str>)>,
    edit: Option<Edit>,
    games: Option<games::Games>,
    menu: Option<Id>,
    hovered: Option<Id>,
    progress: Option<SharedString>,
    work: Option<Task<()>>,
}

impl Grid {
    fn new(
        library: Entity<Library>,
        game: Option<(GameId, String)>,
        page: Option<PinnedRows>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = if game.is_some() { key::CHOOSE_FILTER } else { key::TABLES_FILTER };
        let (filter, watch) = filter_with(placeholder, window, cx, |grid, input, cx| {
            grid.folded.clear();
            grid.query = input.value().to_string();
            grid.rebuild(cx);
            grid.reveal(cx);
        });
        watch.detach();
        cx.subscribe_in(&filter, window, |grid, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                grid.enter(window, cx);
            }
        })
        .detach();
        cx.subscribe_in(&library, window, |grid, _, _: &Indexed, window, cx| {
            let previous = grid.selection.position();
            grid.rebuild(cx);
            if let Some(picker) = &mut grid.games {
                picker.refresh(grid.library.read(cx));
            }
            if previous != grid.selection.position() && grid.focus.is_focused(window) {
                grid.reveal(cx);
            }
            cx.notify();
        })
        .detach();
        let mut grid = Self {
            library,
            game,
            dialog: None,
            question: None,
            filter,
            focus: cx.focus_handle(),
            selection: Selection::default(),
            scroll: UniformListScrollHandle::new(),
            page,
            labels: Vec::new(),
            drop_hint: Default::default(),
            language: 0,
            sort: Column::Imported,
            descending: true,
            query: String::new(),
            count: SharedString::default(),
            folded: HashSet::new(),
            list: Rc::default(),
            packs: HashMap::new(),
            edit: None,
            games: None,
            menu: None,
            hovered: None,
            progress: None,
            work: None,
        };
        grid.rebuild(cx);
        grid
    }

    fn rebuild(&mut self, cx: &App) {
        let library = self.library.read(cx);
        self.packs.clear();
        let mut entries = Vec::new();
        if self.game.is_some() {
            for finder in library.finders() {
                for table in finder.tables() {
                    self.packs.insert(table.id.clone(), (finder.clone(), table.name.clone()));
                    entries.push(table.clone());
                }
            }
        }
        let index = library.table_index();
        let mut list = index.list(&self.query, self.sort, self.descending, self.game.as_ref().map(|g| g.1.as_str()), &entries);
        let mut hide = false;
        list.rows.retain_mut(|row| match row {
            Row::Heading(heading) => {
                hide = self.folded.contains(&heading.id);
                heading.folded |= hide;
                true
            }
            _ => !hide,
        });
        let ids = list.rows.iter().map(Id::of).collect();
        self.selection.replace(ids, |id| match id {
            Id::Local(id) => index.get(id).is_some(),
            Id::Plugin(id) => self.packs.contains_key(id),
            Id::Heading(Section::Group(Some(group))) => library.selections.groups().get(*group).is_some(),
            _ => true,
        });
        self.labels = (0..list.rows.len()).map(|_| std::cell::OnceCell::new()).collect();
        self.language = cx.global::<crate::ui::text::Texts>().revision();
        self.count = if self.query.is_empty() {
            list.total.to_string().into()
        } else {
            crate::ui::text::tf(
                cx,
                key::TABLES_OUT_OF,
                &[("count", i18n::Arg::Num(list.matches.len() as f64)), ("total", i18n::Arg::Num(list.total as f64))],
            )
        };
        self.hovered = None;
        self.list = Rc::new(list);
    }

    fn sort_by(&mut self, column: Column, direction: tweak_ui::widgets::Direction, cx: &mut Context<Self>) {
        self.descending = direction == tweak_ui::widgets::Direction::Descending;
        self.sort = column;
        self.rebuild(cx);
        self.reveal(cx);
        cx.notify();
    }

    fn reveal(&self, cx: &App) {
        let at = self.selection.position().unwrap_or(0);
        if let Some(page) = &self.page {
            let height = tokens(cx).px(35.) + gpui_kit::px(1.);
            let start = if at > 0 && matches!(self.list.rows[at - 1], Row::Heading(_)) { at - 1 } else { at };
            page.reveal(height * start as f32, height * (at - start + 1) as f32);
        } else {
            self.scroll.scroll_to_item(at, ScrollStrategy::Nearest);
        }
    }

    fn fold(&mut self, id: &Section, to: Option<bool>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.selection.heading(id) else { return };
        let Row::Heading(group) = &self.list.rows[at] else { return };
        let folded = to.unwrap_or(!group.folded);
        self.selection.focus = Some(Id::Heading(id.clone()));
        self.reveal(cx);
        if group.folded == folded {
            cx.notify();
            return;
        }
        if let Section::Group(group) = id
            && self.query.trim().is_empty()
        {
            self.library.update(cx, |library, cx| library.edit_groups(|groups, _, _| groups.fold(*group, folded), window, cx));
        } else {
            if folded {
                self.folded.insert(id.clone());
            } else {
                self.folded.remove(id);
            }
            self.rebuild(cx);
        }
        cx.notify();
    }

    fn press(&mut self, id: Id, keys: Modifiers, glyph: bool, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.focus.focus(window, cx);
        if let Id::Heading(group) = &id {
            self.fold(group, None, window, cx);
            return;
        }
        if glyph || keys.control || keys.shift || !self.selection.picked.is_empty() {
            self.selection.select(id, keys.shift);
        } else {
            self.selection.focus = Some(id.clone());
            if self.game.is_some() {
                self.use_picks(vec![id], window, cx);
            } else {
                self.menu = Some(id);
            }
        }
        cx.notify();
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.game.is_some() && !self.selection.picked.is_empty() {
            self.use_picks(self.selection.picked.clone(), window, cx);
            return;
        }
        if let Some(id) = self.selection.active().cloned() {
            if self.game.is_none() && id.table().is_some() {
                self.menu = Some(id);
                cx.notify();
            } else {
                self.press(id, Modifiers::default(), false, window, cx);
            }
        }
    }

    fn dismiss(&mut self, _: &Dismiss, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.take().is_some() {
            self.focus.focus(window, cx);
        } else if !self.selection.picked.is_empty() {
            self.selection.clear();
        } else if !self.query.is_empty() {
            self.clear(window, cx);
        } else {
            cx.propagate();
            return;
        }
        cx.notify();
    }

    fn focus_rows(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.selection.focus = self.selection.first().cloned();
        if !down {
            self.selection.navigate("end", false);
        }
        self.hovered = None;
        self.focus.focus(window, cx);
        self.reveal(cx);
        cx.stop_propagation();
        cx.notify();
    }

    fn keys(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let keys = event.keystroke.modifiers;
        if self.edit.is_some() || !self.focus.is_focused(window) {
            return;
        }
        if self.selection.navigate(key, keys.shift) {
            self.reveal(cx);
        } else if keys.control && key == "a" {
            self.select_all();
        } else if let Some(id) = self.selection.active().cloned() {
            match key {
                "space" if id.table().is_some() => self.selection.select(id, keys.shift),
                "enter" | "space" => self.enter(window, cx),
                "left" | "right" => {
                    let Some(group) = self.selection.position().and_then(|at| self.selection.section(at)).cloned() else { return };
                    self.fold(&group, Some(key == "left"), window, cx);
                }
                "f2" => self.rename(id, window, cx),
                "delete" => self.confirm(self.selection.picked.first().cloned().unwrap_or(id), window, cx),
                "menu" => self.menu = Some(id),
                "f10" if keys.shift => self.menu = Some(id),
                _ => return,
            }
        } else {
            return;
        }
        self.hovered = None;
        cx.stop_propagation();
        cx.notify();
    }

    fn select_all(&mut self) {
        self.selection.all(self.list.matches.iter().cloned().map(Id::Local).chain(self.list.pack_matches.iter().cloned().map(Id::Plugin)));
    }

    fn clear(&self, window: &mut Window, cx: &mut App) {
        self.filter.update(cx, |f, cx| f.set_value("", window, cx));
    }
}

impl Render for Grid {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let language = cx.global::<crate::ui::text::Texts>().revision();
        if self.language != language {
            self.rebuild(cx);
        }
        if cx.dragged::<gpui_kit::ExternalPaths>().is_none() {
            self.drop_hint.take();
        }
        let choose = self.game.is_some();
        let mut body = v_flex()
            .id("tables-grid")
            .min_w_0()
            .role(if choose { gpui_kit::Role::ListBox } else { gpui_kit::Role::Table })
            .aria_label(t(cx, if choose { key::PAGE_TABLES_YOURS } else { key::PAGE_TABLES }))
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::dismiss))
            .on_key_down(cx.listener(Self::keys))
            .on_drop(cx.listener(|grid, paths: &gpui_kit::ExternalPaths, window, cx| {
                if let Some((game, _)) = &grid.game {
                    let Some(source) = crate::drop::table_source(paths.paths(), grid.library.read(cx).import_kinds()) else { return };
                    crate::ui::dialog::Kept::close(&grid.dialog, window, cx);
                    grid.library.update(cx, |lib, cx| {
                        lib.import_files(source, paths.paths().to_vec(), client::library::ImportInto::Game(game.clone()), cx)
                    });
                } else {
                    grid.drop_paths(paths, None, cx);
                }
                cx.stop_propagation();
            }))
            .when(choose, |body| body.flex_1().min_h_0());
        let mut toolbar = self.toolbar(cx);
        if !choose && !self.selection.picked.is_empty() && tweak_ui::motion::full(cx) {
            toolbar = toolbar.opacity(tweak_ui::motion::fade_in("bulk-picks", window, cx));
        }
        let tk = tokens(cx);
        let mut head = v_flex().flex_none().child(toolbar);
        if let Some(label) = self.progress.clone() {
            head = head.child(text(Text::Hint, label, cx).text_color(tk.color.text_3));
        }
        let count = self.list.rows.len();
        if count > 0 {
            head = head.child(self.columns(cx));
        }
        if let Some(edit) = self.edit.as_ref().filter(|edit| edit.id.is_none()) {
            head = head.child(self.editor(edit, cx));
        }
        if count == 0 {
            let empty = self.empty(cx);
            body = match &self.page {
                Some(page) => body.child(page.section(head, empty)),
                None => body.child(head).child(empty),
            };
        } else {
            let plan = self.list.clone();
            if let Some(page) = &self.page {
                let keys = plan.clone();
                let key = move |at: usize, _: &App| hash(&Id::of(&keys.rows[at])).into();
                let row = cx.processor(move |grid, at: usize, window, cx| grid.row(at, &plan.rows[at], window, cx));
                body = body.child(page.section(head, rows().flush().uniform("table-rows", count, tk.px(35.), key, row)));
            } else {
                let list = uniform_list(
                    "choose-tables",
                    count,
                    cx.processor(move |grid, range: Range<usize>, window, cx| {
                        range.map(|at| grid.row(at, &plan.rows[at], window, cx).into_any_element()).collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.scroll)
                .size_full();
                body = body.child(head).child(v_flex().relative().flex_1().min_h_0().child(list).vertical_scrollbar(&self.scroll));
            }
        }
        if choose {
            body = body.child(self.footer(cx));
        }
        body
    }
}

fn matched(name: &str, query: &str) -> Option<Range<usize>> {
    let query = query.trim().to_lowercase();
    let at = (!query.is_empty()).then(|| name.to_lowercase().find(&query))??;
    unfolded(name, at..at + query.len())
}

#[cfg(test)]
mod tests {
    use super::matched;

    #[test]
    fn the_name_highlight_is_in_the_original_text_not_the_folded_copy() {
        let name = "İstanbul: Édition";
        assert_eq!(&name[matched(name, " ÉDI ").unwrap()], "Édi");
        assert_eq!(&name[matched(name, "i").unwrap()], "İ");
        assert_eq!(matched(name, "   "), None);
        assert_eq!(matched(name, "file.ct"), None);
    }
}
