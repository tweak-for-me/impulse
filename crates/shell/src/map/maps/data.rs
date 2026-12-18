//! The user's map data on disk, as RESOURCES deletes and tidies it.

use blocking::unblock;
use client::map::{state, unused};
use gpui_kit::{App, Context, Task};
use model::Ref;

use super::{Maps, MapsEvent};

impl Maps {
    /// Map data on screen or in a live minimap cannot be deleted.
    pub fn in_use<'a>(&self, cx: &'a App) -> [Option<&'a Ref>; 2] {
        let board = self.board.read(cx);
        let live = self.live.as_ref().and_then(|_| self.live_map.read(cx).board.read(cx).id());
        [board.id().filter(|_| board.is_open() || self.panel), live]
    }

    /// DELETE: map `id`'s data goes from this PC, as tombstones a later sync carries. A board still holding the map
    /// lets go of it first (it saved as it closed), so nothing writes it back; the map loads fresh when next opened.
    /// A round's merge of the map holds its files for a moment: the delete waits for it.
    pub fn erase(&mut self, id: Ref, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |maps, cx| {
            let claim = loop {
                if let Some(claim) = state::claim(&id) {
                    break claim;
                }
                let held = id.clone();
                unblock(move || state::wait(&held)).await;
            };
            // The worker starts in the update that checks the map, so no board takes it in between.
            let Ok(Some(work)) = maps.update(cx, |maps, cx| {
                if maps.in_use(cx).contains(&Some(&id)) {
                    return None;
                }
                if maps.board.read(cx).id() == Some(&id) {
                    maps._load = Task::ready(());
                    maps.board.update(cx, |board, _| board.forget());
                }
                maps.held.take_if(|(held, _)| *held == id);
                let live = maps.live_map.read(cx).board.clone();
                if live.read(cx).id() == Some(&id) {
                    live.update(cx, |board, _| board.forget());
                }
                let paths = maps.paths.clone();
                Some(unblock(move || claim.erase(&paths)))
            }) else {
                return;
            };
            match work.await {
                // A delete is news for the other PCs.
                Ok(()) => drop(maps.update(cx, |_, cx| cx.emit(MapsEvent::Edited))),
                Err(e) => log::warn!("a map's data not deleted: {e:#}"),
            }
        })
    }

    /// CLEAN UP: the pictures and clips no state file names go. The board writes what it holds first, so a pin just
    /// given one counts.
    pub fn clean_up(&mut self, cx: &mut Context<Self>) -> Task<()> {
        self.board.update(cx, |board, cx| board.save(cx));
        let paths = self.paths.clone();
        cx.spawn(async move |_, _| {
            if let Err(e) = unblock(move || unused::clean_up(&paths)).await {
                log::warn!("unused pictures and clips not removed: {e:#}");
            }
        })
    }
}
