//! The trainer's notes over its cheats, folded like a section.

use client::trainer::{NOTES, Sheet};
use gpui_kit::{Context, IntoElement, SharedString};
use tweak_ui::{
    Role, tokens,
    widgets::{callout, markdown_as},
};

use crate::{
    cheats::CheatList,
    ui::{assets::Icon, key, open_web, text::t},
};

impl CheatList {
    pub(super) fn notes(&self, notes: &SharedString, sheet: &Sheet, cx: &Context<Self>) -> impl IntoElement {
        let body = markdown_as("notes", notes.clone(), tokens(cx).character.note, cx).on_link_click(|url, _, _, cx| open_web(url, cx));
        let note = callout(Role::Neutral, t(cx, key::CHEATS_NOTES)).glyph(Icon::Info.path()).body(body);
        let owner = self.owner(cx);
        note.collapsible("fold-notes", !sheet.folded.contains(NOTES), move |_, _, cx| {
            owner.update(cx, |list, cx| list.toggle_fold(NOTES, cx));
        })
    }
}
