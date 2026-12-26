//! The fields of the rows in view, and what is typed in them: an ordinary one sets its value on Enter or when left, a
//! one-time write waits for its Send.

use std::mem;

use client::trainer::settle;
use gpui_kit::{
    App, Context, Entity, Focusable, Window,
    component::input::{InputEvent, InputState},
    prelude::*,
};
use model::{Cheat, Kind};

use crate::{
    cheats::{
        CheatList,
        printed::{Field, number_input, text_input},
    },
    ui::{
        key,
        text::{number, t},
    },
};

impl CheatList {
    pub(in crate::cheats) fn mount_field(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.sheet(cx) else { return };
        let (Some(printed), Some(shown)) = (&mut self.printed, &self.shown) else { return };
        let cheat = &sheet.cheats()[index];
        if sheet.unsupported(index) || !matches!(cheat.kind, Kind::Number | Kind::Slider | Kind::Text) {
            return;
        }
        let kept = shown.kept.get(&index).copied();
        if shown.editing && kept.is_none() {
            return;
        }
        let value = kept.unwrap_or_else(|| {
            if cheat.kind != Kind::Slider {
                return sheet.values[index];
            }
            let report = self.runs.read(cx).readout(&printed.game, cx).and_then(|readout| readout.read(cx).value(index));
            sheet.current(index, report)
        });
        if let Some(field) = printed.fields.get_mut(&index) {
            field.mounted = true;
            if cheat.kind == Kind::Slider && field.shown != value && !field.input.focus_handle(cx).is_focused(window) {
                field.put(value, window, cx);
            }
            return;
        }
        let once = cheat.args.once;
        let draft = printed.drafts.remove(&index).map(|draft| draft.text);
        let staged = once && draft.as_ref().is_some_and(|text| !text.trim().is_empty());
        let (kind, bytes, size) = (cheat.kind, cheat.args.bytes, cheat.args.size);
        let input = cx.new(|cx| {
            let (input, hint) = match kind {
                Kind::Text if bytes => (text_input(bytes, size, window, cx), key::CHEATS_BYTES),
                Kind::Text => (text_input(bytes, size, window, cx), key::CHEATS_TEXT),
                _ => (number_input(window, cx), key::CHEATS_VALUE),
            };
            let input = if once { input.placeholder(t(cx, hint)) } else { input };
            match draft {
                Some(draft) => input.default_value(draft),
                None if once => input,
                None => input.default_value(number(value)),
            }
        });
        let typed = cx.subscribe_in(&input, window, move |list, input, event: &InputEvent, window, cx| {
            list.field_event(index, input, event, window, cx);
        });
        printed.fields.insert(index, Field { input, shown: value, once, mounted: true, staged, _typed: typed });
    }

    fn field_event(&mut self, index: usize, input: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(printed) = &mut self.printed else { return };
        let Some(field) = printed.fields.get_mut(&index).filter(|field| field.input == *input) else { return };
        match event {
            InputEvent::Change if field.once => {
                let holds = !input.read(cx).value().trim().is_empty();
                if field.staged != holds {
                    field.staged = holds;
                    cx.notify();
                }
            }
            // Ctrl+F blurs after prepaint, when the previous focus may already be offscreen.
            InputEvent::PressEnter { .. } | InputEvent::Blur
                if !field.once && self.shown.as_ref().is_some_and(|shown| shown.contains(index)) =>
            {
                self.typed(index, input, window, cx);
            }
            _ => {}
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

    /// The number typed for a one-time write.
    fn draft(&self, index: usize, cx: &App) -> Option<f64> {
        let (cheat, _) = self.current(index, cx).filter(|(cheat, _)| cheat.args.once)?;
        parsed(&self.printed.as_ref()?.text(index, cx)?, cheat)
    }

    pub(super) fn send(&mut self, index: usize, cx: &mut Context<Self>) {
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
    pub(in crate::cheats) fn written(&mut self, index: usize, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.printed.as_ref().and_then(|printed| printed.text(index, cx)).as_deref() == Some(text) {
            self.clear_draft(index, window, cx);
        }
    }

    /// The acknowledgement may arrive offscreen or after the user typed another value.
    pub(in crate::cheats) fn sent(&mut self, index: usize, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft(index, cx) == Some(value) {
            self.clear_draft(index, window, cx);
        }
    }

    fn clear_draft(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(printed) = &mut self.printed else { return };
        printed.drafts.remove(&index);
        if let Some(field) = printed.fields.get_mut(&index) {
            field.input.update(cx, |input, cx| input.set_value("", window, cx));
            if mem::take(&mut field.staged) {
                cx.notify();
            }
        }
    }
}

/// The value the field's text means: an untouched one is the value itself, even off the step.
pub(super) fn field_value(input: &Entity<InputState>, cheat: &Cheat, now: f64, cx: &App) -> Option<f64> {
    let text = input.read(cx).value();
    if text.trim() == number(now) {
        return Some(now);
    }
    parsed(&text, cheat)
}

fn parsed(text: &str, cheat: &Cheat) -> Option<f64> {
    text.trim().parse().ok().and_then(|value| settle(cheat, value))
}
