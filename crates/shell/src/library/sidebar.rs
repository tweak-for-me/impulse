//! The game list at the left: favorites first (those not installed after them), a filter, `+ ADD`; and the pane's
//! notice before there is a game. Its edge sizes it: free, a rail of thumbnails, or hidden.

use std::{
    collections::HashSet,
    sync::{Arc, Weak},
    time::Duration,
};

use client::{
    Load,
    library::{Game, GameId, Support, by_name},
};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, ObjectFit, Render, Role as Aria, SharedString, Stateful, Task, Window,
    component::{h_flex, input::InputState, scroll::ScrollableElement, v_flex},
    div, img,
    prelude::*,
    px,
};
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{
        Edge, Press, Side, Size, Span, Variant, WithTip, anchor, bar, clipped, control, eyebrow, grip, icon, list_row, panel, pressable,
        text, text_field, tip,
    },
};

use model::Ref;

use super::{GamePicker, Library};
use crate::{
    settings::{Lead, Settings},
    ui::{
        anchor,
        assets::Icon,
        input::{filter_input, slash},
        key,
        text::{failed, t},
    },
};

/// A new install's width.
const WIDTH: f32 = 248.;
/// A rail's cell, square around the thumbnail, and its margins.
const CELL: f32 = 40.;
const RAIL: f32 = CELL + 16.;
const SPAN: Span = Span { min: 200., max: 400., stops: &[0., RAIL] };
/// Numbers for leads have no rail: nothing would be left of a row.
const BARE: Span = Span { stops: &[0.], ..SPAN };
/// A drag moves the edge on every pointer move: the width is written once it rests.
const SETTLE: Duration = Duration::from_millis(300);

/// What other slices mark on the rows.
#[derive(Default, PartialEq)]
pub struct Marks {
    /// The starred games, installed or not.
    pub favorites: HashSet<GameId>,
    pub live: Option<GameId>,
}

type MarksOf = Box<dyn Fn(&App) -> Marks>;
type Touring = Box<dyn Fn(&App) -> bool>;

/// A row as made on input; its number is its place across both sections, before any filter.
enum Entry {
    Game(Arc<Game>),
    /// An index into `away`.
    Away(usize),
}

/// A starred catalog game not installed.
struct Away {
    id: GameId,
    record: Ref,
    name: SharedString,
    /// Lower case, for the filter.
    search: String,
    thumbnail: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Hidden,
    /// The thumbnails alone.
    Rail,
    Open(f32),
}

pub struct Sidebar {
    library: Entity<Library>,
    settings: Entity<Settings>,
    picker: Entity<GamePicker>,
    filter: Entity<InputState>,
    marks_of: MarksOf,
    /// What `marks_of` gave last: the rows are made again only when it changes.
    marks: Marks,
    /// A tour runs: it shows the list open and leaves the user's width as it was.
    touring: Touring,
    /// The starred games the list does not hold, by name; made again only when they or the catalog change.
    away: Vec<Away>,
    /// What `away` was made of: the catalog and the ids, sorted.
    away_of: (Weak<Vec<model::Game>>, Vec<GameId>),
    /// Favorites (those not installed after them), then the rest.
    sections: [Vec<Entry>; 2],
    /// As the user dragged it; the prefs keep it once it rests.
    width: f32,
    /// A width the prefs do not have yet.
    unsaved: bool,
    _save: Task<()>,
}

