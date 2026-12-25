//! The user's state of the map as the user's other PCs left it (sync), merged where this board holds the map.

use std::rc::Rc;

use anyhow::{Result, bail};
use client::map::state::{Merge, Merged, Saved};
use gpui_kit::Context;
use model::Ref;

use super::{Board, BoardEvent};
use crate::Load;

impl Board {
    /// Whether this board writes the state of map `id` and has the map up: a merge then goes into its memory.
    pub fn writes(&self, id: &Ref) -> bool {
        self.saves && self.id.as_ref() == Some(id) && matches!(self.map, Load::Ready(_))
    }

    /// Merges what other PCs wrote (their documents' bytes) into the state on screen and writes it; what this board then
    /// holds. Not Ok before it is on disk, so the round does not count the documents taken.
    pub fn merge(&mut self, documents: &[Vec<u8>], cx: &mut Context<Self>) -> Result<Merged> {
        let Some(id) = self.id.clone() else { bail!("no map is held") };
        self.finish_text(cx);
        let shown = self.open_mark().map(|mark| mark.updated);
        // Written by `commit` below, not `save`: what a merge changes is no edit of the user's, and needs no round of its own.
        let changed = if documents.is_empty() { None } else { self.saved_mut().merge_documents(documents)? };
        if let Some(change) = changed {
            cx.emit(match change {
                Merge::Progress => super::MapChange::Progress,
                Merge::Content => super::MapChange::Content,
            });
            self.recount();
            self.want_icons(cx);
            self.settle_mark(shown, cx);
            cx.emit(BoardEvent::Filtered);
            cx.notify();
        }
        // What an earlier save could not write is written now, or the round does not count the documents taken.
        if changed.is_some() || self.saved.unsaved() {
            self.saved_mut().commit()?;
        }
        Ok(self.saved.merged(&id))
    }

    /// The minimap's board reads the state again from disk, after a merge there (it never writes).
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let (Some(id), Load::Ready(map)) = (&self.id, &self.map) else { return };
        let mut saved = Saved::load(&self.paths, id, map);
        saved.set_title(&self.title);
        self.adopt(Rc::new(saved), cx);
    }
}
