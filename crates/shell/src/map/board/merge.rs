//! The user's state of the map as the user's other PCs left it (sync), merged where this board holds the map.

use std::rc::Rc;

use anyhow::{Result, bail};
use client::map::state::{Merged, Saved};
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
        let shown = self.mark.as_ref().and_then(|mark| self.saved.pin(mark)).map(|pin| pin.updated);
        // Written by `commit` below, not `save`: what a merge changes is no edit of the user's, and needs no round of its own.
        let changed = !documents.is_empty() && self.saved_mut().merge_documents(documents)?;
        if changed {
            self.recount();
            self.want_icons(cx);
            self.settle_mark(shown, cx);
            cx.emit(crate::map::PanelChange::Content);
            cx.emit(BoardEvent::Filtered);
            cx.notify();
        }
        // What an earlier save could not write is written now, or the round does not count the documents taken.
        if changed || self.saved.unsaved() {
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

    /// The open card's pin may be gone or changed on another PC: it closes, or its fields are read again.
    fn settle_mark(&mut self, shown: Option<u64>, cx: &mut Context<Self>) {
        let Some(mark) = &self.mark else { return };
        match self.saved.pin(mark).map(|pin| pin.updated) {
            None => {
                self.mark = None;
                cx.emit(BoardEvent::Selected);
            }
            Some(now) if Some(now) != shown => cx.emit(BoardEvent::MarkMoved),
            Some(_) => {}
        }
    }
}
