//! An engine's OFF/ON pair, locked with a caption why.

use client::engines::Refused;
use gpui_kit::{App, Context, Div, component::h_flex, prelude::*};
use tweak_ui::{
    Text, tokens,
    widgets::{Anchor, Anchored, anchor, hint, switch_pair, text as drawn},
};

use super::SourcesView;
use crate::{
    settings::{label, search::row_of},
    ui::{
        key,
        text::{t, text},
    },
};

/// An engine's row, by its id.
pub(super) const ENGINE: Anchor = Anchor::new("sources-engine");

impl SourcesView {
    pub(super) fn engine_row(&self, at: usize, cx: &mut Context<Self>) -> Anchored<Div> {
        let tk = tokens(cx);
        let engines = self.owned.engines.read(cx);
        let (engine, is_on) = &engines.list()[at];
        let (id, is_on) = (engine.id.clone(), *is_on);
        let last = is_on && engines.enabled().count() == 1;
        let why = match engines.refused(&engine.id) {
            Some(Refused::Held) => Some(key::SOURCES_HELD),
            _ => last.then_some(key::SOURCES_LAST_ON),
        };
        let name = text(cx, &engine.name);
        let pair = switch_pair(("engine", at), name.clone(), is_on, cx)
            .disabled(last || engines.switching())
            .on_press(cx.listener(move |view, _, _, cx| view.owned.engines.update(cx, |engines, cx| engines.set(id.clone(), !is_on, cx))));
        let why = why.map(|why| drawn(Text::Hint, t(cx, why), cx).text_color(tk.color.warning.ink));
        let info = label(name, text(cx, &engine.hint), cx).flex_1().min_w_0().children(why);
        let row = h_flex().py(tk.u(4.)).gap(tk.u(4.)).border_b_1().border_color(tk.color.stroke_1).child(info).child(pair);
        anchor(row_of(ENGINE, &engine.id), row)
    }

    /// Under the switch of an engine that is off.
    pub(super) fn kept(&self, cx: &App) -> Div {
        hint(t(cx, key::SOURCES_OFF_KEPT), cx).py(tokens(cx).u(3.))
    }
}
