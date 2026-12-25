//! The game list at the left: favorites first (those not installed after them), the hidden games last when asked for,
//! each part in the user's order, a filter, `+ ADD`. Its edge sizes it: free, a rail of thumbnails, or hidden.

mod actions;
mod away;
mod badges;
mod entries;
mod head;
mod order;
mod row;
mod shown;

use std::{
    collections::{HashMap, HashSet},
    sync::Weak,
    time::Duration,
};

use client::library::GameId;
use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, Point, Render, SharedString, Task, Window,
    component::{VirtualListScrollHandle, h_flex, input::InputState},
    div,
    prelude::*,
    px,
};
use model::Ref;
use tweak_ui::{
    Role, tokens,
    widgets::{Edge, Press, Side, Size, Span, Variant, WithTip, anchor, bar, grip, icon, pressable, tip},
};

use super::{GamePicker, Library, RowsChanged};
use crate::{
    settings::{Badges, Lead, Settings},
    ui::{anchor, assets::Icon, input::filter_with, key, redraw_on, text::t},
};
use actions::RowMenu;
pub use actions::{Actions, Favorite};
use away::Away;
use badges::Mark;
use entries::{Entry, Listing};
pub use order::Played;
pub(in crate::library) use order::order;
use shown::Shown;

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
    /// The starred games, installed or not, each with the record it shows as while not listed.
    pub favorites: HashMap<GameId, Option<Ref>>,
    pub hidden: HashSet<GameId>,
    pub played: Played,
    pub live: Option<GameId>,
    /// A run under way, not live yet.
    pub waiting: Option<GameId>,
}

type MarksOf = Box<dyn Fn(&App) -> Marks>;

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
    touring: bool,
    /// The starred games the list does not hold; made again only when they or the catalog change.
    away: Vec<Away>,
    /// What `away` was made of: the catalog and the ids with their records, sorted.
    away_of: (Weak<Vec<model::Game>>, Vec<(GameId, Ref)>),
    /// Favorites (those not installed after them), the rest, then the hidden ones.
    sections: [Vec<Entry>; 3],
    /// Each game's place in `sections`, by its id's hash.
    places: HashMap<u64, usize>,
    /// How the rows show their marks: words only while two or more engines are on.
    look: Badges,
    listing: Listing,
    row_menu: RowMenu,
    query: String,
    shown: Shown,
    scroll: VirtualListScrollHandle,
    /// A starred game's that is not installed, made with the others.
    not_installed: [Mark; 1],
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
        actions: Actions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&library], cx);
        cx.subscribe(&library, |sidebar, _, _: &RowsChanged, cx| sidebar.relist(cx)).detach();
        cx.observe(&settings, |sidebar, _, cx| {
            sidebar.follow_prefs(cx);
            sidebar.reshape(cx);
        })
        .detach();
        let (filter, typed) = filter_with(key::LIBRARY_FILTER, window, cx, |sidebar, filter, cx| {
            sidebar.query = filter.value().to_lowercase();
            sidebar.refilter(cx);
            sidebar.scroll.set_offset(Point::default());
        });
        typed.detach();
        let width = settings.read(cx).prefs().sidebar.unwrap_or(WIDTH);
        let listing = Listing::of(&settings, cx);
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
            touring: false,
            away: Vec::new(),
            away_of: (Weak::new(), Vec::new()),
            sections: Default::default(),
            places: HashMap::new(),
            look: Badges::Text,
            listing,
            row_menu: RowMenu::new(actions),
            query: String::new(),
            shown: Shown::default(),
            scroll: VirtualListScrollHandle::new(),
            not_installed: [Mark { word: SharedString::default(), role: Role::Neutral, framed: true }],
            width,
            unsaved: false,
            _save: Task::ready(()),
        };
        sidebar.relist(cx);
        sidebar
    }

    /// Takes the marks again: new favorites, hidden games or play make the rows again, any change their marks.
    pub fn remark(&mut self, cx: &mut Context<Self>) {
        let marks = (self.marks_of)(cx);
        if marks == self.marks {
            return;
        }
        let was = &self.marks;
        let relist = marks.favorites != was.favorites || marks.hidden != was.hidden || marks.played != was.played;
        self.marks = marks;
        match relist {
            true => self.relist(cx),
            false => self.rebadge(cx),
        }
        cx.notify();
    }

    /// Closes its menus: the page leaves for the game.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.row_menu.close();
        cx.notify();
    }

    pub fn set_touring(&mut self, touring: bool, cx: &mut Context<Self>) {
        self.touring = touring;
        self.reshape(cx);
    }

    /// The open game's place among the rows.
    pub fn place(&self, cx: &App) -> usize {
        let open = self.library.read(cx).open_id().map(gpui_kit::hash);
        open.and_then(|key| self.places.get(&key).copied()).unwrap_or_default()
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
        } else if self.touring {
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
        self.reshape(cx);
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

    /// `+ ADD` across the foot, or on the rail its `+` alone.
    fn add(&self, rail: bool, cx: &mut Context<Self>) -> AnyElement {
        const GROUP: &str = "add";
        let tk = tokens(cx);
        let (text_3, text_1) = (tk.color.text_3, tk.color.text_1);
        let press = cx.listener(|view, _, window, cx| view.picker.update(cx, |picker, cx| picker.add(window, cx)));
        let foot = h_flex().h(px(44.)).flex_none().border_t_1().border_color(tk.color.stroke_1);
        let name = t(cx, if rail { key::LIBRARY_ADD_GAME } else { key::LIBRARY_ADD });
        // An icon takes no color from its parent: it lights with the face as the caption does.
        let plus = icon(Icon::Plus.path(), if rail { 16. } else { 13. }, text_3).group_hover(GROUP, move |style| style.text_color(text_1));
        let add = pressable("add", name.clone(), Variant::Ghost, Role::Neutral, Size::Lg, cx)
            .group(GROUP)
            .size_full()
            .rounded_none()
            .text_color(text_3)
            .on_press(press)
            .child(plus);
        if rail {
            let add = add.tip(tip(name).side(Side::Right));
            return foot.child(anchor(anchor::ADD, add)).into_any_element();
        }
        foot.child(anchor(anchor::ADD, add.justify_start().px(tk.u(4.)).gap(tk.u(2.)).child(name))).into_any_element()
    }
}

impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shape = self.shape(cx);
        if shape == Shape::Hidden {
            return div().into_any_element();
        }
        let rail = shape == Shape::Rail;
        let total = self.library.read(cx).games().len() + self.away.len() - self.shown.left_out;
        let list = self.list(rail, total, cx);
        let matches = self.shown.matches;
        let width = self.width(cx);
        let panel = bar(Edge::Right, cx)
            .id("game-list")
            .flex()
            .flex_col()
            .w(px(width))
            .flex_none()
            .h_full()
            .when(!rail, |bar| bar.child(self.head(matches, total, cx)))
            .child(list)
            .child(self.add(rail, cx));
        self.with_actions(panel, cx).into_any_element()
    }
}

/// The list's edge, which the page lays over the pane's: dragged, it sizes the list. None while a tour shows the list.
pub fn edge(sidebar: &Entity<Sidebar>, cx: &App) -> Option<impl IntoElement> {
    let this = sidebar.read(cx);
    if this.touring {
        return None;
    }
    let span = if this.thumbnails(cx) { SPAN } else { BARE };
    let sidebar = sidebar.downgrade();
    Some(grip("sidebar-edge", t(cx, key::LIBRARY_RESIZE), this.width(cx), span, move |width, _, cx| {
        sidebar.update(cx, |sidebar, cx| sidebar.resize(width, cx)).ok();
    }))
}
