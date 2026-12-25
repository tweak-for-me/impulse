//! The control at the right of a cheat row, one per cheat kind, and the saved bar over the rows.

use client::trainer::{Span, Step, settle};
use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable, Hsla, IntoElement, SharedString, Stateful, TextAlign, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
    },
    div,
    prelude::*,
    px,
};
use i18n::Key;
use model::{Cheat, Kind};
use tweak_ui::{
    Role, Tokens, tokens,
    widgets::{
        Press, Size, Slider, SliderLook, TextField, Variant, WithTip, badge, button, icon, pressable, readout, switch, switch_pair,
        text_field, tip,
    },
};

pub(super) mod saved;
mod selection;

use super::{
    CheatList, Printed,
    printed::{Field, number_input, text_input},
    row::Draw,
};
use crate::ui::{
    assets::Icon,
    key,
    text::{number, t, tf},
};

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

fn gap(tk: &Tokens, size: Size) -> gpui_kit::Pixels {
    tk.u(if size == Size::Sm { 1. } else { 2. })
}

fn sized_button(face: Stateful<gpui_kit::Div>, size: Size, tk: &Tokens) -> Stateful<gpui_kit::Div> {
    face.when(size == Size::Sm, |face| face.h(px(height(tk, size))).px(tk.u(2.)))
}

