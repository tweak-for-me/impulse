//! The control at the right of a cheat row, one per cheat kind, and the saved bar over the rows.

mod fields;
pub(super) mod saved;
mod selection;

use client::trainer::{Span, Step};
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, IntoElement, Pixels, SharedString, Stateful, TextAlign, Window, component::h_flex, div,
    prelude::*, px,
};
use i18n::{Arg, Key};
use model::{Apply, Cheat, Kind};
use tweak_ui::{
    Role, Text, Tokens, tokens,
    widgets::{
        Press, Size, Slider, SliderLook, TextField, Variant, WithTip, badge, button, clipped, icon, pressable, readout, switch,
        switch_pair, text_field, tip,
    },
};

use super::Draw;
use crate::{
    cheats::{CheatList, Printed},
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};
use fields::field_value;

// Ticks have an intrinsic width, even in a compact row.
const TICKS: f32 = 90.;

struct Widths {
    field: f32,
    value: f32,
    select: f32,
    apply: f32,
    /// A number's Set, Add or Send beside its field.
    set: f32,
    toggle: f32,
    button: f32,
}

impl Widths {
    fn of(list: bool) -> Self {
        match list {
            true => Self { field: 72., value: 60., select: 112., apply: 54., set: 60., toggle: 70., button: 100. },
            false => Self { field: 56., value: 48., select: 88., apply: 48., set: 52., toggle: 56., button: 84. },
        }
    }
}

fn height(tk: &Tokens, size: Size) -> f32 {
    tk.character.controls[size as usize].height - if size == Size::Sm { 4. } else { 0. }
}

fn gap(tk: &Tokens, size: Size) -> Pixels {
    tk.u(if size == Size::Sm { 1. } else { 2. })
}

fn sized_button(face: Stateful<Div>, size: Size, tk: &Tokens) -> Stateful<Div> {
    face.when(size == Size::Sm, |face| face.h(px(height(tk, size))).px(tk.u(2.)))
}

/// All rows reserve the widest control, so their keycaps line up.
pub(in crate::cheats) fn column(printed: &Printed, tk: &Tokens, size: Size) -> f32 {
    let widths = Widths::of(size == Size::Md);
    let gap = f32::from(gap(tk, size));
    let width = |&(kind, typed): &(Kind, bool)| match kind {
        Kind::Toggle => widths.toggle,
        Kind::Slider => TICKS + f32::from(tk.u(1.25)) + widths.value,
        Kind::Number if typed => widths.field + gap + widths.set,
        Kind::Number => 2. * height(tk, size) + widths.field + 2. * gap,
        Kind::Button | Kind::Unknown => widths.button,
        Kind::Selection if typed => widths.select + gap + widths.apply,
        Kind::Text => widths.select + gap + widths.apply,
        Kind::Selection | Kind::Readout => widths.select,
    };
    printed.shapes.iter().map(width).fold(0., f32::max)
}

impl CheatList {
    /// To the game, or to the collection being edited.
    fn set_value(&mut self, index: usize, value: f64, cx: &mut Context<Self>) {
        if self.edited(cx).is_some() {
            return self.to_edited(cx, |sheet, collection| sheet.keep_member(index, value, collection));
        }
        self.to_run(cx, |runs, run, cx| runs.set(run, index, value, cx));
    }

