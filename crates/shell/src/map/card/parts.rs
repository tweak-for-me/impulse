//! What both cards are made of: the frame with its foot, the head, a labelled row, a section of labelled actions, FOUND and
//! TELEPORT. Their buttons keep the focus where it was: a field, or the stage, whose keys work on.

use gpui_kit::{
    AnyElement, App, Context, Div, IntoElement, SharedString, Stateful, Toggled,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px, relative,
};
use i18n::Key;
use model::Map;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, WithTip, checkbox, clipped, icon, icon_button, keycap, pop, pressable, text, tip},
};

use super::Card;
use crate::{
    map::{
        CARD_WIDTH, CONTROLS, MARGIN,
        board::{Board, Pinned},
    },
    ui::{assets::Icon, key, text::t},
};

mod header;
pub(super) use header::{badge, field_height, head, name, title};

/// What a second press of the open card's action does.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Confirm {
    Teleport,
    Delete,
}

impl Card {
    /// A card at the map's top right: `parts` scroll, `foot` stays under them.
    pub(super) fn frame(
        &self,
        id: &'static str,
        parts: impl IntoIterator<Item = AnyElement>,
        foot: Option<Div>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let tk = tokens(cx);
        let body = div().id("card-body").flex_shrink_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(tk.u(3.)).pb(tk.u(3.5));
        let foot = foot.map(|foot| foot.flex_none().px(tk.u(3.5)).py(tk.u(2.5)).border_t_1().border_color(tk.color.stroke_2));
        pop(cx)
            .id(id)
            .occlude()
            .absolute()
            .top(px(MARGIN))
            .right(px(MARGIN))
            .w(px(CARD_WIDTH))
            // Above the stage's buttons, which stay at the bottom right.
            .max_h(self.bounds.size.height - px(MARGIN * 3. + CONTROLS))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(body.children(parts))
            .children(foot)
            .into_any_element()
    }

    /// The cross that closes the card, as tall as a field.
    pub(super) fn close_button(&self, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        icon_button("card-close", t(cx, key::CLOSE), icon(Icon::Close.path(), 11., tk.color.text_3), field_height(cx), cx)
            .keeps_focus()
            .on_press(cx.listener(|card, _, _, cx| {
                card.board.update(cx, |board, cx| board.deselect(cx));
            }))
    }

    /// TELEPORT, which asks to be pressed again; off while it cannot go (the game not running).
    pub(super) fn teleport(&self, can: bool, go: impl Fn(&mut Board, &mut Context<Board>) + 'static, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let armed = self.confirm == Some(Confirm::Teleport);
        let name = t(cx, if armed { key::MAP_CONFIRM_TELEPORT } else { key::MAP_TELEPORT });
        pressable("card-teleport", name.clone(), Variant::Solid, Role::Accent, Size::Sm, cx)
            .flex_1()
            .min_w_0()
            .keeps_focus()
            .child(icon(Icon::Zap.path(), 13., tk.color.accent.fg))
            .child(clipped("card-teleport-label", Text::Label, name).min_w_0())
            .on_press_unless(
                !can,
                cx.listener(move |card, _, _, cx| {
                    if card.confirm == Some(Confirm::Teleport) {
                        card.confirm = None;
                        card.board.update(cx, |board, cx| go(board, cx));
                    } else {
                        card.confirm = Some(Confirm::Teleport);
                    }
                    cx.notify();
                }),
            )
    }
}

/// A form row: its name in a column of its own, so every control starts at the same place; `control` fills the rest.
pub(super) fn labelled(label: Key, control: impl IntoElement, cx: &App) -> Div {
    let tk = tokens(cx);
    let name = clipped(label.0, Text::Meta, t(cx, label)).w(tk.u(16.)).flex_none().text_color(tk.color.text_3);
    h_flex().items_center().gap(tk.u(2.)).child(name).child(control)
}

/// A section under a line; its rows line up with `named`.
pub(super) fn section(cx: &App) -> Div {
    let tk = tokens(cx);
    v_flex().px(tk.u(2.)).pt(tk.u(2.5)).border_t_1().border_color(tk.color.stroke_1)
}

pub(super) fn named(title: Key, cx: &App) -> impl IntoElement + use<> {
    let tk = tokens(cx);
    text(Text::Meta, t(cx, title), cx).px(tk.u(1.5)).pb(tk.u(1.)).text_color(tk.color.text_3)
}

