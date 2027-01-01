//! HELP's dialog: the tours and the wiki's pages in a rail under a search, the page shown beside it. A typed search
//! lists the sections that say it in the pages' place.

use std::collections::HashSet;

use gpui_kit::{
    App, Context, Div, Focusable, IntoElement, Render, ScrollHandle, SharedString, WeakEntity, Window,
    component::{h_flex, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Anchor, Press, Size, Spotted, Variant, anchor, badge, button_with_icon, collapsible, markdown, spot, text},
};
use wiki::{Block, Place};

use super::{
    Help, OpenSettings,
    buttons::Button,
    pages,
    tours::{self, Guided},
};
use crate::ui::{
    choices::{Filter, SHOWN, choice, grouped},
    dialog::{beside, rail},
    key, open_web,
    text::{Texts, t},
};

const BLOCK: Anchor = Anchor::new("help-block");
/// Room for a question in the rail, and a line of an article that still reads.
const RAIL: f32 = 280.;
const ARTICLE: f32 = 680.;

#[derive(Clone, Copy)]
enum Row {
    Tour(&'static Guided),
    Wiki(Place),
}

/// Lives as long as `Help`: an article is read between two looks at the page.
pub(super) struct Manual {
    help: WeakEntity<Help>,
    open: OpenSettings,
    filter: Filter,
    rows: Vec<Row>,
    /// Each head at its first row.
    heads: Vec<(usize, SharedString)>,
    page: usize,
    /// The page's folds open, by their blocks.
    unfolded: HashSet<usize>,
    scroll: ScrollHandle,
    /// The article's child kept at the top until the user scrolls or leaves the search field, where a jump puts the
    /// focus: pictures that load and folds that open move it.
    aim: Option<usize>,
    spotted: Option<Spotted>,
}

impl Manual {
    pub(super) fn new(help: WeakEntity<Help>, open: OpenSettings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = Filter::new(key::HELP_FILTER, |view: &mut Self| Some(&mut view.filter), Self::relist, Self::choose, window, cx);
        Self {
            help,
            open,
            filter,
            rows: Vec::new(),
            heads: Vec::new(),
            page: 0,
            unfolded: HashSet::new(),
            scroll: ScrollHandle::new(),
            aim: None,
            spotted: None,
        }
    }

    /// Each look starts with an empty search, on the page of the last.
    pub(super) fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filter.field.update(cx, |field, cx| field.set_value("", window, cx));
        self.filter.focus(window, cx);
        self.relist(cx);
    }

    pub(super) fn relist(&mut self, cx: &mut Context<Self>) {
        let (query, wiki) = (self.filter.query(cx), pages(cx));
        let places = match query.is_empty() {
            true => (0..wiki.len()).map(|page| Place { page, block: None }).collect(),
            false => wiki::search(cx.global::<Texts>().language().tag, &query),
        };
        self.rows = tours::listed(&query, cx).map(Row::Tour).chain(places.into_iter().map(Row::Wiki)).take(SHOWN).collect();
        self.heads.clear();
        let mut last = "";
        for (at, row) in self.rows.iter().enumerate() {
            let Row::Wiki(place) = row else { continue };
            let page = &wiki[place.page];
            let head = if query.is_empty() { page.group } else { page.title };
            if head != last {
                self.heads.push((at, head.into()));
                last = head;
            }
        }
        self.filter.show((0..self.rows.len()).collect());
        self.point(cx);
        cx.notify();
    }

    /// While the rail lists the pages, the one shown is its current row.
    fn point(&mut self, cx: &App) {
        let shown = |row: &Row| matches!(row, Row::Wiki(place) if place.page == self.page);
        if self.filter.query(cx).is_empty()
            && let Some(at) = self.rows.iter().position(shown)
        {
            self.filter.selected = at;
            let heads = self.heads.iter().filter(|(first, _)| *first <= at).count();
            self.filter.scroll.scroll_to_item(at + heads);
        }
    }

    fn choose(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.filter.selected = at;
        match self.rows.get(at).copied() {
            Some(Row::Tour(guided)) => self.press(Button::Tour(guided), window, cx),
            Some(Row::Wiki(place)) => self.show(place, window, cx),
            None => {}
        }
    }

    pub(super) fn show(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != place.page {
            self.page = place.page;
            self.unfolded.clear();
        }
        self.unfolded.extend(place.block);
        // The page's title stands before its blocks.
        self.aim = place.block.map(|block| block + 1);
        if self.aim.is_none() {
            self.scroll.set_offset(Default::default());
        }
        self.spotted = place.block.map(|block| spot(BLOCK.item(block), window, cx));
        self.point(cx);
        // The link pressed may be gone with its page, and Escape with it.
        self.filter.focus(window, cx);
        cx.notify();
    }

