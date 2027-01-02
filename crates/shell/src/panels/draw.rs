//! The widgets of a view, each by the kit: the plugin says what it is, the theme how it looks.

use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Hsla, ImageSource, IntoElement, ObjectFit, ParentElement, SharedString, Styled, Window, div,
    img, prelude::*, relative,
};
use model::panels::{Align, Flow, Glyph, Group, Length, Look, Role, RowId, Sizing, Tone};
use tweak_ui::{
    Role as Ink, Text, tokens,
    widgets::{
        Badge, Card, Divider, Empty, PictureTile, Press, Size, Variant, WithTip, badge, button, button_with_icon, callout, card, divider,
        empty, icon, icon_button, picture as framed, progress, scroll_area, spinner, stat, strict_markdown, styled, tip,
    },
};

use super::{
    Panel, Space,
    page::{ButtonFace, Drawn, EmptyFace, Face, Pressed},
};
use crate::ui::{assets::Icon, key, text::t};

/// Where a node is drawn: what the boxes around it leave to it.
#[derive(Clone)]
pub(super) struct At {
    pub flow: Flow,
    /// Across the flow each is as wide as the box.
    spread: bool,
    pub space: Space,
    pub row: Option<Row>,
}

/// The list's row it is in.
#[derive(Clone)]
pub(super) struct Row {
    pub list: SharedString,
    pub id: RowId,
    /// The chosen one.
    pub leads: bool,
}

impl At {
    pub fn root(space: Space) -> Self {
        Self { flow: Flow::Column, spread: true, space, row: None }
    }

    pub fn row(space: Space, row: Row) -> Self {
        Self { flow: Flow::Column, spread: true, space, row: Some(row) }
    }

    pub fn id(&self) -> Option<&RowId> {
        self.row.as_ref().map(|row| &row.id)
    }

    fn inside(&self, group: &Group) -> Self {
        Self { flow: group.flow, spread: group.align == Align::Spread, ..self.clone() }
    }
}

pub(super) fn busy(cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    spinner(Icon::Loader.path(), 18., tk.color.info.ink, cx).absolute().top(tk.u(2.)).right(tk.u(2.))
}

pub(super) fn ink(tone: Tone, normal: Hsla, cx: &App) -> Hsla {
    let c = &tokens(cx).color;
    match tone {
        Tone::Normal => normal,
        Tone::Quiet => c.text_3,
        Tone::Accent => c.accent.ink,
        Tone::Good => c.success.ink,
        Tone::Warning => c.warning.ink,
        Tone::Bad => c.danger.ink,
    }
}

pub(super) fn role(tone: Tone) -> Ink {
    match tone {
        Tone::Normal | Tone::Quiet => Ink::Neutral,
        Tone::Accent => Ink::Accent,
        Tone::Good => Ink::Success,
        Tone::Warning => Ink::Warning,
        Tone::Bad => Ink::Danger,
    }
}

/// What can be one button as a whole.
pub(super) trait Pressable: StatefulInteractiveElement + ParentElement + WithTip + IntoElement + 'static {
    fn pressed(self, disabled: bool, tell: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}

impl Pressable for Card {
    fn pressed(self, disabled: bool, tell: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        if disabled { self } else { self.on_press(tell) }
    }
}

impl Pressable for PictureTile {
    fn pressed(self, disabled: bool, tell: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.disabled(disabled).on_press(tell)
    }
}

/// A list's row: `control` made it one.
impl Pressable for gpui_kit::Stateful<Div> {
    fn pressed(self, disabled: bool, tell: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.when(!disabled, |row| row.cursor_pointer()).on_press_unless(disabled, tell)
    }
}

/// What a view says of its size, over what its kind takes by itself.
pub(super) fn sized<E: Styled>(element: E, size: Sizing, wide: bool, at: &At, cx: &App) -> E {
    let near = |n: f32| tokens(cx).px(n);
    let row = matches!(at.flow, Flow::Row | Flow::Wrap);
    let width = size.width.unwrap_or(if wide { Length::Fill } else { Length::Fit });
    let element = match width {
        Length::Fill if row => element.flex_1().min_w_0(),
        Length::Fill => element.w_full().min_w_0(),
        Length::Fit if row => element.flex_none().max_w_full(),
        Length::Fit if at.spread => element.max_w_full().self_start(),
        Length::Fit => element.max_w_full(),
        Length::Px(width) => element.w(near(width)).max_w_full().flex_none(),
        Length::Part(part) => element.w(relative(part)).flex_none(),
    };
    match size.height {
        None | Some(Length::Fit) => element,
        Some(Length::Fill) if row => element.h_full(),
        Some(Length::Fill) => element.flex_1().min_h_0(),
        Some(Length::Px(height)) => element.h(near(height)),
        Some(Length::Part(part)) => element.h(relative(part)),
    }
}