/// An action named in words, with what it does under the name.
pub(super) fn action(id: &'static str, glyph: Icon, name: SharedString, hint: Key, role: Role, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let ink = if role == Role::Neutral { tk.color.text_3 } else { tk.color.tone(role).ink };
    pressable(id, name.clone(), Variant::Ghost, role, Size::Sm, cx)
        .keeps_focus()
        .h_auto()
        .w_full()
        .items_start()
        .justify_start()
        .px(tk.u(1.5))
        .py(tk.u(2.))
        .child(div().pt(px(2.)).child(icon(glyph.path(), 14., ink)))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(tk.u(0.5))
                .child(text(Text::Name, name, cx))
                .child(text(Text::Hint, t(cx, hint), cx).text_color(tk.color.text_4)),
        )
}

/// FOUND with its box and its key, in the accent once found: at most half the foot, its word cut where a language needs more.
pub(super) fn found(found: bool, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let name = t(cx, if found { key::MAP_FOUND } else { key::MAP_MARK_FOUND });
    let (variant, role) = if found { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
    pressable("card-found", name.clone(), variant, role, Size::Sm, cx)
        .keeps_focus()
        .flex_none()
        .max_w(relative(0.5))
        .px(tk.u(2.5))
        .aria_toggled(if found { Toggled::True } else { Toggled::False })
        .child(checkbox("card-found-box", name, found, cx))
        .child(clipped("card-found-label", Text::Label, t(cx, key::MAP_FOUND)).min_w_0())
        // A cap's own line stands nearly as tall as a small button.
        .child(keycap("card-found-key", t(cx, key::MAP_FOUND_KEY), cx).py(px(2.)).line_height(relative(1.2)))
}

/// TRACK THIS PIN (R), or STOP TRACKING while it is the tracked one; none where the map cannot place the player.
pub(super) fn track(board: &Board, map: &Map, here: Pinned, cx: &Context<Card>) -> Option<Stateful<Div>> {
    let tracked = board.route() == Some(&here);
    let press = move |board: &mut Board, cx: &mut Context<Board>| if tracked { board.untrack(cx) } else { board.track(here.clone(), cx) };
    board.tracks(map).then(|| track_button(tracked, press, cx))
}

fn track_button(tracked: bool, press: impl Fn(&mut Board, &mut Context<Board>) + 'static, cx: &Context<Card>) -> Stateful<Div> {
    let tk = tokens(cx);
    let name = t(cx, if tracked { key::MAP_ROUTE_STOP_TRACKING } else { key::MAP_ROUTE_TRACK });
    let (variant, role) = if tracked { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
    let ink = if tracked { tk.color.accent.ink } else { tk.color.text_2 };
    pressable("card-track", name.clone(), variant, role, Size::Sm, cx)
        .keeps_focus()
        .min_w_0()
        .aria_toggled(if tracked { Toggled::True } else { Toggled::False })
        .child(icon(Icon::Navigation.path(), 13., ink))
        .child(clipped("card-track-label", Text::Label, name).flex_1().min_w_0())
        .child(keycap("card-track-key", t(cx, key::MAP_ROUTE_TRACK_KEY), cx).py(px(2.)).line_height(relative(1.2)))
        .on_press(cx.listener(move |card, _, _, cx| card.board.update(cx, |board, cx| press(board, cx))))
}

/// FOUND then TELEPORT across what is left, then TRACK under them; the tip of TELEPORT and TRACK says why they are off
/// until the game runs. None without any.
pub(super) fn foot(
    found: Option<Stateful<Div>>,
    teleport: Option<Stateful<Div>>,
    track: Option<Stateful<Div>>,
    running: bool,
    cx: &App,
) -> Option<Div> {
    let off = |button: Stateful<Div>, why: Key| match running {
        true => button.into_any_element(),
        false => button.tip(tip(t(cx, why))).into_any_element(),
    };
    let tk = tokens(cx);
    let (teleport, track) =
        (teleport.map(|button| off(button, key::MAP_TELEPORT_OFF)), track.map(|button| off(button, key::MAP_ROUTE_OFF)));
    let first = (found.is_some() || teleport.is_some()).then(|| h_flex().gap(tk.u(2.)).children(found).children(teleport));
    (first.is_some() || track.is_some()).then(|| v_flex().gap(tk.u(2.)).children(first).children(track))
}