    fn press(&mut self, button: Button, window: &mut Window, cx: &mut Context<Self>) {
        match button {
            Button::Tour(guided) => _ = self.help.update(cx, |help, cx| help.start(guided.tour, window, cx)),
            Button::Settings(tab, ..) => (self.open)(tab, window, cx),
        }
    }

    fn list(&self, cx: &Context<Self>) -> impl IntoElement {
        let filter = &self.filter;
        let rows = self.rows.iter().enumerate().map(|(at, row)| {
            let name = match row {
                Row::Tour(guided) => t(cx, guided.title),
                Row::Wiki(place) => {
                    let page = &pages(cx)[place.page];
                    place.block.map_or(page.title, |block| page.blocks[block].title).into()
                }
            };
            choice(("help-row", at), name, None, at == filter.selected, cx)
                .on_activate(cx.listener(move |view, _, window, cx| view.choose(at, window, cx)))
                .when(matches!(row, Row::Tour(_)), |row| row.child(badge(t(cx, key::HELP_TOUR), Role::Accent).small()))
        });
        let area = div().id("help-list").size_full().overflow_y_scroll().track_scroll(&filter.scroll).flex().flex_col();
        let list = grouped(area, t(cx, key::HELP), rows.collect(), &self.heads, filter.selected, cx);
        div().relative().flex_1().min_h_0().child(list).vertical_scrollbar(&filter.scroll)
    }

    fn block(&self, at: usize, block: &'static Block, cx: &Context<Self>) -> Div {
        let (tk, view) = (tokens(cx), cx.weak_entity());
        let titled = |role| anchor(BLOCK.item(at), text(role, block.title, cx).text_color(tk.color.text_1));
        let id = (pages(cx)[self.page].title, at);
        let body = (!block.body.is_empty()).then(|| {
            let view = view.clone();
            markdown(id, block.body, cx).image_source(|url| wiki::picture(url).into()).on_link_click(move |url, click, window, cx| {
                match wiki::follow(url) {
                    _ if click.is_right_click() => {}
                    Some(place) => _ = view.update(cx, |view, cx| view.show(place, window, cx)),
                    None => open_web(url, cx),
                }
            })
        });
        let buttons = block.notes.iter().filter_map(|note| Button::of(*note)).enumerate().map(|(nth, button)| {
            let (name, glyph) = button.face(cx);
            let face = button_with_icon(("help-button", at * 10 + nth), name, glyph, Variant::Outline, Role::Neutral, Size::Sm, cx);
            face.on_press(cx.listener(move |view, _, window, cx| view.press(button, window, cx)))
        });
        let buttons: Vec<_> = buttons.collect();
        let buttons = (!buttons.is_empty()).then(|| h_flex().flex_wrap().gap(tk.u(2.)).children(buttons));
        let heading = !block.folds && !block.title.is_empty();
        // The room over it is its own: a jump leaves it above the title.
        let column = v_flex().flex_none().w_full().max_w(px(ARTICLE)).gap(tk.u(3.)).pt(tk.u(if heading { 5. } else { 2. }));
        if !block.folds {
            return column.when(heading, |column| column.child(titled(Text::Title))).children(body).children(buttons);
        }
        let fold = collapsible(titled(Text::Name)).fold(id, block.title, self.unfolded.contains(&at), move |open, _, cx| {
            view.update(cx, |view, cx| {
                if open {
                    view.unfolded.insert(at)
                } else {
                    view.unfolded.remove(&at)
                };
                cx.notify();
            })
            .ok();
        });
        column.child(fold.children(body).children(buttons))
    }
}

impl Render for Manual {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (tk, page) = (tokens(cx), &pages(cx)[self.page]);
        let heads = self.heads.iter().map(|&(at, _)| at).collect();
        let field = self.filter.driving(t(cx, key::HELP_FILTER), heads, |view: &mut Self| Some(&mut view.filter), cx);
        let none = self.rows.is_empty().then(|| text(Text::Meta, t(cx, key::HELP_NO_MATCH), cx).text_color(tk.color.text_3).px(tk.u(2.5)));
        let article = v_flex()
            .id("help-article")
            .size_full()
            .items_center()
            .gap(tk.u(2.))
            .px(tk.u(8.))
            .pt(tk.u(5.))
            .pb(tk.u(7.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(text(Text::Headline, page.title, cx).flex_none().w_full().max_w(px(ARTICLE)).text_color(tk.color.text_1))
            .children(page.blocks.iter().enumerate().map(|(at, block)| self.block(at, block, cx)));
        if !self.filter.field.focus_handle(cx).is_focused(window) {
            self.aim = None;
        }
        if let Some(at) = self.aim {
            self.scroll.scroll_to_top_of_item(at);
        }
        let rail = rail(RAIL, cx).child(field).children(none).child(self.list(cx));
        beside(rail, "help-pages", self.page, article, &self.scroll)
            .capture_any_mouse_down(cx.listener(|view, _, _, _| view.aim = None))
            .on_scroll(cx.listener(|view, _, _, _| view.aim = None))
    }
}