impl Panel {
    pub(super) fn draw(&mut self, node: &Drawn, at: At, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (key, size) = (node.key.clone(), node.size);
        match &node.face {
            Face::Group(group, nodes) => {
                let inner = at.inside(group);
                let children = nodes.iter().map(|node| self.draw(node, inner.clone(), window, cx)).collect();
                self.group(key, size, *group, children, at, cx)
            }
            Face::Card { nodes, gap, press, selected } => {
                let inner = At { flow: Flow::Column, spread: true, ..at.clone() };
                let body: Vec<_> = nodes.iter().map(|node| self.draw(node, inner.clone(), window, cx)).collect();
                let name = node.words().unwrap_or_default();
                let card = card(key.clone(), name).selected(*selected).gap(tokens(cx).u(gap / 4.)).children(body);
                let card = sized(card, size, true, &at, cx);
                match press {
                    Some(press) => self.pressed(card, &key, press, &at, window, cx),
                    None => card.into_any_element(),
                }
            }
            Face::List => self.list(key, size, at, window, cx),
            Face::Space => div().flex_1().into_any_element(),
            Face::Divider(label) => {
                let standing = matches!(at.flow, Flow::Row | Flow::Wrap);
                let divider = if standing { divider().standing() } else { divider() };
                divider.when_some(label.clone(), Divider::label).into_any_element()
            }
            Face::Text { text: words, role, tone, lines, align } => {
                let words = said(words.clone(), *role, *tone, *lines, cx);
                let words = match align {
                    Align::Center => words.text_center(),
                    Align::End => words.text_right(),
                    _ => words,
                };
                sized(words, size, false, &at, cx).into_any_element()
            }
            Face::Stat { label, value, line, tone } => {
                let stat = stat(label.clone(), value.clone()).tone(role(*tone));
                let stat = if *line { stat.line() } else { stat };
                sized(stat, size, *line, &at, cx).into_any_element()
            }
            Face::Markdown(source) => sized(strict_markdown(key, source.clone(), |_| None, cx), size, true, &at, cx).into_any_element(),
            Face::Picture { picture, alt, ratio, whole, plain } => {
                let found = (self.pictures)(picture, cx);
                match ratio.filter(|_| !whole && !plain) {
                    Some(ratio) => sized(framed(alt.clone(), found).ratio(ratio), size, true, &at, cx)
                        .when(at.flow == Flow::Column && size.height.is_none(), |cover| cover.min_h_0().flex_shrink_1())
                        .into_any_element(),
                    None => sized(bare(alt.clone(), found, *ratio, *whole), size, true, &at, cx).into_any_element(),
                }
            }
            Face::Icon { glyph, tone, alt } => {
                let tk = tokens(cx);
                let glyph = icon(path(*glyph), 16., ink(*tone, tk.color.text_2, cx)).flex_none();
                let face = div().id(key).flex_none().child(glyph);
                match alt {
                    Some(alt) => face.aria_label(alt.clone()).tip(tip(alt.clone())).into_any_element(),
                    None => face.into_any_element(),
                }
            }
            Face::Badge { label, tone, outline, icon } => {
                let badge = badge(label.clone(), role(*tone));
                let badge = if *outline { badge.outline(icon.map(path)) } else { badge.when_some(icon.map(path), Badge::glyph) };
                badge.flex_none().into_any_element()
            }
            Face::Progress { label, value, number } => measure(key, size, label.clone(), *value, *number, &at, cx),
            Face::Empty(empty) => sized(self.empty(&key, empty, &at, window, cx), size, true, &at, cx).into_any_element(),
            Face::Callout { tone, title, text, button } => {
                let role = if *tone == Tone::Normal { Ink::Info } else { role(*tone) };
                let (lead, rest) = match title {
                    Some(title) => (title.clone(), text.clone()),
                    None => (text.clone().unwrap_or_default(), None),
                };
                let action = button.as_ref().map(|button| self.button(format!("{key}-action").into(), button, false, &at, window, cx));
                let box_ =
                    callout(role, lead).when_some(rest, |box_, text| box_.description(text)).when_some(action, |box_, a| box_.action(a));
                sized(box_, size, true, &at, cx).into_any_element()
            }
            Face::Tile(tile) => {
                let drawn = sized(tile.draw(key.clone(), &self.pictures, None, cx), size, true, &at, cx);
                match &tile.press {
                    Some(press) => self.pressed(drawn, &key, press, &at, window, cx),
                    None => drawn.into_any_element(),
                }
            }
            Face::Button(face) => {
                let button = self.button(key, face, face.look == Look::Main, &at, window, cx);
                match size.width {
                    None | Some(Length::Fit) => div().flex_none().when(at.spread, Styled::self_start).child(button).into_any_element(),
                    _ => sized(div(), size, false, &at, cx).child(button).into_any_element(),
                }
            }
            Face::Control(control) => self.control(key, control, size, at, window, cx),
        }
    }

