//! A plugin's part in its place: whose it is, what it drew last, and what to do once it fails. The place gives it room;
//! the head, the edge and the words of a failure are the same everywhere.

use gpui_kit::{
    App, Context, Div, Entity, EventEmitter, Hsla, IntoElement, Render, SharedString, Window,
    base::Align,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use model::extensions::Slot;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Item, Menu, Press, Size, Variant, button, clipped, icon, icon_button, panel, text},
};

use super::mount::{Mount, Trouble};
use crate::ui::{
    Credit,
    assets::Icon,
    key,
    text::{clock, t, tf},
};

const HEAD: f32 = 34.;

/// What a part's own controls ask: the page answers.
#[derive(Clone)]
pub enum Ask {
    /// Its plugin in Settings: what adds it, or why it failed.
    Why,
    /// Impulse's own in its place.
    Own,
    Off,
    /// To the other side of this neighbour.
    Past(SharedString, Side),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Before,
    After,
}

/// Its view is on the screen for the first time.
pub struct Seen;

impl EventEmitter<Ask> for Mount {}
impl EventEmitter<Seen> for Mount {}

#[derive(Clone)]
pub struct Part {
    /// Its qualified id.
    pub id: SharedString,
    pub title: SharedString,
    pub credit: Credit,
    pub mount: Entity<Mount>,
    slot: Slot,
    trouble: Option<Trouble>,
    /// Who stands before and after it.
    beside: [Option<SharedString>; 2],
}

impl Part {
    /// None while it has nothing to show, not even a failure.
    pub fn of(id: &str, mount: &Entity<Mount>, cx: &App) -> Option<Self> {
        let here = mount.read(cx);
        let trouble = here.trouble();
        (here.panel().is_some() || trouble.is_some()).then(|| Self {
            id: id.to_owned().into(),
            title: here.item.title.clone().into(),
            credit: here.credit.clone(),
            mount: mount.clone(),
            slot: here.item.slot,
            trouble,
            beside: [None, None],
        })
    }

    /// `parts` in the order they show: each is told who it can change places with.
    pub fn line_up(parts: &mut [Self]) {
        let ids: Vec<_> = parts.iter().map(|part| part.id.clone()).collect();
        for (at, part) in parts.iter_mut().enumerate() {
            part.beside = [at.checked_sub(1), Some(at + 1)].map(|at| ids.get(at?).cloned());
        }
    }

    /// On the page: its head, then what it draws.
    pub fn card(&self, cx: &App) -> Div {
        let tk = tokens(cx);
        let edge = self.trouble.map(|trouble| trouble.tone(cx).0);
        let body = v_flex().flex_1().min_w_0().px(tk.u(4.)).py(tk.u(3.5)).child(self.mount.clone());
        panel(cx).flex().flex_col().min_w_0().when_some(edge, |card, edge| card.border_color(edge)).child(self.head(cx)).child(body)
    }

    fn head(&self, cx: &App) -> Div {
        let tk = tokens(cx);
        // In the place of Impulse's own, whose it is stands in words.
        let title = if self.slot.replacement() { self.credit.of(&self.title, cx) } else { self.title.clone() };
        h_flex()
            .h(tk.px(HEAD))
            .flex_none()
            .pl(tk.u(3.))
            .pr(tk.u(1.))
            .gap(tk.u(2.))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .child(self.credit.picture(16.))
            .child(clipped("title", Text::Eyebrow, title).flex_1().min_w_0().text_color(tk.color.text_2))
            .child(self.menu(cx))
    }

    /// Its `...`: what adds it, its place, the way to turn it off.
    pub fn menu(&self, cx: &App) -> impl IntoElement + use<> {
        let name = tf(cx, key::PLUGINS_PART_MENU, &[("part", Arg::Str(&self.title))]);
        let (id, label) = (self.id.clone(), name.clone());
        let trigger = move |_: bool, cx: &App| {
            icon_button(id.clone(), label.clone(), icon(Icon::More.path(), 14., tokens(cx).color.text_3), 28., cx).occlude()
        };
        let part = self.clone();
        Menu::new(name, trigger, move |cx: &App| part.items(cx)).align(Align::End).width(px(240.))
    }

