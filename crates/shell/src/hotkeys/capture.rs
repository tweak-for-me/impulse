//! Binding a hotkey by pressing it: the capture takes every key and button until it ends, and hides them from every app.

use client::bindings::{Choice, Target};
use futures::StreamExt;
use gpui_kit::{Context, Task, Window};
use keyhook::{Outcome, Step};
use model::Chord;

use super::Hotkeys;

pub(super) struct Capturing {
    target: Target,
    held: Option<Chord>,
    _steps: Task<()>,
}

impl Hotkeys {
    pub fn capturing(&self) -> Option<&Target> {
        self.capture.as_ref().map(|capture| &capture.target)
    }

    /// What `target`, being bound, holds so far.
    pub fn held(&self, target: &Target) -> Option<Option<Chord>> {
        self.capture.as_ref().filter(|capture| capture.target == *target).map(|capture| capture.held)
    }

    /// Starts binding `target`; its outcome is bound as the capture ends. Nothing when the window is not active, or
    /// when it was being bound: a second click ends that.
    pub fn capture(&mut self, target: Target, window: &Window, cx: &mut Context<Self>) {
        let again = self.capturing() == Some(&target);
        self.cancel(cx);
        // Only the active window's user may be typing for it.
        if again || !window.is_window_active() || !self.available(&target) {
            return;
        }
        let mut steps = self.input.update(cx, |input, cx| input.capture(cx));
        let task = cx.spawn(async move |hotkeys, cx| {
            while let Some(step) = steps.next().await {
                if hotkeys.update(cx, |hotkeys, cx| hotkeys.step(step, cx)).is_err() {
                    return;
                }
            }
            // Ended with no answer (the hook could not start): the cap waits for no keys.
            hotkeys.update(cx, |hotkeys, cx| hotkeys.cancel(cx)).ok();
        });
        self.capture = Some(Capturing { target, held: None, _steps: task });
        cx.notify();
    }

    /// Ends a capture, and closes a hotkey's menu.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.end_capture(cx).is_some() | self.menu.take().is_some() {
            cx.notify();
        }
    }

    fn end_capture(&mut self, cx: &mut Context<Self>) -> Option<Capturing> {
        let capture = self.capture.take();
        if capture.is_some() {
            self.input.update(cx, |input, cx| input.end_capture(cx));
        }
        capture
    }

    fn step(&mut self, step: Step, cx: &mut Context<Self>) {
        match step {
            Step::Preview(held) => {
                if let Some(capture) = &mut self.capture {
                    capture.held = held;
                }
            }
            Step::Done(outcome) => {
                let Some(Capturing { target, .. }) = self.end_capture(cx) else { return };
                let choice = match outcome {
                    Outcome::Cancelled => None,
                    Outcome::Reset => Some(Choice::Default),
                    Outcome::Unbound => Some(Choice::Unbound),
                    Outcome::Bound(chord) => Some(Choice::Bound(chord)),
                };
                if let Some(choice) = choice {
                    self.choose(&target, choice, cx);
                }
            }
        }
        cx.notify();
    }
}