    fn group(
        &mut self,
        key: SharedString,
        size: Sizing,
        group: Group,
        children: Vec<AnyElement>,
        at: At,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let stack = group.flow == Flow::Stack;
        let tk = tokens(cx);
        let (gap, [tall, wide]) = (tk.u(group.gap / 4.), group.pad.map(|pad| tk.u(pad / 4.)));
        let ground = tk.stage.base;
        let (along, across) = match group.flow {
            Flow::Column => (group.stand, group.align),
            _ => (group.align, group.stand),
        };
        let lay = |element: Div| {
            let element = match group.flow {
                Flow::Column => element.flex().flex_col(),
                Flow::Row => element.flex().flex_row(),
                Flow::Wrap => element.flex().flex_row().flex_wrap(),
                Flow::Stack => {
                    return element.relative().children(children.into_iter().map(|child| div().absolute().inset_0().flex().child(child)));
                }
            };
            let element = match along {
                Align::Start => element.justify_start(),
                Align::Center => element.justify_center(),
                Align::End => element.justify_end(),
                Align::Spread => element.justify_between(),
            };
            let element = match across {
                Align::Start => element.items_start(),
                Align::Center => element.items_center(),
                Align::End => element.items_end(),
                Align::Spread => element,
            };
            element.gap(gap).children(children)
        };
        let shade = |element: Div| {
            let fade =
                gpui_kit::linear_gradient(0., gpui_kit::linear_color_stop(ground, 0.), gpui_kit::linear_color_stop(ground.opacity(0.), 1.));
            if group.shade { element.bg(fade) } else { element }
        };
        let body = shade(lay(div()).px(wide).py(tall).min_w_0());
        if group.scroll {
            let area = scroll_area(key).child(body.w_full());
            return sized(area, Sizing { height: size.height.or(Some(Length::Fill)), ..size }, true, &at, cx).into_any_element();
        }
        sized(body, size, !stack || size.width.is_none(), &at, cx)
            .when(at.flow == Flow::Row && size.height.is_none(), Styled::max_h_full)
            .into_any_element()
    }

    /// The whole of `face` is one button, found by the arrows.
    pub(super) fn pressed<E: Pressable>(
        &mut self,
        face: E,
        key: &SharedString,
        press: &Pressed,
        at: &At,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (revision, row) = (self.page.revision, at.id().cloned());
        let (told, disabled) = (press.clone(), press.disabled);
        let tell = cx.listener(move |panel, _: &ClickEvent, _, cx| panel.press(&told, row.as_ref(), revision, cx));
        let face = if disabled { face } else { self.reachable(face, at, key, "stop", window, cx) };
        explained(face.pressed(disabled, tell), press.reason.clone().filter(|_| disabled))
    }