impl Sidebar {
    /// Whoever owns what `marks` reads calls `remark` when it may have changed.
    pub fn new(
        library: Entity<Library>,
        settings: Entity<Settings>,
        picker: Entity<GamePicker>,
        marks: impl Fn(&App) -> Marks + 'static,
        touring: impl Fn(&App) -> bool + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&library, |sidebar, _, cx| {
            sidebar.relist(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        let (filter, typed) = filter_input(key::LIBRARY_FILTER, window, cx);
        typed.detach();
        let width = settings.read(cx).prefs().sidebar.unwrap_or(WIDTH);
        cx.on_app_quit(|sidebar, cx| {
            sidebar.save(cx);
            async {}
        })
        .detach();
        let mut sidebar = Self {
            library,
            settings,
            picker,
            filter,
            marks: marks(cx),
            marks_of: Box::new(marks),
            touring: Box::new(touring),
            away: Vec::new(),
            away_of: (Weak::new(), Vec::new()),
            sections: Default::default(),
            width,
            unsaved: false,
            _save: Task::ready(()),
        };
        sidebar.relist(cx);
        sidebar
    }

    /// Takes the marks again: new favorites make the rows again, any change redraws them.
    pub fn remark(&mut self, cx: &mut Context<Self>) {
        let marks = (self.marks_of)(cx);
        if marks == self.marks {
            return;
        }
        let relist = marks.favorites != self.marks.favorites;
        self.marks = marks;
        if relist {
            self.relist(cx);
        }
        cx.notify();
    }

    fn relist(&mut self, cx: &App) {
        self.refresh_away(cx);
        let favorites = &self.marks.favorites;
        let games = self.library.read(cx).games().iter().map(|game| Entry::Game(game.clone()));
        let (mut starred, rest): (Vec<_>, Vec<_>) =
            games.partition(|entry| matches!(entry, Entry::Game(game) if favorites.contains(&game.id)));
        starred.extend((0..self.away.len()).map(Entry::Away));
        self.sections = [starred, rest];
    }

    fn search<'a>(&'a self, entry: &'a Entry) -> &'a str {
        match entry {
            Entry::Game(game) => &game.search,
            Entry::Away(at) => &self.away[*at].search,
        }
    }

    /// The width it is drawn at.
    pub fn width(&self, cx: &App) -> f32 {
        match self.shape(cx) {
            Shape::Hidden => 0.,
            Shape::Rail => RAIL,
            Shape::Open(width) => width,
        }
    }

    fn shape(&self, cx: &App) -> Shape {
        let width = self.width;
        if width >= SPAN.min {
            Shape::Open(width.min(SPAN.max))
        } else if (self.touring)(cx) {
            Shape::Open(WIDTH)
        } else if width <= 0. {
            Shape::Hidden
        } else if width == RAIL && self.thumbnails(cx) {
            Shape::Rail
        } else {
            Shape::Open(SPAN.min)
        }
    }

    fn thumbnails(&self, cx: &App) -> bool {
        self.settings.read(cx).prefs().lead == Lead::Thumbnail
    }

    fn resize(&mut self, width: f32, cx: &mut Context<Self>) {
        (self.width, self.unsaved) = (width, true);
        cx.notify();
        self._save = cx.spawn(async move |sidebar, cx| {
            cx.background_executor().timer(SETTLE).await;
            sidebar.update(cx, Self::save).ok();
        });
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.unsaved) {
            let width = self.width;
            self.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.sidebar = Some(width), cx));
        }
    }

    /// Makes `away` again when the starred games the list does not hold, or the catalog, changed.
    fn refresh_away(&mut self, cx: &App) {
        let library = self.library.read(cx);
        let catalog = library.list().ready().map_or_else(Weak::new, |list| Arc::downgrade(&list.catalog));
        let mut ids: Vec<GameId> = self.marks.favorites.iter().filter(|id| library.game(id).is_none()).cloned().collect();
        ids.sort();
        if catalog.ptr_eq(&self.away_of.0) && ids == self.away_of.1 {
            return;
        }
        self.away = library
            .records(&ids)
            .into_iter()
            .map(|record| Away {
                id: GameId::of(&record.id),
                record: record.id.clone(),
                name: record.name.clone().into(),
                search: record.name.to_lowercase(),
                thumbnail: record.thumbnail.clone(),
            })
            .collect();
        self.away.sort_by(|a, b| by_name(&a.search, &b.search));
        self.away_of = (catalog, ids);
    }

    fn game_row(&self, number: usize, game: &Game, rail: bool, cx: &mut Context<Self>) -> AnyElement {
        let warn = tokens(cx).color.warning.ink;
        let (id, name) = (game.id.clone(), SharedString::from(&game.name));
        let row = self
            .row(number, &game.id, name.clone(), game.thumbnail.clone(), game.support == Support::NoTrainer, rail, cx)
            .on_press(cx.listener(move |view, _, _, cx| view.library.update(cx, |library, cx| library.open(id.clone(), cx))));
        if rail {
            return row.tip(tip(name).side(Side::Right)).into_any_element();
        }
        row.when(self.marks.live.as_ref() == Some(&game.id), |row| row.child(live_label(cx)))
            .when(game.support == Support::UpdatePending, |row| row.child(icon(Icon::Warn.path(), 14., warn)))
            .into_any_element()
    }

    fn away_row(&self, number: usize, away: &Away, rail: bool, cx: &mut Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let record = away.record.clone();
        let row = self
            .row(number, &away.id, away.name.clone(), away.thumbnail.clone(), true, rail, cx)
            .on_press(cx.listener(move |view, _, _, cx| view.library.update(cx, |library, cx| library.browse(record.clone(), cx))));
        if rail {
            return row.tip(tip(away.name.clone()).side(Side::Right)).into_any_element();
        }
        row.child(text(Text::Tag, t(cx, key::TRAINER_NOT_INSTALLED), cx).flex_none().text_color(tk.color.text_4)).into_any_element()
    }

    /// A row's mark, lead and name, or on the rail its thumbnail alone; `faint`: no trainer, or not installed.
    #[expect(clippy::too_many_arguments, reason = "a row's game, its look and the list's shape")]
    fn row(
        &self,
        number: usize,
        game: &GameId,
        name: SharedString,
        thumbnail: Option<String>,
        faint: bool,
        rail: bool,
        cx: &App,
    ) -> Stateful<Div> {
        let tk = tokens(cx);
        let current = Some(game) == self.library.read(cx).open_id();
        if rail {
            let row =
                list_row(("game", number), current, cx).size(px(CELL)).flex_none().justify_center().child(thumb(thumbnail, faint, 28., cx));
            return control(row, Aria::Button, name, cx);
        }
        let name_color = match (current, faint) {
            (true, _) => tk.color.accent.ink,
            (false, true) => tk.color.text_4,
            (false, false) => tk.color.text_2,
        };
        let lead = match self.settings.read(cx).prefs().lead {
            Lead::Number => text(Text::Meta, format!("{number:02}"), cx)
                .w(px(22.))
                .flex_none()
                .text_color(if current { tk.color.accent.ink } else { tk.color.text_4 })
                .into_any_element(),
            Lead::Thumbnail => thumb(thumbnail, faint, 22., cx).into_any_element(),
        };
        let row = list_row(("game", number), current, cx)
            .h(px(36.))
            .flex_none()
            .px(tk.u(2.))
            .gap(tk.u(2.5))
            .child(div().w(px(8.)).flex_none().when(current, |cell| cell.child(div().size(px(6.)).flex_none().bg(tk.color.accent.base))))
            .child(lead)
            // 13 px, not the role's 14: a list of names reads tighter.
            .child(
                clipped(("game-name", number), Text::Name, name.clone()).text_size(tk.text(13.)).flex_1().min_w_0().text_color(name_color),
            );
        control(row, Aria::Button, name, cx)
    }

    /// `+ ADD` across the foot, or on the rail its `+` alone.
    fn add(&self, rail: bool, cx: &mut Context<Self>) -> AnyElement {
        const GROUP: &str = "add";
        let tk = tokens(cx);
        let (text_3, text_1) = (tk.color.text_3, tk.color.text_1);
        let press = cx.listener(|view, _, window, cx| view.picker.update(cx, |picker, cx| picker.add(window, cx)));
        let foot = h_flex().h(px(44.)).flex_none().border_t_1().border_color(tk.color.stroke_1);
        let name = t(cx, if rail { key::LIBRARY_ADD_GAME } else { key::LIBRARY_ADD });
        let add = pressable("add", name.clone(), Variant::Ghost, Role::Neutral, Size::Lg, cx)
            .size_full()
            .rounded_none()
            .text_color(text_3)
            .on_press(press);
        if rail {
            // An icon takes no color from its parent: it lights with the face as the caption does.
            let plus = icon(Icon::Plus.path(), 16., text_3).group_hover(GROUP, move |style| style.text_color(text_1));
            let add = add.group(GROUP).child(plus).tip(tip(name).side(Side::Right));
            return foot.child(anchor(anchor::ADD, add)).into_any_element();
        }
        foot.child(anchor(anchor::ADD, add.justify_start().px(tk.u(4.)).child(name))).into_any_element()
    }

    /// The count and the filter over the list.
    fn head(&self, count: usize, cx: &App) -> Div {
        let tk = tokens(cx);
        v_flex()
            .flex_none()
            .child(
                h_flex().h(px(44.)).pl(tk.u(4.)).pr(tk.u(2.5)).justify_between().border_b_1().border_color(tk.color.stroke_1).child(
                    h_flex()
                        .gap(tk.u(1.75))
                        .child(text(Text::Meta, t(cx, key::LIBRARY_GAMES), cx).text_color(tk.color.text_3))
                        .child(text(Text::Meta, "/", cx).text_color(tk.color.text_4))
                        .child(text(Text::Meta, count.to_string(), cx).text_color(tk.color.text_2)),
                ),
            )
            .child(text_field(&self.filter, t(cx, key::LIBRARY_FILTER)).mx(tk.u(3.)).mt(tk.u(2.5)).mb(tk.u(1.5)).leading(slash(cx)))
    }
}

impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shape = self.shape(cx);
        if shape == Shape::Hidden {
            return div().into_any_element();
        }
        let rail = shape == Shape::Rail;
        // The rail has no filter: what was typed waits for the list's return.
        let query = if rail { String::new() } else { self.filter.read(cx).value().to_lowercase() };
        let count = self.library.read(cx).games().len();
        let sectioned = !self.sections[0].is_empty();
        let mut first = 1;
        let mut rows = Vec::new();
        for (title, at) in [(t(cx, key::LIBRARY_FAVORITES), 0), (t(cx, key::LIBRARY_GAMES), 1)] {
            let section = &self.sections[at];
            let shown: Vec<_> = (first..).zip(section).filter(|(_, entry)| self.search(entry).contains(&query)).collect();
            first += section.len();
            if rail && !rows.is_empty() && !shown.is_empty() {
                let tk = tokens(cx);
                rows.push(div().flex_none().w(px(CELL)).my(tk.u(1.5)).border_t_1().border_color(tk.color.stroke_1).into_any_element());
            } else if !rail && sectioned && !shown.is_empty() {
                rows.push(section_title(title, shown.len(), cx).into_any_element());
            }
            rows.extend(shown.into_iter().map(|(number, entry)| match entry {
                Entry::Game(game) => self.game_row(number, game, rail, cx),
                Entry::Away(at) => self.away_row(number, &self.away[*at], rail, cx),
            }));
        }
        let tk = tokens(cx);
        if rows.is_empty() && self.sections.iter().any(|section| !section.is_empty()) {
            rows.push(
                text(Text::Meta, t(cx, key::LIBRARY_NO_MATCH), cx)
                    .px(tk.u(2.))
                    .py(tk.u(2.5))
                    .text_color(tk.color.text_4)
                    .into_any_element(),
            );
        }
        let top = tk.u(if rail { 2.5 } else { 1. });
        // The rail centers its cells whatever the density's margins.
        let list = v_flex().id("games").flex_1().min_h_0().when(rail, |list| list.items_center()).when(!rail, |list| list.px(tk.u(2.)));
        let list = list.pt(top).pb(tk.u(3.)).children(rows).overflow_y_scrollbar();
        let width = self.width(cx);
        bar(Edge::Right, cx)
            .flex()
            .flex_col()
            .w(px(width))
            .flex_none()
            .h_full()
            .when(!rail, |bar| bar.child(self.head(count, cx)))
            .child(list)
            .child(self.add(rail, cx))
            .into_any_element()
    }
}

