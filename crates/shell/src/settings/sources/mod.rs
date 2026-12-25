//! The SOURCES tab: the engines, their folders and the components; the imported tables come under it.

mod engines;
mod folders;

use gpui_kit::{App, Context, IntoElement, component::v_flex, prelude::*};
use tweak_ui::{
    tokens,
    widgets::{Anchor, anchor, rows},
};

use super::{
    Setting, SettingsView,
    index::section,
    search::{Named, row_of},
};
use crate::{
    setup,
    ui::{key, section_head},
};
use engines::ENGINES;

/// A component's row, by its id.
const PART: Anchor = Anchor::new("sources-part");

impl SettingsView {
    pub(super) fn sources_listed() -> Vec<Setting> {
        vec![ENGINES]
    }

    pub(super) fn sources(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let engines = self.engine_rows(cx);
        let folders = self.folder_rows(cx);
        let parts = self.setup.read(cx).parts();
        let tk = tokens(cx);
        let folders = (!folders.is_empty()).then(|| section(key::SOURCES_FOLDERS, cx).children(folders));
        let components = (!parts.is_empty()).then(|| {
            let anchored =
                setup::rows(&self.setup, |_| true, cx).into_iter().zip(parts).map(|(row, part)| anchor(row_of(PART, &part.id), row));
            v_flex()
                .pb(tk.u(2.))
                .border_b_1()
                .border_color(tk.color.stroke_1)
                .child(section_head(key::SETUP_TITLE, parts.len(), cx).children(setup::updates(&self.setup, cx)))
                .child(rows().flush().rows(anchored))
        });
        v_flex().child(engines).children(folders).children(components)
    }

    /// The components as the search finds them, by what their rows say.
    pub(super) fn components_named(&self, cx: &App) -> Vec<Named> {
        let parts = self.setup.read(cx).parts().iter();
        parts.map(|part| Named::new(row_of(PART, &part.id), &part.name, &part.about, cx)).collect()
    }
}