    fn items(&self, cx: &App) -> Vec<Item> {
        let ask = |item: Item, ask: Ask| {
            let mount = self.mount.downgrade();
            item.on_pick(move |_, cx| _ = mount.update(cx, |_, cx| cx.emit(ask.clone())))
        };
        let mut items = vec![ask(self.credit.item(self.credit.name.clone()).group(t(cx, key::PLUGINS_PART_BY)), Ask::Why)];
        if self.slot.replacement() {
            items.push(ask(Item::new(t(cx, key::PLUGINS_USE_OWN)).icon(Icon::Undo.path()).rule(), Ask::Own));
            return items;
        }
        let way = |caption, glyph: Icon, other: &Option<SharedString>, side| {
            let item = Item::new(tf(cx, caption, &[("name", Arg::Str(&self.title))])).icon(glyph.path());
            match other {
                Some(other) => ask(item, Ask::Past(other.clone(), side)),
                None => item.disabled(true),
            }
        };
        let [before, after] = &self.beside;
        if before.is_some() || after.is_some() {
            items.push(way(key::PLUGINS_MOVE_UP, Icon::Up, before, Side::Before).rule());
            items.push(way(key::PLUGINS_MOVE_DOWN, Icon::Down, after, Side::After));
        }
        items.push(ask(Item::new(t(cx, key::PLUGINS_TURN_OFF)).icon(Icon::EyeOff.path()).rule(), Ask::Off));
        items
    }
}

impl Trouble {
    /// The edge and the ink: a warning while an earlier view stays.
    fn tone(&self, cx: &App) -> (Hsla, Hsla) {
        let color = tokens(cx).color;
        let tone = if self.shown.is_some() { color.warning } else { color.danger };
        (tone.edge, tone.ink)
    }

    fn words(&self, own: bool, cx: &App) -> [SharedString; 2] {
        let at = |key, at| tf(cx, key, &[("time", Arg::Str(&clock(at)))]);
        let (title, hint) = match (self.shown, self.late) {
            (Some(shown), late) => {
                let hint = if late { key::PLUGINS_PART_OLD_LATE } else { key::PLUGINS_PART_OLD_FAILED };
                (at(key::PLUGINS_PART_OLD, shown), t(cx, hint))
            }
            (None, late) => {
                let title = if late { key::PLUGINS_PART_LATE } else { key::PLUGINS_PART_FAILED };
                (t(cx, title), at(if own { key::PLUGINS_PART_AT_OWN } else { key::PLUGINS_PART_AT }, self.at))
            }
        };
        [title, hint]
    }
}

impl Mount {
    /// What went wrong, in place of a view or under the last one.
    fn told(&self, trouble: Trouble, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (own, stale) = (self.item.slot.replacement(), trouble.shown.is_some());
        let [title, hint] = trouble.words(own, cx);
        let head = h_flex()
            .gap(tk.u(2.))
            .child(icon(Icon::Warn.path(), 14., trouble.tone(cx).1))
            .child(text(Text::Name, title, cx).min_w_0().text_color(tk.color.text_1));
        let again = |variant, role, size| {
            button("again", t(cx, key::PLUGINS_TRY_AGAIN), variant, role, size, cx).on_press(cx.listener(|mount, _, _, cx| mount.retry(cx)))
        };
        let asks = |id, caption, ask: Ask, variant, size| {
            button(id, t(cx, caption), variant, Role::Neutral, size, cx).on_press(cx.listener(move |_, _, _, cx| cx.emit(ask.clone())))
        };
        let actions = match stale {
            true => h_flex().gap(tk.u(2.)).pt(tk.u(1.)).child(again(Variant::Outline, Role::Neutral, Size::Sm)).child(asks(
                "why",
                key::PLUGINS_SEE_WHY,
                Ask::Why,
                Variant::Ghost,
                Size::Sm,
            )),
            false => {
                let (caption, ask) = if own { (key::PLUGINS_USE_OWN, Ask::Own) } else { (key::PLUGINS_SEE_WHY, Ask::Why) };
                v_flex()
                    .gap(tk.u(2.))
                    .pt(tk.u(1.5))
                    .child(again(Variant::Solid, Role::Accent, Size::Md).w_full())
                    .child(asks("other", caption, ask, Variant::Outline, Size::Md).w_full())
            }
        };
        v_flex()
            .flex_1()
            .justify_center()
            .gap(tk.u(2.))
            .child(head)
            .child(text(Text::Hint, hint, cx).text_color(tk.color.text_2))
            .child(actions)
    }
}

impl Render for Mount {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.panel();
        if shown.is_some() {
            self.note_seen(cx);
        }
        let body = v_flex().size_full().min_w_0();
        let Some(trouble) = self.trouble() else { return body.children(shown) };
        let last = shown.map(|panel| div().w_full().opacity(0.5).child(panel));
        // A line has no room for more: its plugin's page in Settings says it.
        let told = (self.item.slot != Slot::Status).then(|| self.told(trouble, cx));
        body.gap(tokens(cx).u(3.5)).children(last).children(told)
    }
}