/// All rows reserve the widest control, so their keycaps line up.
pub(super) fn column(printed: &Printed, tk: &Tokens, size: Size) -> f32 {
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

    pub(super) fn mount_field(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.sheet(cx) else { return };
        let Some(printed) = &mut self.printed else { return };
        let cheat = &sheet.cheats()[index];
        if sheet.unsupported(index) || !matches!(cheat.kind, Kind::Number | Kind::Slider | Kind::Text) {
            return;
        }
        let (text, args) =
            (cheat.kind == Kind::Text, model::Args { size: cheat.args.size, bytes: cheat.args.bytes, ..model::Args::default() });
        let Some(shown) = &self.shown else { return };
        let kept = shown.kept.get(&index);
        if shown.editing && kept.is_none() {
            return;
        }
        let value = if let Some(&kept) = kept {
            kept
        } else if cheat.kind == Kind::Slider {
            let report = self.runs.read(cx).readout(&printed.game, cx).and_then(|r| r.read(cx).value(index));
            sheet.current(index, report)
        } else {
            sheet.values[index]
        };
        if let Some(field) = printed.fields.get_mut(&index) {
            field.mounted = true;
            if cheat.kind == Kind::Slider && field.shown != value && !field.input.focus_handle(cx).is_focused(window) {
                field.put(value, window, cx);
            }
            return;
        }
        let once = cheat.args.once;
        let draft = printed.drafts.remove(&index);
        let staged = once && draft.as_ref().is_some_and(|draft| !draft.text.trim().is_empty());
        let input = cx.new(|cx| {
            let input = if text { text_input(&args, window, cx) } else { number_input(window, cx) };
            let hint = match (text, args.bytes) {
                (true, true) => key::CHEATS_BYTES,
                (true, false) => key::CHEATS_TEXT,
                _ => key::CHEATS_VALUE,
            };
            let input = if once { input.placeholder(t(cx, hint)) } else { input };
            match draft {
                Some(draft) => input.default_value(draft.text),
                None if !once => input.default_value(number(value)),
                None => input,
            }
        });
        let typed = cx.subscribe_in(&input, window, move |list, input, event: &InputEvent, window, cx| {
            let Some(printed) = list.printed.as_mut() else { return };
            let Some(field) = printed.fields.get_mut(&index).filter(|field| field.input == *input) else { return };
            if once && matches!(event, InputEvent::Change) {
                let holds = !input.read(cx).value().trim().is_empty();
                if field.staged != holds {
                    field.staged = holds;
                    cx.notify();
                }
            } else if !once
                && matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur)
                && list.shown.as_ref().is_some_and(|shown| shown.contains(index))
            {
                // Ctrl+F blurs after prepaint, when the previous focus may already be offscreen.
                list.typed(index, input, window, cx);
            }
        });
        printed.fields.insert(index, Field { input, shown: value, once, mounted: true, staged, _typed: typed });
    }

    /// The number typed for a one-time write.
    fn draft(&self, index: usize, cx: &App) -> Option<f64> {
        let (cheat, _) = self.current(index, cx).filter(|(cheat, _)| cheat.args.once)?;
        parsed(&self.printed.as_ref()?.text(index, cx)?, cheat)
    }

    fn send(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.current(index, cx).is_some_and(|(cheat, _)| cheat.kind == Kind::Text) {
            let text = self.printed.as_ref().and_then(|printed| printed.text(index, cx));
            if let Some(text) = text.filter(|text| !text.is_empty()) {
                self.to_run(cx, |runs, run, cx| runs.write_text(run, index, text.as_ref().into(), cx));
            }
        } else if let Some(value) = self.draft(index, cx) {
            self.set_value(index, value, cx);
        }
    }

    /// The live run took a text: its field empties, unless the user typed another since.
    pub(super) fn written(&mut self, index: usize, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.printed.as_ref().and_then(|printed| printed.text(index, cx)).as_deref() == Some(text) {
            self.clear_draft(index, window, cx);
        }
    }

    /// The acknowledgement may arrive offscreen or after the user typed another value.
    pub(super) fn sent(&mut self, index: usize, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft(index, cx) == Some(value) {
            self.clear_draft(index, window, cx);
        }
    }

    fn clear_draft(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(printed) = &mut self.printed else { return };
        printed.drafts.remove(&index);
        if let Some(field) = printed.fields.get_mut(&index) {
            field.input.update(cx, |input, cx| input.set_value("", window, cx));
            if std::mem::take(&mut field.staged) {
                cx.notify();
            }
        }
    }

    /// The typed value as the control sets it; `Set` then shows it, else the field shows the value again.
    fn typed(&mut self, index: usize, input: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        let settable = self.is_running(cx) || self.edited(cx).is_some();
        let Some((cheat, now)) = self.current(index, cx) else { return };
        if cheat.args.button.is_some() {
            return;
        }
        let Some(field) = self.printed.as_ref().and_then(|p| p.fields.get(&index)) else { return };
        // A report during focus must not turn an untouched blur into a write.
        if settable
            && let Some(value) = field_value(input, cheat, field.shown, cx)
            && number(value) != number(field.shown)
            && number(value) != number(now)
        {
            self.set_value(index, value, cx);
        } else if let Some(printed) = &mut self.printed {
            printed.put(index, now, window, cx);
        }
    }

    /// `running`: it can be set now.
    pub(super) fn control(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (sheet, printed) = (draw.sheet, draw.printed);
        let (size, list) = (draw.size(), draw.list());
        let widths = Widths::of(list);
        let cheat = &sheet.cheats()[index];
        let name = printed.rows[index].name.clone();
        let live =
            (draw.live && sheet.is_live(index)) || (draw.editing && self.edited(cx).is_some_and(|kept| kept.mods.contains_key(&cheat.id)));
        let value_color = if live { tk.color.accent.ink } else { tk.color.text_3 };
        match cheat.kind {
            Kind::Toggle => match list {
                true => switch_pair(("toggle", index), name, draw.on(index), cx),
                false => switch(("toggle", index), name, draw.on(index), cx).dense().max_h(px(height(tk, size))),
            }
            .size(size)
            .disabled(!running)
            .on_press(self.action(cx, move |list, _, _, cx| list.flip(index, cx)))
            .into_any_element(),
            Kind::Slider => h_flex()
                .gap(tk.u(1.25))
                .child(div().w(px(TICKS)).flex().justify_end().child(self.ticks(draw, index, running, live, cx)))
                .when_some(printed.input(index), |control, input| {
                    control.child(sized_field(input, name, widths.value, size, running, Some(value_color), cx))
                })
                .into_any_element(),
            Kind::Number if cheat.args.once => self.write(draw, index, running, cx),
            Kind::Text => self.write(draw, index, running, cx),
            Kind::Number if cheat.args.button.is_some() => {
                let label = if cheat.args.button == Some(model::Apply::Add) { key::CHEATS_ADD } else { key::CHEATS_SET };
                h_flex()
                    .gap(gap(tk, size))
                    .when_some(printed.input(index), |control, input| {
                        control.child(sized_field(input, name, widths.field, size, running, None, cx))
                    })
                    .child(self.press(draw, index, label, key::CHEATS_SET_DONE, running, cx))
                    .into_any_element()
            }
            Kind::Number => h_flex()
                .gap(gap(tk, size))
                .child(self.nudge(draw, index, ("decrease", key::DECREASE, Icon::Minus), 0, running, cx))
                .when_some(printed.input(index), |control, input| {
                    control.child(sized_field(input, name, widths.field, size, running, Some(value_color), cx))
                })
                .child(self.nudge(draw, index, ("increase", key::INCREASE, Icon::Plus), 1, running, cx))
                .into_any_element(),
            Kind::Button => self
                .press(draw, index, key::CHEATS_EXECUTE, key::CHEATS_EXECUTE_DONE, running, cx)
                .when(list, |button| button.px(tk.u(3.5)))
                .into_any_element(),
            Kind::Selection => self.selection(draw, index, running, cx),
            Kind::Readout => {
                let game = draw.game.and_then(|game| {
                    if cheat.args.options.is_empty() {
                        return game.text(index);
                    }
                    let at = cheat.args.option_index(game.value(index)?)?;
                    printed.rows[index].options.get(at).cloned()
                });
                let label = game.unwrap_or_else(|| SharedString::from("-"));
                tweak_ui::widgets::clipped(("game-value", index), tweak_ui::Text::Name, label)
                    .max_w(px(widths.select))
                    .text_color(tk.color.accent.ink)
                    .into_any_element()
            }
            // Its row says so in a badge.
            Kind::Unknown => div().into_any_element(),
        }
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
        let said = tf(cx, said, &[("value", i18n::Arg::Str(&value))]);
        Some(div().id(("report", index)).flex_none().child(badge(value, role).small()).tip(tip(said)).into_any_element())
    }

    /// A one-time write takes an explicit Send; a text has the room of a list.
    fn write(&self, draw: &Draw, index: usize, running: bool, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (printed, size) = (draw.printed, draw.size());
        let widths = Widths::of(draw.list());
        let width = if draw.sheet.cheats()[index].kind == Kind::Text { widths.select } else { widths.field };
        let staged = running && printed.fields.get(&index).is_some_and(|field| field.staged);
        let (variant, role) = if staged { (Variant::Solid, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
        h_flex()
            .gap(gap(tk, size))
            .when_some(printed.input(index), |control, input| {
                let field = sized_field(input, printed.rows[index].name.clone(), width, size, running, None, cx);
                control.child(field.when(staged, |field| field.border_color(tk.color.accent.edge)))
            })
            .child(
                button(("send", index), t(cx, key::CHEATS_SEND), variant, role, size, cx)
                    .map(|face| sized_button(face, size, tk))
                    .on_press_unless(!staged, self.action(cx, move |list, _, _, cx| list.send(index, cx))),
            )
            .into_any_element()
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
    ) -> Stateful<gpui_kit::Div> {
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
    fn press(&self, draw: &Draw, index: usize, label: Key, done: Key, running: bool, cx: &Context<Self>) -> Stateful<gpui_kit::Div> {
        let size = draw.size();
        let (caption, role) = if self.is_flashed(index) { (t(cx, done), Role::Accent) } else { (t(cx, label), Role::Neutral) };
        let tk = tokens(cx);
        button(("press", index), caption, Variant::Outline, role, size, cx)
            .map(|face| sized_button(face, size, tk))
            .on_press_unless(!running, self.action(cx, move |list, _, _, cx| list.press_button(index, cx)))
    }

    fn press_button(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((cheat, now)) = self.current(index, cx) else { return };
        // It flashes on `RunEvent::Pressed`, as a hotkey's press does.
        if cheat.kind == Kind::Button {
            return self.to_run(cx, |runs, run, cx| runs.press(run, index, cx));
        }
        let input = self.printed.as_ref().and_then(|printed| printed.input(index));
        if let Some(value) = input.and_then(|input| field_value(input, cheat, now, cx)) {
            self.set_value(index, value, cx);
        }
        self.flash(index, cx);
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

/// The value the field's text means: an untouched one is the value itself, even off the step.
fn field_value(input: &Entity<InputState>, cheat: &Cheat, now: f64, cx: &App) -> Option<f64> {
    let text = input.read(cx).value();
    if text.trim() == number(now) {
        return Some(now);
    }
    parsed(&text, cheat)
}

fn parsed(text: &str, cheat: &Cheat) -> Option<f64> {
    text.trim().parse().ok().and_then(|value| settle(cheat, value))
}

/// A smaller field has tighter sides too.
fn sized_field(
    input: &Entity<InputState>,
    name: SharedString,
    width: f32,
    size: Size,
    running: bool,
    color: Option<Hsla>,
    cx: &App,
) -> TextField {
    let h = height(tokens(cx), size);
    text_field(input, name)
        .w(px(width))
        .h(px(h))
        .when(size != Size::Md, TextField::dense)
        .disabled(!running)
        .when_some(color, |field, color| field.text_color(color))
        .editor(|editor| editor.text_align(TextAlign::Center))
}