    /// The cheat and the value it has where `set_value` goes: the game's own report where its control shows that.
    pub(super) fn current<'a>(&self, index: usize, cx: &'a App) -> Option<(&'a Cheat, f64)> {
        let sheet = self.sheet(cx)?;
        let cheat = sheet.cheats().get(index)?;
        let value = if let Some(collection) = self.edited(cx) {
            sheet.member_value(index, collection)
        } else if matches!(cheat.kind, Kind::Slider | Kind::Toggle | Kind::Selection) {
            sheet.current(index, self.runs.read(cx).latest(&self.printed.as_ref()?.game, index, cx))
        } else {
            sheet.values[index]
        };
        Some((cheat, value))
    }

    /// `set_value` to what `to` makes of the live value, but not for what the cheat already has: a drag inside one tick
    /// or a click at a limit sends nothing and makes no sound. A write (`Args::once`) is sent again.
    fn change_value(&mut self, index: usize, to: impl FnOnce(f64) -> f64, cx: &mut Context<Self>) {
        let Some((cheat, now)) = self.current(index, cx) else { return };
        let value = to(now);
        if value != now || cheat.args.once {
            self.set_value(index, value, cx);
        }
    }

    /// Inverts a toggle's live value: two presses before a repaint must not send the same one twice.
    pub(super) fn flip(&mut self, index: usize, cx: &mut Context<Self>) {
        self.change_value(index, |now| if now == 0. { 1. } else { 0. }, cx);
    }

    /// `running`: it can be set now.
    pub(super) fn control(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> AnyElement {
        let cheat = &draw.sheet.cheats()[index];
        match cheat.kind {
            Kind::Toggle => self.toggle(draw, index, running, cx).into_any_element(),
            Kind::Slider => self.slider(draw, index, running, cx).into_any_element(),
            Kind::Number if !cheat.args.once => self.number(draw, index, running, cx).into_any_element(),
            Kind::Number | Kind::Text => self.write(draw, index, running, cx).into_any_element(),
            Kind::Button => self
                .press(draw, index, key::CHEATS_EXECUTE, key::CHEATS_EXECUTE_DONE, running, cx)
                .when(draw.list(), |button| button.px(tokens(cx).u(3.5)))
                .into_any_element(),
            Kind::Selection => self.selection(draw, index, running, cx),
            Kind::Readout => game_value(draw, index, cx).into_any_element(),
            // Its row says so in a badge.
            Kind::Unknown => div().into_any_element(),
        }
    }

    fn toggle(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> impl IntoElement {
        let (name, on, size) = (draw.printed.rows[index].name.clone(), draw.on(index), draw.size());
        match draw.list() {
            true => switch_pair(("toggle", index), name, on, cx),
            false => switch(("toggle", index), name, on, cx).dense().max_h(px(height(tokens(cx), size))),
        }
        .size(size)
        .disabled(!running)
        .on_press(self.action(cx, move |list, _, _, cx| list.flip(index, cx)))
    }

    fn slider(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> Div {
        let (live, width) = (self.is_live(draw, index, cx), Widths::of(draw.list()).value);
        h_flex()
            .gap(tokens(cx).u(1.25))
            .child(div().w(px(TICKS)).flex().justify_end().child(self.ticks(draw, index, running, live, cx)))
            .children(field(draw, index, width, running, cx).map(|field| field.text_color(value_ink(live, cx))))
    }

    /// Set as it is typed or stepped, or by a button of its own.
    fn number(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> Div {
        let control = h_flex().gap(gap(tokens(cx), draw.size()));
        let field = field(draw, index, Widths::of(draw.list()).field, running, cx);
        if let Some(apply) = draw.sheet.cheats()[index].args.button {
            let label = if apply == Apply::Add { key::CHEATS_ADD } else { key::CHEATS_SET };
            return control.children(field).child(self.press(draw, index, label, key::CHEATS_SET_DONE, running, cx));
        }
        let ink = value_ink(self.is_live(draw, index, cx), cx);
        control
            .child(self.nudge(draw, index, ("decrease", key::DECREASE, Icon::Minus), 0, running, cx))
            .children(field.map(|field| field.text_color(ink)))
            .child(self.nudge(draw, index, ("increase", key::INCREASE, Icon::Plus), 1, running, cx))
    }

    /// Its value is set in the run, or in the collection being edited.
    fn is_live(&self, draw: &Draw, index: usize, cx: &App) -> bool {
        let kept = || self.edited(cx).is_some_and(|collection| collection.mods.contains_key(&draw.sheet.cheats()[index].id));
        draw.live && draw.sheet.is_live(index) || draw.editing && kept()
    }

    /// A report must not widen the control column or move its hotkeys; a table's is a badge, its word in a tip.
    pub(super) fn report(&self, draw: &Draw, index: usize, cx: &App) -> Option<AnyElement> {
        let cheat = &draw.sheet.cheats()[index];
        if cheat.kind != Kind::Number || draw.sheet.unsupported(index) {
            return None;
        }
        let (word, said, value, role) = match draw.game.and_then(|game| game.text(index)) {
            Some(game) => (key::CHEATS_GAME, key::CHEATS_GAME_TIP, game, Role::Accent),
            None => (key::CHEATS_SENT, key::CHEATS_SENT_TIP, draw.sheet.sent(index)?.to_string().into(), Role::Neutral),
        };
        if draw.list() {
            return Some(readout(t(cx, word), value, role, cx).into_any_element());
        }
        let said = tf(cx, said, &[("value", Arg::Str(&value))]);
        Some(div().id(("report", index)).flex_none().child(badge(value, role).small()).tip(tip(said)).into_any_element())
    }

    /// A one-time write takes an explicit Send; a text has the room of a list.
    fn write(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> Div {
        let (tk, size, widths) = (tokens(cx), draw.size(), Widths::of(draw.list()));
        let width = if draw.sheet.cheats()[index].kind == Kind::Text { widths.select } else { widths.field };
        let staged = running && draw.printed.fields.get(&index).is_some_and(|field| field.staged);
        let (variant, role) = if staged { (Variant::Solid, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
        h_flex()
            .gap(gap(tk, size))
            .children(
                field(draw, index, width, running, cx).map(|field| field.when(staged, |field| field.border_color(tk.color.accent.edge))),
            )
            .child(
                button(("send", index), t(cx, key::CHEATS_SEND), variant, role, size, cx)
                    .map(|face| sized_button(face, size, tk))
                    .on_press_unless(!staged, self.action(cx, move |list, _, _, cx| list.send(index, cx))),
            )
    }

    /// A number's − or +: the value a stride down or up, within its bounds.
    fn nudge(
        &self,
        draw: &Draw,
        index: usize,
        (id, label, glyph): (&'static str, Key, Icon),
        slot: usize,
        running: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let tk = tokens(cx);
        let size = draw.size();
        pressable((id, index), t(cx, label), Variant::Outline, Role::Neutral, size, cx)
            .size(px(height(tk, size)))
            .px_0()
            .child(icon(glyph.path(), 12., tk.color.text_2))
            .on_press_unless(!running, self.action(cx, move |list, _, _, cx| list.step(index, slot, cx)))
    }

    fn step(&mut self, index: usize, slot: usize, cx: &mut Context<Self>) {
        let Some((now, sheet)) = self.edited(cx).and(self.current(index, cx)).zip(self.sheet(cx)) else {
            return self.to_run(cx, |runs, run, cx| runs.step(run, index, slot, cx));
        };
        if let Some(Step::Set(value)) = sheet.step_from(index, slot, now.1) {
            self.set_value(index, value, cx);
        }
    }

    /// A button with no state of its own: it confirms the press for a moment.
    fn press(&self, draw: &Draw, index: usize, label: Key, done: Key, running: bool, cx: &Context<Self>) -> Stateful<Div> {
        let size = draw.size();
        let (caption, role) = if self.is_flashed(index) { (t(cx, done), Role::Accent) } else { (t(cx, label), Role::Neutral) };
        let tk = tokens(cx);
        button(("press", index), caption, Variant::Outline, role, size, cx)
            .map(|face| sized_button(face, size, tk))
            .on_press_unless(!running, self.action(cx, move |list, _, _, cx| list.press_button(index, cx)))
    }

    fn press_button(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((cheat, _)) = self.current(index, cx) else { return };
        // It flashes on `RunEvent::Pressed`, as a hotkey's press does.
        if cheat.kind == Kind::Button {
            return self.to_run(cx, |runs, run, cx| runs.press(run, index, cx));
        }
        let field = self.printed.as_ref().and_then(|printed| printed.fields.get(&index));
        if let Some(value) = field.and_then(|field| field_value(field, cheat, cx)) {
            self.set_value(index, value, cx);
            self.flash(index, cx);
        }
    }

    fn ticks(&self, draw: &Draw, index: usize, running: bool, live: bool, cx: &Context<Self>) -> impl IntoElement {
        let cheat = &draw.sheet.cheats()[index];
        let span = Span::of(&cheat.args);
        let owner = self.owner(cx);
        let set = move |at: f32, _: &mut Window, cx: &mut App| {
            owner.update(cx, |list, cx| list.change_value(index, |_| span.value(at), cx));
        };
        let last = f32::from(span.stops() - 1);
        Slider::new(("cheat-slider", index), cheat.name.clone(), span.position(draw.value(index)), (0., last), set)
            .steps(span.stops())
            .wheel(self.is_picked(index))
            .look(SliderLook::Ticks)
            .muted(!live)
            .disabled(!running)
    }
}

fn value_ink(live: bool, cx: &App) -> Hsla {
    let tk = tokens(cx);
    if live { tk.color.accent.ink } else { tk.color.text_3 }
}

/// The row's field, while it is mounted. A smaller one has tighter sides too.
fn field(draw: &Draw, index: usize, width: f32, running: bool, cx: &App) -> Option<TextField> {
    let (printed, size) = (draw.printed, draw.size());
    let field = text_field(printed.input(index)?, printed.rows[index].name.clone())
        .w(px(width))
        .h(px(height(tokens(cx), size)))
        .when(size != Size::Md, TextField::dense)
        .disabled(!running)
        .editor(|editor| editor.text_align(TextAlign::Center));
    Some(field)
}

/// What the game reports, in the option's words where the cheat has options.
fn game_value(draw: &Draw, index: usize, cx: &App) -> impl IntoElement {
    let args = &draw.sheet.cheats()[index].args;
    let said = draw.game.and_then(|game| {
        if args.options.is_empty() {
            return game.text(index);
        }
        let at = args.option_index(game.value(index)?)?;
        draw.printed.rows[index].options.get(at).cloned()
    });
    clipped(("game-value", index), Text::Name, said.unwrap_or_else(|| SharedString::from("-")))
        .max_w(px(Widths::of(draw.list()).select))
        .text_color(tokens(cx).color.accent.ink)
}
