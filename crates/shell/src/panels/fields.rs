//! The controls that hold a value. What the plugin reads back is over what the hand did; a slider tells once let go.

use std::time::Duration;

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FocusHandle, SharedString, Styled, Subscription, Task, Window,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
};
use model::panels::{Role, RowId, Scalar, Sizing, Tone, Typed, valid_text};
use serde_json::Value;
use tweak_ui::{
    tokens,
    widgets::{Dropdown, MenuEvent, Size, Slider, SliderLook, icon, keycap, segmented, stepper, switch_pair, switch_row, tabs, text_field},
};

use super::{
    Panel, Space,
    draw::{At, explained, said, sized},
    page::{Choices, ControlFace, KindFace, Steps},
};
use crate::ui::{assets::Icon, key, select::select_face, text::t};

/// From this many on a select has a search.
const SEARCHED: usize = 12;
/// A value moved by keys or a wheel is told once it rests.
const REST: Duration = Duration::from_millis(350);

pub(super) struct Editor {
    state: Entity<InputState>,
    typed: Typed,
    limit: u16,
    action: Option<std::sync::Arc<str>>,
    placeholder: SharedString,
    told: SharedString,
    _events: Subscription,
}

/// What a hand holds until it lets go.
pub(super) struct Sliding {
    key: SharedString,
    row: Option<RowId>,
    action: std::sync::Arc<str>,
    value: f64,
    readout: SharedString,
    _rest: Task<()>,
}

impl Editor {
    fn new(key: SharedString, face: &ControlFace, text: SharedString, window: &mut Window, cx: &mut Context<Panel>) -> Option<Self> {
        let KindFace::Input { typed, placeholder, limit, .. } = &face.kind else { return None };
        let (typed, limit, placeholder) = (*typed, *limit, placeholder.clone().unwrap_or_default());
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder.clone())
                .default_value(text.clone())
                .validate(move |text, _| valid_text(text) && text.chars().count() <= limit.into() && fits(typed, text))
        });
        let events = cx.subscribe(&state, move |panel, state, event: &InputEvent, cx| {
            let text = state.read(cx).value();
            match event {
                InputEvent::Change => {
                    if panel.kept.hold(&key, &text) {
                        panel.follow(model::panels::INPUT, cx);
                    }
                }
                InputEvent::PressEnter { .. } | InputEvent::Blur => panel.entered(&key, text, matches!(event, InputEvent::Blur), cx),
                InputEvent::Focus => {}
            }
        });
        Some(Self { state, typed, limit, action: face.action.clone(), placeholder, told: text, _events: events })
    }

    pub(super) fn has_focus(&self, window: &Window, cx: &App) -> bool {
        gpui_kit::Focusable::focus_handle(&self.state, cx).is_focused(window)
    }

    fn sync(&mut self, face: &ControlFace, value: &str, window: &mut Window, cx: &mut App) {
        let KindFace::Input { placeholder, .. } = &face.kind else { return };
        self.action.clone_from(&face.action);
        let placeholder = placeholder.clone().unwrap_or_default();
        if self.placeholder != placeholder {
            self.placeholder = placeholder.clone();
            self.state.update(cx, |state, cx| state.set_placeholder(placeholder, window, cx));
        }
        if self.state.read(cx).value() != value {
            self.told = value.to_owned().into();
            self.state.update(cx, |state, cx| state.set_value(value.to_owned(), window, cx));
        }
    }

    fn is(&self, face: &ControlFace) -> bool {
        matches!(&face.kind, KindFace::Input { typed, limit, .. } if (*typed, *limit) == (self.typed, self.limit))
    }
}

fn fits(typed: Typed, text: &str) -> bool {
    typed != Typed::Number || text.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | ','))
}

impl Panel {
    /// Enter tells what it holds, and leaving it what has changed since.
    fn entered(&mut self, key: &SharedString, text: SharedString, left: bool, cx: &mut Context<Self>) {
        let Some(editor) = self.editors.get_mut(key) else { return };
        if left && editor.told == text {
            return;
        }
        editor.told = text.clone();
        let Some(action) = editor.action.clone() else { return };
        let number = text.replace(',', ".").parse::<f64>().ok().and_then(serde_json::Number::from_f64);
        let value = match (editor.typed, number) {
            (Typed::Number, Some(number)) => Value::Number(number),
            _ => Value::String(text.to_string()),
        };
        self.tell(&action, value, None, cx);
    }

