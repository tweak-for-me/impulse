//! The card of a pin of My map's: named, noted, colored, kept with the map's state; or of a pack's, as its pack has it.

use std::rc::Rc;

use client::map::state::{PinEdit, UserPin, pack_of};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, EventEmitter, SharedString, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState, TextareaState},
        v_flex,
    },
    div,
    prelude::*,
    px, rgb,
};
use model::Map;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Pager, Popover, Press, icon, icon_button, text, text_field, textarea},
};

use super::{
    Card, Confirm,
    media::paste_into,
    parts::{action, badge, field_height, head, labelled, name, named, section, title},
};
use crate::{
    Load,
    map::{
        axis,
        board::{Board, Place, Target, plane},
        decimal,
        groups::{GroupPicker, IconPicker, icon_name, swatches, worn},
        kind,
        markers::{MarkerPalette, ink, legible},
        words::mark_name,
    },
    ui::{
        assets::Icon,
        input::{input, relabel},
        key, pressed_again,
        text::t,
    },
};

/// The open mark's fields and pickers.
pub(super) struct Form {
    name: Entity<InputState>,
    note: Entity<TextareaState>,
    axes: [Entity<InputState>; 3],
    /// The mark the axes show, on its map: typed values go to it even once its card has closed.
    axes_for: Option<Target>,
    groups: Entity<GroupPicker>,
    icons: Entity<IconPicker>,
    /// The placeholders follow the language.
    _relabel: Subscription,
}

impl Form {
    pub(super) fn new(board: &Entity<Board>, window: &mut Window, cx: &mut Context<Card>) -> Self {
        let (name, named) = input(key::MAP_NAME_FIELD, window, cx);
        let note = cx.new(|cx| {
            let mut note = TextareaState::new(window, cx).placeholder(t(cx, key::MAP_NOTE_FIELD));
            note.set_auto_grow(2, 6, cx);
            note
        });
        let relabel = Subscription::join(named, relabel(&note, key::MAP_NOTE_FIELD, window, cx));
        edits(&name, |input| input.value().to_string(), PinEdit::Name, cx);
        edits(&note, |input| input.value().to_string(), PinEdit::Description, cx);
        let axes = axes(window, cx);
        let groups = cx.new(|cx| GroupPicker::new(board.clone(), name.clone(), window, cx));
        let (chosen, shown) = (board.clone(), board.clone());
        let icons = cx.new(|cx| {
            let choose = move |target: &Target, icon, cx: &mut App| chosen.update(cx, |board, cx| board.set_icon(target, icon, cx));
            let shown = move |target: &Target, cx: &App| shown.read(cx).target_pin(target).and_then(|pin| pin.icon.clone());
            IconPicker::new(board.clone(), Board::mark_target, choose, shown, window, cx)
        });
        Self { name, note, axes, axes_for: None, groups, icons, _relabel: relabel }
    }

    /// Closes the pickers.
    pub(super) fn dismiss(&self, window: &mut Window, cx: &mut App) {
        self.groups.update(cx, |groups, cx| groups.dismiss(window, cx));
        self.icons.update(cx, |icons, cx| icons.dismiss(window, cx));
    }

    /// Typing replaces the name a new mark was given.
    pub(super) fn rename(&self, window: &mut Window, cx: &mut App) {
        self.name.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }
}

/// Commit on blur or before the board switches maps.
fn edits<T: EventEmitter<InputEvent>>(input: &Entity<T>, text: fn(&T) -> String, edit: fn(String) -> PinEdit, cx: &mut Context<Card>) {
    cx.subscribe(input, move |card, input, event: &InputEvent, cx| match event {
        InputEvent::Change => {
            let text = text(input.read(cx));
            card.board.update(cx, |board, _| board.draft_text(edit(text)));
        }
        InputEvent::Blur => card.board.update(cx, Board::finish_text),
        _ => {}
    })
    .detach();
}