    pub(super) fn reachable<E: StatefulInteractiveElement + ParentElement>(
        &mut self,
        face: E,
        at: &At,
        key: &SharedString,
        part: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> E {
        let focus = self.stop(at, key, part, window, cx);
        self.reach.stop(face.track_focus(&focus), &focus)
    }

    pub(super) fn button(
        &mut self,
        key: SharedString,
        face: &ButtonFace,
        prominent: bool,
        at: &At,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (variant, role) = match (face.look, face.bad) {
            (Look::Main, false) => (Variant::Solid, Ink::Accent),
            (Look::Main, true) => (Variant::Solid, Ink::Danger),
            (Look::Usual, false) => (Variant::Outline, Ink::Neutral),
            (Look::Usual, true) => (Variant::Outline, Ink::Danger),
            (Look::Quiet, false) => (Variant::Ghost, Ink::Neutral),
            (Look::Quiet, true) => (Variant::Ghost, Ink::Danger),
        };
        let size = match at.space {
            Space::Line => Size::Sm,
            Space::Whole if self.is_large() && prominent => Size::Lg,
            _ => Size::Md,
        };
        let (revision, row, told) = (self.page.revision, at.id().cloned(), face.press.clone());
        let disabled = told.disabled || face.busy;
        let id = key.clone();
        let drawn = match (&face.label, face.icon) {
            (Some(label), Some(glyph)) => button_with_icon(key, label.clone(), path(glyph), variant, role, size, cx),
            (Some(label), None) => button(key, label.clone(), variant, role, size, cx),
            (None, glyph) => {
                let tk = tokens(cx);
                let side = tk.character.controls[size as usize].height;
                let glyph = icon(glyph.map_or(Icon::More.path(), path), 16., ink(Tone::Normal, tk.color.text_2, cx));
                icon_button(key, face.name.clone(), glyph, side, cx)
            }
        };
        let drawn = drawn
            .when(!disabled, |drawn| self.reachable(drawn, at, &id, "stop", window, cx))
            .when(face.busy, |button| button.child(spinner(Icon::Loader.path(), 14., tokens(cx).color.text_2, cx)))
            .on_press_unless(disabled, cx.listener(move |panel, _, _, cx| panel.press(&told, row.as_ref(), revision, cx)));
        explained(drawn, face.press.reason.clone().filter(|_| disabled))
    }

    pub(super) fn empty(&mut self, key: &SharedString, face: &EmptyFace, at: &At, window: &mut Window, cx: &mut Context<Self>) -> Empty {
        let buttons = face.buttons.iter().enumerate();
        let buttons: Vec<_> =
            buttons.map(|(i, button)| self.button(format!("{key}-action-{i}").into(), button, true, at, window, cx)).collect();
        let glyph = face.icon.map_or(Icon::Folder.path(), path);
        let empty = empty(glyph, face.title.clone()).justify_center().when_some(face.text.clone(), Empty::text);
        buttons.into_iter().fold(empty, Empty::action)
    }
}

fn measure(
    key: SharedString,
    size: Sizing,
    label: Option<SharedString>,
    value: Option<f32>,
    number: bool,
    at: &At,
    cx: &App,
) -> AnyElement {
    let tk = tokens(cx);
    let words = label.clone().map(|label| said(label, Role::Hint, Tone::Normal, 1, cx));
    let line = div().flex().items_center().gap(tk.u(3.));
    let Some(value) = value else {
        let line = line.child(spinner(Icon::Loader.path(), 14., tk.color.accent.ink, cx)).children(words);
        return sized(line, size, true, at, cx).into_any_element();
    };
    let end = match (number, value >= 1.) {
        (true, true) => Some(icon(Icon::Check.path(), 14., tk.color.success.ink).into_any_element()),
        (true, false) => Some(said(format!("{:.0}%", value * 100.).into(), Role::Code, Tone::Normal, 1, cx).into_any_element()),
        _ => None,
    };
    let name = label.unwrap_or_else(|| t(cx, key::PLUGINS_PROGRESS));
    let bar = progress(key, name, value).thin().flex_1().min_w_0();
    sized(line.children(words).child(bar).children(end), size, true, at, cx).into_any_element()
}

/// A picture that is the ground of what lies on it: no frame, and nothing where there is none.
fn bare(name: SharedString, source: Option<ImageSource>, ratio: Option<f32>, whole: bool) -> gpui_kit::Stateful<Div> {
    let fit = if whole { ObjectFit::Contain } else { ObjectFit::Cover };
    let frame = div().id(name.clone()).role(gpui_kit::Role::Image).aria_label(name).relative().overflow_hidden();
    let frame = frame.children(source.map(|source| img(source).size_full().object_fit(fit)));
    match ratio {
        Some(ratio) => frame.aspect_ratio(ratio),
        None => frame.size_full(),
    }
}

/// Why it takes no press, under the pointer.
pub(super) fn explained(face: impl WithTip, reason: Option<SharedString>) -> AnyElement {
    match reason {
        Some(reason) => face.tip(tip(reason)).into_any_element(),
        None => face.into_any_element(),
    }
}

pub(super) fn path(Glyph(name): Glyph) -> &'static str {
    Icon::named(name).unwrap_or(Icon::More).path()
}

/// Words in their role, cut at `lines`.
pub(super) fn said(words: SharedString, role: Role, tone: Tone, lines: u8, cx: &App) -> Div {
    let tk = tokens(cx);
    let c = &tk.color;
    let (face, normal) = match role {
        Role::Title => (Text::Title, c.text_1),
        Role::Heading => (Text::Heading, c.text_1),
        Role::Body => (Text::Body, c.text_1),
        Role::Hint => (Text::Hint, c.text_3),
        Role::Label => (Text::Eyebrow, c.text_3),
        Role::Figure => (Text::Figure, c.text_1),
        Role::Code => (Text::Code, c.text_2),
    };
    let words = styled(div(), face, tk).text_color(ink(tone, normal, cx)).min_w_0().child(words);
    if lines == 1 { words.truncate() } else { words.line_clamp(lines.into()) }
}
