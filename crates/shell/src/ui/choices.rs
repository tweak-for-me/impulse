//! A list to choose from that a field above drives: the search, the picker's lists, Settings' finds. Each caller keeps
//! its ranking, its frame and what a row does.

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, ScrollHandle, SharedString, Stateful, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        scroll::ScrollableElement,
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use i18n::Key;
use tweak_ui::{
    Text, tokens,
    widgets::{ListBox, clipped, drives_grouped, icon, list_option, menu_head, text, text_field},
};

use super::{input::input, key, text::t};

/// Rows shown at once: the field narrows the rest.
pub const SHOWN: usize = 50;

pub struct Filter {
    pub field: Entity<InputState>,
    /// What the caller's ranking left, by index into its own rows.
    pub shown: Vec<usize>,
    /// Into `shown`: what Enter picks.
    pub selected: usize,
    pub scroll: ScrollHandle,
    _typed: Subscription,
}

/// Where a view keeps its open filter.
pub type Of<V> = fn(&mut V) -> Option<&mut Filter>;

impl Filter {
    /// `changed` runs on each edit; Enter hands `shown[selected]` to `take`.
    pub fn new<V: 'static>(
        name: Key,
        of: Of<V>,
        changed: fn(&mut V, &mut Context<V>),
        take: fn(&mut V, usize, &mut Window, &mut Context<V>),
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Self {
        let (field, relabel) = input(name, window, cx);
        let typed = cx.subscribe_in(&field, window, move |view, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => changed(view, cx),
            InputEvent::PressEnter { .. } => {
                if let Some(index) = of(view).and_then(|filter| filter.shown.get(filter.selected).copied()) {
                    take(view, index, window, cx);
                }
            }
            _ => {}
        });
        Self { field, shown: Vec::new(), selected: 0, scroll: ScrollHandle::new(), _typed: Subscription::join(typed, relabel) }
    }

    /// What the field holds, trimmed and in lower case.
    pub fn query(&self, cx: &App) -> String {
        self.field.read(cx).value().trim().to_lowercase()
    }

    pub fn show(&mut self, mut rows: Vec<usize>) {
        rows.truncate(SHOWN);
        self.shown = rows;
        self.selected = 0;
        self.scroll.scroll_to_item(0);
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.field.update(cx, |field, cx| field.focus(window, cx));
    }

    /// The field, its arrows moving the selection; `heads`: each head's first row, as `drives_grouped` takes them.
    pub fn driving<V: 'static>(&self, caption: SharedString, heads: Vec<usize>, of: Of<V>, cx: &Context<V>) -> impl IntoElement + use<V> {
        let view = cx.weak_entity();
        drives_grouped(
            text_field(&self.field, caption),
            self.shown.len(),
            self.selected,
            Some(self.scroll.clone()),
            heads,
            move |at, _, cx| {
                view.update(cx, |view, cx| {
                    if let Some(filter) = of(view) {
                        filter.selected = at;
                        cx.notify();
                    }
                })
                .ok();
            },
        )
    }
}

pub const CHOICE_HEIGHT: gpui_kit::Pixels = px(32.);

/// A row: its glyph and its name; the caller adds `tags` and `on_activate`.
pub fn choice(id: (&'static str, usize), name: SharedString, glyph: Option<&'static str>, selected: bool, cx: &App) -> Stateful<Div> {
    choice_led(id, name, glyph.map(|glyph| glyph_lead(glyph, cx)), selected, cx)
}

pub fn glyph_lead(glyph: &'static str, cx: &App) -> AnyElement {
    icon(glyph, 14., tokens(cx).color.text_3).into_any_element()
}

/// A `choice` led by what the caller draws: a picture.
pub fn choice_led(id: (&'static str, usize), name: SharedString, lead: Option<AnyElement>, selected: bool, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let label = h_flex()
        .min_w_0()
        .gap(tk.u(2.5))
        .children(lead)
        .child(clipped(("choice-name", id.1), Text::Name, name.clone()).text_color(tk.color.text_2).min_w_0());
    list_option(id, name, selected, cx).h(CHOICE_HEIGHT).flex_none().px(tk.u(2.5)).gap(tk.u(3.)).justify_between().child(label)
}

/// A row's words at its end: `meta` (a count), then `tag`, dimmer.
pub fn tags(meta: Option<SharedString>, tag: SharedString, cx: &App) -> Div {
    let tk = tokens(cx);
    h_flex()
        .flex_none()
        .gap(tk.u(3.))
        .when_some(meta, |tags, meta| tags.child(text(Text::Tag, meta, cx).text_color(tk.color.text_3)))
        .child(text(Text::Tag, tag, cx).text_color(tk.color.text_4))
}

/// `rows` in `area`, the caller's scrolled box, a head before each group's first row (`heads`: that row's place, ascending,
/// as `drives_grouped` takes them).
pub fn grouped(
    area: Stateful<Div>,
    name: SharedString,
    rows: Vec<Stateful<Div>>,
    heads: &[(usize, SharedString)],
    selected: usize,
    cx: &App,
) -> ListBox {
    let mut list = ListBox::new(area, name, Some(selected)).driven();
    let mut heads = heads.iter().peekable();
    for (at, row) in rows.into_iter().enumerate() {
        if let Some((_, head)) = heads.next_if(|(first, _)| *first == at) {
            list = list.child(menu_head(head.clone(), None, cx));
        }
        list = list.rows([row]);
    }
    list
}

/// A dialog list's scrolled box, as high as one gets.
pub fn area(id: &'static str, scroll: &ScrollHandle) -> Stateful<Div> {
    div().id(id).max_h(px(320.)).overflow_y_scroll().track_scroll(scroll).flex().flex_col()
}

/// A filtering dialog's body: what it acts on (`subject`), what it lists (`caption`), the field, then the list, or a line
/// saying a typed filter (`none`) left nothing.
pub fn body(
    subject: Option<AnyElement>,
    caption: Key,
    field: impl IntoElement,
    list: ListBox,
    scroll: &ScrollHandle,
    none: bool,
    cx: &App,
) -> AnyElement {
    let tk = tokens(cx);
    let dim = |key| text(Text::Meta, t(cx, key), cx).text_color(tk.color.text_3);
    v_flex()
        .p(tk.u(4.))
        .gap(tk.u(3.))
        .children(subject)
        .child(dim(caption))
        .child(field)
        .map(|body| match none {
            true => body.child(dim(key::PICKER_NONE)),
            false => body.child(div().relative().child(list).vertical_scrollbar(scroll)),
        })
        .into_any_element()
}