    pub(super) fn control(
        &mut self,
        key: SharedString,
        face: &ControlFace,
        size: Sizing,
        at: At,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = face.label.clone().unwrap_or_else(|| key.clone());
        let single = matches!(face.kind, KindFace::Toggle | KindFace::Slider(_) | KindFace::Select { .. });
        let focus = (single && !face.disabled).then(|| self.stop(&at, &key, "stop", window, cx));
        let (body, wide) = match &face.kind {
            KindFace::Toggle => (self.toggle(key, name, face, &at, focus.as_ref(), cx), face.label.is_some()),
            KindFace::Steps(steps) => (self.steps(key, face, steps, &at, window, cx), face.label.is_some()),
            KindFace::Slider(steps) => (self.slider(key, face, steps, &at, focus.as_ref(), cx), true),
            KindFace::Tabs(options) => {
                let bumpers = self.bumpers.clone().filter(|_| self.is_large() && self.strip_key().as_ref() == Some(&key));
                let strip = self.strip(key, name, face, options, cx);
                let Some(caps) = bumpers else { return sized(strip, size, true, &at, cx).into_any_element() };
                let [before, after] = caps.map(|cap| keycap(cap.clone(), cap, cx).flex_none());
                let line = div().flex().items_center().gap(tokens(cx).u(2.)).child(before).child(strip).child(after);
                return sized(line, size, false, &at, cx).into_any_element();
            }
            KindFace::Segmented(options) => {
                let picked = self.on_pick(&key, face, options, None, cx);
                let track = segmented(key, name, options.labels.iter().cloned(), options.current.unwrap_or_default(), picked);
                (track.size(self.size()).disabled(face.disabled).into_any_element(), face.label.is_some())
            }
            KindFace::Select { options, placeholder } => {
                let select = self.select(key, face, (options, placeholder.clone()), at.id(), focus.as_ref(), cx);
                (select, face.label.is_some())
            }
            KindFace::Input { error, .. } => {
                let field = self.input(key, name, face, &at, window, cx);
                let tk = tokens(cx);
                let label = face.label.clone().map(|label| said(label, Role::Hint, Tone::Normal, 1, cx));
                let below = error.clone().map(|error| (error, Tone::Bad)).or_else(|| face.hint.clone().map(|hint| (hint, Tone::Normal)));
                let below = below.map(|(words, tone)| said(words, Role::Hint, tone, 2, cx));
                let field = div().flex().flex_col().gap(tk.u(1.5)).children(label).child(field).children(below);
                return sized(field, size, true, &at, cx).into_any_element();
            }
        };
        let line = if self.switch_line(face) { body } else { self.labelled(face, body, cx).into_any_element() };
        let line = sized(div().id("control").child(line), size, wide, &at, cx);
        let line = line.when_some(focus, |line, focus| self.reach.stop(line, &focus));
        explained(line, face.reason.clone().filter(|_| face.disabled))
    }

    /// A control's name and what explains it at the left, the control at the right.
    fn labelled(&self, face: &ControlFace, control: AnyElement, cx: &App) -> Div {
        let tk = tokens(cx);
        let Some(label) = face.label.clone() else { return div().child(control) };
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(said(label, Role::Heading, Tone::Normal, 1, cx))
            .children(face.hint.clone().map(|hint| said(hint, Role::Hint, Tone::Normal, 1, cx)));
        div().w_full().flex().items_center().gap(tk.u(3.)).child(words).child(div().flex_none().child(control))
    }

    fn size(&self) -> Size {
        match self.space {
            Space::Line => Size::Sm,
            _ => Size::Md,
        }
    }

    pub(super) fn switch_line(&self, face: &ControlFace) -> bool {
        self.is_large() && face.label.is_some() && matches!(face.kind, KindFace::Toggle)
    }

    fn toggle(
        &mut self,
        key: SharedString,
        name: SharedString,
        face: &ControlFace,
        at: &At,
        focus: Option<&FocusHandle>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = face.value.is_true();
        let (action, row, revision) = (face.action.clone().unwrap_or_default(), at.id().cloned(), self.page.revision);
        let toggle = cx.listener(move |panel, _: &gpui_kit::ClickEvent, _, cx| {
            if panel.page.revision == revision {
                panel.tell(&action, Value::Bool(!on), row.as_ref(), cx);
            }
        });
        if self.switch_line(face) {
            let row = switch_row(key, name, on).when_some(face.hint.clone(), |row, hint| row.hint(hint));
            row.disabled(face.disabled).when_some(focus, |row, f| row.track_focus(f)).on_press(toggle).into_any_element()
        } else {
            let pair = switch_pair(key, name, on, cx).size(self.size());
            pair.disabled(face.disabled).when_some(focus, |pair, f| pair.track_focus(f)).on_press(toggle).into_any_element()
        }
    }

