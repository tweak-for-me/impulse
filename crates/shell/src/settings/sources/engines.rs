//! The engines on the SOURCES tab: a row per engine available here, its OFF/ON pair locked with a caption why.

use client::engines::Refused;
use gpui_kit::{App, Context, Div, component::h_flex, prelude::*};
use tweak_ui::{
    Text, tokens,
    widgets::{Anchor, Anchored, anchor, hint, switch_pair, text as drawn},
};

use crate::{
    settings::{
        Setting, SettingsView,
        index::section,
        label,
        search::{Named, row_of},
    },
    ui::{
        key,
        text::{t, text},
    },
};

/// The section, found by its name: the engines it lists are no fixed settings.
pub(super) const ENGINES: Setting = Setting::bare(key::SOURCES_ENGINES);
/// An engine's row, by its id.
const ENGINE: Anchor = Anchor::new("sources-engine");

impl SettingsView {
    pub(super) fn engine_rows(&self, cx: &mut Context<Self>) -> Anchored<Div> {
        let tk = tokens(cx);
        let engines = self.engines.read(cx);
        let on = engines.enabled().count();
        let rows: Vec<_> = engines
            .list()
            .iter()
            .enumerate()
            .map(|(at, (engine, is_on))| {
                let (id, is_on, last) = (engine.id.clone(), *is_on, *is_on && on == 1);
                let why = match engines.refused(&engine.id) {
                    Some(Refused::Held) => Some(key::SOURCES_HELD),
                    _ => last.then_some(key::SOURCES_LAST_ON),
                };
                let name = text(cx, &engine.name);
                let pair = switch_pair(("engine", at), name.clone(), is_on, cx).disabled(last || engines.switching()).on_press(
                    cx.listener(move |view, _, _, cx| view.engines.update(cx, |engines, cx| engines.set(id.clone(), !is_on, cx))),
                );
                let why = why.map(|why| drawn(Text::Hint, t(cx, why), cx).text_color(tk.color.warning.ink));
                let info = label(name, text(cx, &engine.hint), cx).flex_1().min_w_0().children(why);
                anchor(row_of(ENGINE, &engine.id), h_flex().py(tk.u(2.5)).gap(tk.u(4.)).child(info).child(pair))
            })
            .collect();
        let kept = hint(t(cx, key::SOURCES_OFF_KEPT), cx).pt(tk.u(1.)).pb(tk.u(4.));
        anchor(ENGINES.anchor(), section(ENGINES.title, cx).children(rows).child(kept))
    }

    /// The engines as the search finds them, by what their rows say.
    pub(in crate::settings) fn engines_named(&self, cx: &App) -> Vec<Named> {
        let engines = self.engines.read(cx).list().iter();
        engines.map(|(engine, _)| Named::new(row_of(ENGINE, &engine.id), &engine.name, &engine.hint, cx)).collect()
    }
}
