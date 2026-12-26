//! A source's account: whose it is, or that there is none; the way out and in.

use gpui_kit::{Context, Div, SharedString, component::v_flex, prelude::*};
use model::Engine;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Anchor, Press, Size, Variant, anchor, button, clipped, hint, panel, text, tile},
};

use super::SourcesView;
use crate::{
    settings::{index::section, search::row_of},
    ui::{key, say_failure, text::t},
};

/// The account's row, by its source's id.
pub(super) const ACCOUNT: Anchor = Anchor::new("sources-account");

impl SourcesView {
    pub(super) fn has_account(&self, engine: &Engine) -> bool {
        self.owned.registry.account_sources().iter().any(|(source, _)| *source == engine.source)
    }

    pub(super) fn account(&self, engine: &Engine, cx: &Context<Self>) -> Option<Div> {
        if !self.has_account(engine) {
            return None;
        }
        let tk = tokens(cx);
        let account = self.owned.account.read(cx);
        let out = account.signed_out();
        let name = account.user().filter(|_| !out).map(|user| SharedString::from(&user.name));
        let (role, mark) = match name.as_ref().and_then(|name| name.chars().next()) {
            Some(initial) => (Role::Accent, initial.to_uppercase().to_string()),
            None => (Role::Neutral, "-".to_owned()),
        };
        let (name, about) = match name {
            Some(name) => (name, t(cx, key::SOURCES_SIGNED_IN)),
            None if out => (t(cx, key::SOURCES_SIGNED_OUT), t(cx, key::SOURCES_SIGNED_OUT_HINT)),
            None if account.trying() => (t(cx, key::SOURCES_SIGNING_IN), SharedString::default()),
            // The service did not say whose it is.
            None => (t(cx, key::SOURCES_SIGNED_IN), SharedString::default()),
        };
        let words = v_flex().flex_1().min_w_0().child(clipped("account-name", Text::Name, name).text_color(tk.color.text_1));
        // The first answer has not come: neither.
        let action = (out || account.user().is_some() || !account.trying()).then(|| match out {
            true => button("account-sign-in", t(cx, key::SIGNED_OUT_SIGN_IN), Variant::Solid, Role::Accent, Size::Sm, cx)
                .on_press_unless(account.trying(), cx.listener(|view, _, window, cx| (view.owned.sign_in)(window, cx))),
            false => button("account-sign-out", t(cx, key::SOURCES_SIGN_OUT), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(
                cx.listener(|view, _, window, cx| {
                    let left = view.owned.account.update(cx, |account, cx| account.sign_out(cx));
                    say_failure(left, key::SOURCES_SIGN_OUT_FAILED, window, cx);
                }),
            ),
        });
        let card = panel(cx)
            .flex()
            .items_center()
            .gap(tk.u(3.5))
            .px(tk.u(4.))
            .py(tk.u(3.5))
            .child(tile(role, 38., cx).child(text(Text::Heading, mark, cx)))
            .child(words.when(!about.is_empty(), |words| words.child(hint(about, cx))))
            .children(action);
        let card = anchor(row_of(ACCOUNT, &engine.source), card);
        Some(section(key::SOURCES_ACCOUNT, cx).child(v_flex().pt(tk.u(2.)).pb(tk.u(2.5)).child(card)))
    }
}