/// The list's edge, which the page lays over the pane's: dragged, it sizes the list. None while a tour shows the list.
pub fn edge(sidebar: &Entity<Sidebar>, cx: &App) -> Option<impl IntoElement> {
    let this = sidebar.read(cx);
    if (this.touring)(cx) {
        return None;
    }
    let span = if this.thumbnails(cx) { SPAN } else { BARE };
    let sidebar = sidebar.downgrade();
    Some(grip("sidebar-edge", t(cx, key::LIBRARY_RESIZE), this.width(cx), span, move |width, _, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.resize(width, cx)).ok();
    }))
}

/// A game's art, `side` px square: the image rounds its own corners, as a parent's clip is square.
fn thumb(url: Option<String>, faint: bool, side: f32, cx: &App) -> Div {
    let tk = tokens(cx);
    let radius = tk.radius(Radius::Sm);
    div()
        .size(px(side))
        .flex_none()
        .rounded(radius)
        .bg(tk.color.hover)
        .when_some(url, |lead, url| lead.child(img(url).size_full().rounded(radius).object_fit(ObjectFit::Cover).grayscale(faint)))
}

// Still: a loop would redraw the page every frame of a run.
fn live_label(cx: &App) -> impl IntoElement {
    text(Text::Tag, t(cx, key::LIBRARY_LIVE), cx).text_color(tokens(cx).color.accent.ink)
}

fn section_title(title: SharedString, count: usize, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    h_flex()
        .h(px(26.))
        .flex_none()
        .px(tk.u(2.))
        .gap(tk.u(1.75))
        .child(eyebrow(title, cx))
        .child(text(Text::Eyebrow, format!("{count:02}"), cx).text_color(tk.color.text_4))
}

/// The pane before there is a game to open.
pub fn vacant(library: &Library, cx: &App) -> impl IntoElement {
    let (tag, heading, body) = match library.list() {
        Load::Pending => (key::LIBRARY_SCANNING_TAG, t(cx, key::LIBRARY_SCANNING), t(cx, key::LIBRARY_SCANNING_BODY)),
        Load::Failed(failure) => (key::CATALOG_FAILED_TAG, t(cx, key::CATALOG_FAILED), failed(cx, key::CATALOG_FAILED_BODY, failure)),
        Load::Ready(_) => (key::LIBRARY_EMPTY_TAG, t(cx, key::LIBRARY_EMPTY), t(cx, key::LIBRARY_EMPTY_BODY)),
    };
    let tk = tokens(cx);
    panel(cx)
        .flex()
        .flex_col()
        .items_center()
        .gap(tk.u(3.5))
        .px(tk.u(6.))
        .py(tk.u(14.))
        .child(text(Text::Eyebrow, t(cx, tag), cx).text_color(tk.color.text_3))
        .child(text(Text::Title, heading, cx).text_center().text_color(tk.color.text_1))
        .child(text(Text::Body, body, cx).max_w(px(420.)).text_center().text_color(tk.color.text_3))
}