    fn current(&self, key: &SharedString, face: &ControlFace, at: &At) -> (f64, SharedString) {
        match self.sliding.as_ref().filter(|held| held.key == *key && held.row.as_ref() == at.id()) {
            Some(held) => (held.value, held.readout.clone()),
            None => (if let Scalar::Number(n) = face.value { n } else { 0. }, face.readout.clone()),
        }
    }

    fn steps(
        &mut self,
        key: SharedString,
        face: &ControlFace,
        steps: &Steps,
        at: &At,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (value, readout) = self.current(&key, face, at);
        let name = face.label.clone().unwrap_or_else(|| key.clone());
        let stops = (!face.disabled).then(|| ["less", "more"].map(|part| self.stop(at, &key, part, window, cx)));
        let change = self.number_change(key.clone(), face, at, steps, cx);
        stepper(key, name, value, (steps.min, steps.max), steps.step, change)
            .label(move |_| readout.clone())
            .disabled(face.disabled)
            .when_some(stops, |stepper, stops| stepper.reach(&self.reach, stops))
            .into_any_element()
    }

    fn slider(
        &mut self,
        key: SharedString,
        face: &ControlFace,
        steps: &Steps,
        at: &At,
        focus: Option<&FocusHandle>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = face.label.clone().unwrap_or_else(|| key.clone());
        let (value, readout) = self.current(&key, face, at);
        let range = (steps.min as f32, steps.max as f32);
        let change = self.number_change(key.clone(), face, at, steps, cx);
        let slider = Slider::new(key, name, value as f32, range, move |to, window, cx| change(to.into(), window, cx));
        let slider =
            slider.look(SliderLook::Rail).when_some(focus, |slider, f| slider.track_focus(f)).when_some(steps.stops(), Slider::steps);
        let tk = tokens(cx);
        let shown = said(readout, Role::Code, Tone::Normal, 1, cx).min_w(tk.u(10.)).text_right();
        div()
            .flex()
            .items_center()
            .gap(tk.u(3.))
            .child(slider.disabled(face.disabled).flex_1().min_w(tk.u(30.)))
            .child(shown)
            .into_any_element()
    }

    fn number_change(
        &self,
        key: SharedString,
        face: &ControlFace,
        at: &At,
        steps: &Steps,
        cx: &Context<Self>,
    ) -> impl Fn(f64, &mut Window, &mut App) + use<> {
        let (owner, row, action) = (cx.weak_entity(), at.id().cloned(), face.action.clone().unwrap_or_default());
        let scale = steps.clone();
        move |value, _, cx| {
            let to = scale.settle(value);
            let _ = owner.update(cx, |panel, cx| panel.slide(key.clone(), action.clone(), row.clone(), &scale, to, cx));
        }
    }

    /// Shows at once and tells when it rests: a game is not written to on every pixel of a drag.
    fn slide(
        &mut self,
        key: SharedString,
        action: std::sync::Arc<str>,
        row: Option<RowId>,
        scale: &Steps,
        value: f64,
        cx: &mut Context<Self>,
    ) {
        if self.sliding.as_ref().is_some_and(|held| held.key != key || held.row != row) {
            self.finish_slide(cx);
        }
        let readout = scale.words(value).into();
        let rest = cx.spawn(async move |panel, cx| {
            cx.background_executor().timer(REST).await;
            let _ = panel.update(cx, Self::finish_slide);
        });
        self.sliding = Some(Sliding { key, row, action, value, readout, _rest: rest });
        cx.notify();
    }

    fn finish_slide(&mut self, cx: &mut Context<Self>) {
        if let Some(held) = self.sliding.take() {
            self.tell(&held.action, held.value.into(), held.row.as_ref(), cx);
            cx.notify();
        }
    }

    fn strip(
        &mut self,
        key: SharedString,
        name: SharedString,
        face: &ControlFace,
        options: &Choices,
        cx: &mut Context<Self>,
    ) -> tweak_ui::widgets::Tabs {
        let picked = self.on_pick(&key, face, options, None, cx);
        let mut strip = tabs(key, name, options.labels.iter().cloned(), options.current.unwrap_or_default(), picked);
        for (at, count) in options.rows.iter().enumerate().filter_map(|(at, option)| Some((at, option.count.clone()?))) {
            strip = strip.badge(at, count.clone(), said(count, Role::Label, Tone::Normal, 1, cx));
        }
        strip
    }

