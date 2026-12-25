//! The Agree step: everyone's risk and each account source's terms, apart, each with its box.

use std::collections::HashSet;

use client::Registry;
use gpui_kit::{
    App, Context, Div, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::{Arg, Key};
use model::{SourceId, Text as Words};
use tweak_ui::{
    Text, tokens,
    widgets::{checkbox, panel, text},
};

use super::view::FirstRunView;
use crate::{
    settings::{Owed, Settings},
    ui::{
        key,
        text::{self as words, t},
    },
};

/// An account half's line, which names its source.
pub fn account_line(cx: &App, key: Key, source: &str) -> SharedString {
    words::tf(cx, key, &[("sources", Arg::Str(source))])
}

/// The step as it was entered: what Continue records, and the boxes ticked.
pub struct Shown {
    /// Exactly the halves shown not agreed before.
    owed: Option<Owed>,
    /// Every account source, `true` when agreed before (ticked, locked).
    accounts: Vec<(SourceId, Words, bool)>,
    risk: bool,
    ticked: HashSet<SourceId>,
}

impl Shown {
    pub fn take(settings: &Settings, registry: &Registry) -> Self {
        let owed = settings.owed();
        let owes = |id: &SourceId| owed.as_ref().is_some_and(|owed| owed.accounts.iter().any(|(owed, _)| owed == id));
        let accounts = registry.account_sources().into_iter().map(|(id, name)| (id.clone(), name, !owes(&id))).collect();
        let risk = !owed.as_ref().is_some_and(|owed| owed.risk);
        Self { owed, accounts, risk, ticked: HashSet::new() }
    }

    /// Every box is ticked.
    pub fn ready(&self) -> bool {
        self.risk && self.accounts.iter().all(|(id, _, before)| *before || self.ticked.contains(id))
    }

    pub fn owed(&self) -> Option<&Owed> {
        self.owed.as_ref()
    }
}

impl FirstRunView {
    pub(super) fn agree_step(&self, cx: &mut Context<Self>) -> Div {
        let Some(shown) = &self.shown else { return v_flex() };
        let accounts = (0..shown.accounts.len()).map(|at| Self::account_half(shown, at, cx));
        v_flex().gap(tokens(cx).u(6.)).child(Self::risk_half(shown, cx)).children(accounts)
    }

    fn risk_half(shown: &Shown, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let before = !shown.owed.as_ref().is_some_and(|owed| owed.risk);
        let understand = checkbox("first-risk", t(cx, key::DISCLAIMER_UNDERSTAND), shown.risk, cx).labelled().disabled(before).on_press(
            cx.listener(|view, _, _, cx| {
                if let Some(shown) = &mut view.shown {
                    shown.risk = !shown.risk;
                    cx.notify();
                }
            }),
        );
        half(cx)
            .child(text(Text::Eyebrow, t(cx, key::DISCLAIMER_EVERYONE), cx).text_color(tk.color.text_3))
            .child(text(Text::Body, t(cx, key::DISCLAIMER_RISK), cx).text_color(tk.color.text_1))
            .child(understand)
    }

    fn account_half(shown: &Shown, at: usize, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (id, name, before) = &shown.accounts[at];
        let name = words::text(cx, name);
        let line = |key| account_line(cx, key, &name);
        let list = |head: Key, keys: &[Key], ink| {
            let lines = keys.iter().map(|&key| text(Text::Hint, line(key), cx).text_color(tk.color.text_2));
            v_flex().flex_1().min_w_0().gap(tk.u(1.)).child(text(Text::Label, line(head), cx).text_color(ink)).children(lines)
        };
        let lists = h_flex()
            .gap(tk.u(6.))
            .items_start()
            .child(list(key::DISCLAIMER_DOES, &key::DISCLAIMER_DOES_LIST, tk.color.success.ink))
            .child(list(key::DISCLAIMER_NOT, &key::DISCLAIMER_NOT_LIST, tk.color.danger.ink));
        let id = id.clone();
        let agree = checkbox(("first-account", at), t(cx, key::DISCLAIMER_ACCEPT), *before || shown.ticked.contains(&id), cx)
            .labelled()
            .disabled(*before)
            .on_press(cx.listener(move |view, _, _, cx| {
                if let Some(shown) = &mut view.shown {
                    if !shown.ticked.remove(&id) {
                        shown.ticked.insert(id.clone());
                    }
                    cx.notify();
                }
            }));
        half(cx)
            .child(text(Text::Eyebrow, line(key::DISCLAIMER_ACCOUNT), cx).text_color(tk.color.text_3))
            .child(text(Text::Body, line(key::DISCLAIMER_LEAD), cx).text_color(tk.color.text_1))
            .child(lists)
            .child(agree)
    }
}

fn half(cx: &App) -> Div {
    let tk = tokens(cx);
    panel(cx).flex().flex_col().gap(tk.u(3.)).px(tk.u(5.)).py(tk.u(4.5))
}
