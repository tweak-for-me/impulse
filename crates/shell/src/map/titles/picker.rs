//! LINK A MAP: which source title the open game is, for its maps. Names only order the list; the user picks.

use std::sync::Arc;

use client::library::{Game, GameId, titles::likeness};
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, ScrollHandle, Stateful, Subscription, Window,
    component::{h_flex, input::InputState, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use model::{Ref, Title};
use tweak_ui::{
    Text, tokens,
    widgets::{DialogHandle, ListBox, Press, clipped, list_option, text as draw_text, text_field},
};

use super::{Titles, TitlesEvent};
use crate::{
    library::Library,
    map::Maps,
    ui::{
        choices::{SHOWN, area},
        dialog::{Kept, show_at, titled},
        input::filter_with,
        key,
        text::{t, text},
    },
};

struct Open {
    game: GameId,
    name: Arc<str>,
    /// Indices into the titles, likest first, and each title's name in lower case for the filter.
    order: Vec<usize>,
    names: Vec<String>,
    /// What the filter leaves of `order`: made when either changes, not per repaint.
    shown: Vec<usize>,
    filter: Entity<InputState>,
    scroll: ScrollHandle,
    _typed: Subscription,
}

impl Open {
    fn narrow(&mut self, typed: &str) {
        let query = typed.trim().to_lowercase();
        let names = &self.names;
        self.shown = self.order.iter().copied().filter(|&at| names.get(at).is_some_and(|name| name.contains(&query))).take(SHOWN).collect();
    }
}

pub struct TitlePicker {
    titles: Entity<Titles>,
    library: Entity<Library>,
    /// What the last dialog showed: it stays for the card's exit, and the next one replaces it.
    open: Option<Open>,
    dialog: Option<DialogHandle>,
}

impl TitlePicker {
    pub fn new(maps: Entity<Maps>, library: Entity<Library>, cx: &mut Context<Self>) -> Self {
        let titles = maps.read(cx).titles().clone();
        cx.subscribe(&titles, |picker, _, _: &TitlesEvent, cx| picker.order(cx)).detach();
        Self { titles, library, open: None, dialog: None }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.dialog.is_open(cx)
    }

    /// Opens for `game`; the sources are asked for their titles again.
    pub fn open(&mut self, game: &Game, window: &mut Window, cx: &mut Context<Self>) {
        let (filter, typed) = filter_with(key::PICKER_FILTER, window, cx, |picker: &mut Self, field, _| {
            if let Some(open) = &mut picker.open {
                open.narrow(&field.value());
            }
        });
        let (game, name) = (game.id.clone(), game.name.clone());
        self.open = Some(Open {
            game,
            name,
            order: Vec::new(),
            names: Vec::new(),
            shown: Vec::new(),
            filter: filter.clone(),
            scroll: ScrollHandle::new(),
            _typed: typed,
        });
        self.dialog = show_at(&filter, titled(key::MAP_LINK_TITLE, None, cx.entity(), cx), window, cx);
        self.order(cx);
        self.titles.update(cx, |titles, cx| titles.refresh(cx));
    }

    fn order(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else { return };
        let all = self.titles.read(cx).all();
        open.order = likeness(&open.name, all.iter().map(|title| title.name.as_str()));
        open.names = all.iter().map(|title| title.name.to_lowercase()).collect();
        let typed = open.filter.read(cx).value();
        open.narrow(&typed);
        cx.notify();
    }

    fn choose(&mut self, title: &Ref, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open.as_ref().filter(|_| self.is_open(cx)) else { return };
        self.library.update(cx, |library, cx| library.set_link(&open.game, title, cx));
        self.dialog.close(window, cx);
    }

    /// A title to pick, with its store and its source.
    fn row(&self, at: usize, title: &Title, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let store = title.stores.first().map_or(String::new(), |id| id.store().to_owned());
        let source = self.titles.read(cx).name(title.id.source()).map(|name| text(cx, name));
        let from = h_flex()
            .flex_none()
            .gap(tk.u(2.))
            .child(draw_text(Text::Meta, store, cx).text_color(tk.color.text_4))
            .children(source.map(|source| draw_text(Text::Meta, source, cx).text_color(tk.color.text_3)));
        let id = title.id.clone();
        list_option(("title", at), title.name.clone(), false, cx)
            .h(px(32.))
            .flex_none()
            .px(tk.u(2.5))
            .gap(tk.u(3.))
            .justify_between()
            .on_activate(cx.listener(move |view, _, window, cx| view.choose(&id, window, cx)))
            .child(clipped(("title-name", at), Text::Name, title.name.clone()).min_w_0().text_color(tk.color.text_2))
            .child(from)
    }
}

impl Render for TitlePicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(open) = self.open.as_ref() else { return div().into_any_element() };
        let tk = tokens(cx);
        let titles = self.titles.read(cx).all();
        let rows: Vec<_> = open.shown.iter().filter_map(|&at| titles.get(at).map(|title| self.row(at, title, cx))).collect();
        let field = text_field(&open.filter, t(cx, key::PICKER_FILTER));
        let list = match rows.is_empty() {
            true => div()
                .py(tk.u(2.))
                .child(draw_text(Text::Hint, t(cx, key::MAP_LINK_EMPTY), cx).text_color(tk.color.text_4))
                .into_any_element(),
            false => div()
                .relative()
                .child(ListBox::new(area("titles", &open.scroll), t(cx, key::MAP_LINK_TITLE), None).rows(rows))
                .vertical_scrollbar(&open.scroll)
                .into_any_element(),
        };
        v_flex()
            .gap(tk.u(3.))
            .child(clipped("link-subject", Text::Name, open.name.clone()).text_color(tk.color.text_2))
            .child(draw_text(Text::Hint, t(cx, key::MAP_LINK_CAPTION), cx).text_color(tk.color.text_3))
            .child(field)
            .child(list)
            .into_any_element()
    }
}