    fn select(
        &self,
        key: SharedString,
        face: &ControlFace,
        (options, placeholder): (&Choices, Option<SharedString>),
        row: Option<&RowId>,
        focus: Option<&FocusHandle>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let name = face.label.clone().unwrap_or_else(|| key.clone());
        let picked = self.on_pick(&key, face, options, row, cx);
        let (owner, opened) = (cx.weak_entity(), focus.cloned());
        let on_event = move |event: MenuEvent, window: &mut Window, cx: &mut App| {
            let open = match event {
                MenuEvent::Open(open) => open,
                MenuEvent::Pick(at) => {
                    picked(at, window, cx);
                    false
                }
            };
            let _ = owner.update(cx, |panel, cx| {
                if open || panel.open == opened {
                    panel.open = if open { opened.clone() } else { None };
                    cx.notify();
                }
            });
        };
        let open = focus.is_some() && self.open.as_ref() == focus;
        let empty = placeholder.unwrap_or_else(|| name.clone());
        let trigger = |label: SharedString| {
            select_face(key, if label.is_empty() { empty } else { label }, cx).when_some(focus, |trigger, f| trigger.track_focus(f))
        };
        let select = if options.labels.len() < SEARCHED {
            Dropdown::new(trigger, name, options.labels.iter().cloned(), options.current, on_event)
        } else {
            Dropdown::windowed(trigger, name, options.labels.clone(), options.current, tokens(cx).px(300.), on_event)
                .search(t(cx, key::PICKER_FIND_TITLE), t(cx, key::PICKER_NONE))
        };
        select.open(open).disabled(face.disabled).into_any_element()
    }

    fn on_pick(
        &self,
        key: &SharedString,
        face: &ControlFace,
        options: &Choices,
        row: Option<&RowId>,
        cx: &Context<Self>,
    ) -> impl Fn(usize, &mut Window, &mut App) + use<> {
        let (owner, key, action, disabled) = (cx.weak_entity(), key.clone(), face.action.clone(), face.disabled);
        let (row, revision, choices) = (row.cloned(), self.page.revision, options.rows.clone());
        move |at, _, cx| {
            let Some(choice) = choices.get(at).filter(|_| !disabled) else { return };
            let _ = owner.update(cx, |panel, cx| {
                if panel.page.revision == revision {
                    panel.pick(&key, action.as_deref(), &choice.id, row.as_ref(), cx);
                }
            });
        }
    }

    fn input(
        &mut self,
        key: SharedString,
        name: SharedString,
        face: &ControlFace,
        at: &At,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let value = self.kept.value(&key);
        if self.editors.get(&key).is_none_or(|editor| !editor.is(face)) {
            let Some(editor) = Editor::new(key.clone(), face, SharedString::from(&value), window, cx) else {
                return div().into_any_element();
            };
            self.editors.insert(key.clone(), editor);
        }
        let Some(editor) = self.editors.get_mut(&key) else { return div().into_any_element() };
        editor.sync(face, &value, window, cx);
        let tk = tokens(cx);
        let bad = matches!(&face.kind, KindFace::Input { error: Some(_), .. });
        let field = text_field(&editor.state, name).disabled(face.disabled).when(bad, |field| field.border_color(tk.color.danger.base));
        let focus = gpui_kit::Focusable::focus_handle(&editor.state, cx);
        let field = match editor.typed {
            Typed::Search => field.leading(icon(Icon::Search.path(), 14., tk.color.text_3)),
            _ => field,
        };
        if !face.disabled {
            self.attend(at, &key, &focus, window, cx);
        }
        div().w_full().child(field).when(!face.disabled, |field| self.reach.stop(field, &focus)).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use super::*;
    use crate::panels::Action;

    #[test]
    fn moving_to_another_row_commits_the_last_step_of_each_row() {
        let mut cx = gpui_kit::TestAppContext::single();
        let panel = cx.new(|cx| Panel::new(Space::Whole, Rc::new(|_, _| None), cx));
        let sent = Rc::new(RefCell::new(Vec::new()));
        let _events = cx.update(|cx| {
            let sent = sent.clone();
            cx.subscribe(&panel, move |_, action: &Action, _| sent.borrow_mut().push((action.row.clone(), action.value.clone())))
        });
        let scale = Steps { min: 0., max: 10., step: 0.5, unit: None };
        panel.update(&mut cx, |panel, cx| {
            for (row, value) in [(9, 1.), (9, 1.5), (4, 2.5)] {
                panel.slide("rate".into(), "set".into(), Some(RowId::Number(row)), &scale, value, cx);
            }
        });
        cx.executor().run_until_parked();
        cx.executor().advance_clock(REST);
        cx.executor().run_until_parked();
        assert_eq!(*sent.borrow(), [(Some(9.into()), 1.5.into()), (Some(4.into()), 2.5.into())]);
    }
}