/// The open mark's game position, X, Y and Z in the game's order: typed, it moves there on Enter or blur.
fn axes(window: &mut Window, cx: &mut Context<Card>) -> [Entity<InputState>; 3] {
    [(); 3].map(|_| {
        let field = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe_in(&field, window, |card, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                card.place_mark(window, cx);
            }
        })
        .detach();
        field
    })
}

/// What the axes show: the mark's game position, else its plane point at height 0; none without a frame.
fn shown_position(board: &Board, target: &Target) -> Option<[f64; 3]> {
    let (Load::Ready(map), Some(mark)) = (&board.map, board.target_pin(target)) else { return None };
    let frame = map.frame.as_ref()?;
    Some(mark.position_on(map).unwrap_or_else(|| frame.to_game(plane(mark.at), 0.)))
}

impl Card {
    /// What was typed for the mark shown before goes to it first: its card may close before its field blurs.
    pub(super) fn fill_mark(&mut self, board: &Entity<Board>, window: &mut Window, cx: &mut Context<Self>) {
        board.update(cx, Board::finish_text);
        self.place_mark(window, cx);
        self.form.axes_for = board.read(cx).mark_target();
        self.refill_mark(window, cx);
    }

    /// The open mark as it is now, in its fields: an edit elsewhere leaves no edit of theirs.
    pub(super) fn refill_mark(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mark) = self.board.read(cx).open_mark() {
            let name = (*self.form.name.read(cx).value() != mark.name).then(|| mark.name.clone());
            let note = (*self.form.note.read(cx).value() != mark.description).then(|| mark.description.clone());
            if let Some(name) = name {
                self.form.name.update(cx, |input, cx| input.set_value(name, window, cx));
            }
            if let Some(note) = note {
                self.form.note.update(cx, |input, cx| input.set_value(note, window, cx));
            }
        }
        self.fill_axes(window, cx);
    }

    pub(super) fn fill_axes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(position) = self.form.axes_for.as_ref().and_then(|target| shown_position(self.board.read(cx), target)) else { return };
        for (field, value) in self.form.axes.iter().zip(position) {
            let text = axis(value);
            if *field.read(cx).value() != text {
                field.update(cx, |field, cx| field.set_value(text, window, cx));
            }
        }
    }

    /// A field that does not parse, or shows the value as it was, keeps it; a mark without a position gets one once
    /// typed.
    pub(super) fn place_mark(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.form.axes_for.clone() else { return };
        let Some(old) = shown_position(self.board.read(cx), &target) else { return };
        let mut position = old;
        for (value, field) in position.iter_mut().zip(&self.form.axes) {
            if let Some(typed) = decimal(&field.read(cx).value())
                && axis(typed) != axis(*value)
            {
                *value = typed;
            }
        }
        if position != old {
            self.board.update(cx, |board, cx| board.place_mark(&target, position, cx));
        }
        self.fill_axes(window, cx);
    }

    /// With a frame, the typed axes and COPY; without one, a game position as it is.
    fn axes_row(&self, map: &Map, mark: &UserPin, cx: &Context<Self>) -> Option<AnyElement> {
        if map.frame.is_none() {
            return mark.position_on(map).map(|position| self.coordinates(position, cx).into_any_element());
        }
        let tk = tokens(cx);
        let fields = key::MAP_AXES.into_iter().zip(&self.form.axes).map(|(label, field)| {
            let name = t(cx, label);
            text_field(field, name.clone()).dense().prefix(name).flex_1().min_w_0()
        });
        let (glyph, ink) = if self.copied.is_some() { (Icon::Check, tk.color.accent.ink) } else { (Icon::Copy, tk.color.text_3) };
        // What was typed counts first: the press may come before the field's blur.
        let copy = icon_button(
            "mark-copy",
            t(cx, if self.copied.is_some() { key::MAP_COPIED } else { key::MAP_COPY }),
            icon(glyph.path(), 14., ink),
            field_height(cx),
            cx,
        )
        .keeps_focus()
        .on_press(cx.listener(|card, _, window, cx| {
            card.place_mark(window, cx);
            let position = card.form.axes_for.as_ref().and_then(|target| shown_position(card.board.read(cx), target));
            if let Some(position) = position {
                card.copy_position(position, axis, cx);
            }
        }));
        Some(h_flex().gap(tk.u(1.5)).children(fields).child(copy).into_any_element())
    }

    pub(super) fn mark_card(&mut self, map: &Map, board: &Board, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let (number, mark) = board.saved.numbered_pin(board.selected_mark()?)?;
        let (group, color) = (board.layers.group_of(mark), board.layers.color_of(mark));
        let pack = pack_of(&mark.id).and_then(|pack| board.saved.pack(pack));
        let mark_ink = rgb(ink(color, MarkerPalette::of(cx)));
        let glyph = match board.layers.face_of(mark) {
            Some(face) => self.images.glyph(board.icon(Some(face), cx), mark_ink, 20., window, cx),
            None => icon(Icon::Pin.path(), 20., mark_ink).into_any_element(),
        };
        let owner = pack.map_or_else(|| t(cx, key::MAP_MINE), |pack| pack.about.name.clone().into());
        let line = match group {
            Some(at) => format!("{} · {owner}", kind(&board.layers, at)).into(),
            None if pack.is_some() => owner,
            None => t(cx, key::MAP_MY_PIN),
        };
        let picture = match self.media_pin(board) {
            Some(original) => self.pin_picture(map, board, original, window, cx),
            None => self.mark_picture(mark, pack.is_none(), cx),
        };
        let face = (picture, badge(color, glyph, cx), line);
        let parts = match pack {
            None => self.mark_parts(map, board, mark, face, window, cx),
            Some(_) => self.pack_pin_parts(map, number, mark, face, cx),
        };
        let foot = self.foot(&Place::Mine(mark.id.clone()), map, board, cx);
        Some(self.frame("mark-card", parts, foot, cx))
    }

    /// My map's pin, every part of it to change.
    fn mark_parts(
        &mut self,
        map: &Map,
        board: &Board,
        mark: &UserPin,
        (picture, face, line): (Option<Pager>, Div, SharedString),
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let tk = tokens(cx);
        let (group, color) = (board.layers.group_of(mark), board.layers.color_of(mark));
        // One in a group takes its color.
        let recolor = |card: &mut Self, hex, cx: &mut Context<Self>| card.board.update(cx, |board, cx| board.recolor_mark(hex, cx));
        let swatches = h_flex().gap(tk.u(2.)).children(swatches("mark-color", Some(color), recolor, cx));
        // A picture or files pasted into either field go to the mark.
        let (paste_name, paste_note) = (paste_into(self.board.clone()), paste_into(self.board.clone()));
        let name = text_field(&self.form.name, t(cx, key::MAP_NAME_FIELD)).editor(move |editor| editor.on_paste(paste_name));
        let note = textarea(&self.form.note, t(cx, key::MAP_NOTE_FIELD), cx).editor(move |editor| editor.on_paste(paste_note));
        let icon_row = self.icon_row(board, mark, window, cx);
        let head = head(picture, face, title(name, line, cx), self.close_button(cx), cx);
        let edits = v_flex()
            .px(tk.u(3.5))
            .gap(tk.u(2.5))
            .child(labelled(key::MAP_GROUP, self.group_row(board, group, cx).flex_1().min_w_0(), cx))
            .child(labelled(key::MAP_ICON, icon_row.flex_1().min_w_0(), cx))
            .when(group.is_none(), |rows| rows.child(labelled(key::MAP_GROUP_COLOR, swatches, cx)))
            .child(labelled(key::MAP_MEDIA, self.mark_strip(mark, true, cx).flex_1().min_w_0(), cx))
            .children(self.axes_row(map, mark, cx))
            .child(note);
        vec![head.into_any_element(), edits.into_any_element(), self.this_mark(&mark.id, cx)]
    }

    /// A pack's pin as its pack has it, and MAKE MY OWN COPY to change it.
    fn pack_pin_parts(
        &self,
        map: &Map,
        number: usize,
        mark: &UserPin,
        (picture, face, line): (Option<Pager>, Div, SharedString),
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let tk = tokens(cx);
        let caption = title(name(mark_name(number, mark, cx), cx), line, cx);
        let head = head(picture, face, caption, self.close_button(cx), cx);
        let position = mark.position_on(map);
        let about = (position.is_some() || !mark.description.is_empty() || !mark.media.is_empty()).then(|| {
            // A pack is a stranger's: its pictures are never fetched.
            let description = self
                .note(SharedString::from(mark.id.to_string()), &mark.description, cx)
                .map(|note| note.image_source(|_| (|_: &mut Window, _: &mut App| None).into()));
            let media = (!mark.media.is_empty()).then(|| self.mark_strip(mark, false, cx));
            let at = position.map(|position| self.coordinates(position, cx));
            v_flex().px(tk.u(3.5)).gap(tk.u(3.)).children(at).children(description).children(media).into_any_element()
        });
        let id = mark.id.clone();
        let copy = action("mark-adopt", Icon::Copy, t(cx, key::MAP_PIN_COPY), key::MAP_PACK_PIN_COPY_HINT, Role::Neutral, cx)
            .on_press(cx.listener(move |card, _, _, cx| card.board.update(cx, |board, cx| board.adopt_mark(&id, cx))));
        let this = section(cx).child(named(key::MAP_THIS_PIN, cx)).child(copy).into_any_element();
        [Some(head.into_any_element()), about, Some(this)].into_iter().flatten().collect()
    }

    /// The pin's group in its color, a select that picks another.
    fn group_row(&self, board: &Board, group: Option<(usize, usize)>, cx: &Context<Self>) -> Popover {
        let tk = tokens(cx);
        let (color, name) = match group {
            Some(at) => (rgb(board.layers.group(at).color).into(), kind(&board.layers, at).into()),
            None => (tk.color.stroke_3, t(cx, key::MAP_GROUP_NONE)),
        };
        let dot = div().size(px(10.)).flex_none().rounded_full().bg(color);
        GroupPicker::popover(&self.form.groups, worn(dot, name, cx), cx)
    }

    /// What the pin wears, a select that picks another.
    fn icon_row(&mut self, board: &Board, mark: &UserPin, window: &Window, cx: &Context<Self>) -> Popover {
        let color = legible(board.layers.color_of(mark), cx);
        let face = self.images.glyph(board.icon(board.layers.face_of(mark), cx), color, 16., window, cx);
        IconPicker::popover(&self.form.icons, worn(face, icon_name(board, mark.icon.as_ref(), cx), cx), cx)
    }

    /// DELETE PIN, which asks to be pressed again, and how the pin moves.
    fn this_mark(&self, id: &Rc<str>, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (name, hint) = match self.confirm == Some(Confirm::Delete) {
            true => (key::MAP_CONFIRM_DELETE, key::MAP_CONFIRM_DELETE_HINT),
            false => (key::MAP_DELETE_PIN, key::MAP_DELETE_PIN_HINT),
        };
        let id = id.clone();
        let delete =
            action("mark-delete", Icon::Trash, t(cx, name), hint, Role::Danger, cx).on_press(cx.listener(move |card, _, _, cx| {
                if pressed_again(&mut card.confirm, Confirm::Delete) {
                    card.board.update(cx, |board, cx| board.delete_mark(&id, cx));
                }
                cx.notify();
            }));
        let drag = text(Text::Hint, t(cx, key::MAP_PIN_DRAG), cx).px(tk.u(1.5)).pt(tk.u(1.)).text_color(tk.color.text_4);
        section(cx).child(named(key::MAP_THIS_PIN, cx)).child(delete).child(drag).into_any_element()
    }
}
