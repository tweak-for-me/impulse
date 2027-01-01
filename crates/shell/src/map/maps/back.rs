//! TELEPORT BACK: to where the player stood before the live run's last teleport, on either board, and forth again; the
//! live run's own, whichever game the page shows and whether or not a board follows the run.

use std::sync::Arc;

use gpui_kit::{App, Context, Entity, EntityId};

use super::{Maps, MapsEvent, Went};

/// The live run's last teleport: back goes to `from`, then the two swap.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Back {
    run: EntityId,
    from: [f64; 3],
    to: [f64; 3],
}

impl Maps {
    pub fn teleport_back(&mut self, cx: &mut Context<Self>) {
        let Some(trainer) = self.runs.read(cx).live_run().and_then(|(_, run)| run.trainer) else { return };
        let Some(back) = self.back.filter(|back| trainer.tracker.as_ref().map(Entity::entity_id) == Some(back.run)) else { return };
        let Some(permit) = trainer.begin_teleport() else { return };
        let session = trainer.session;
        let epoch = Arc::downgrade(&self.epoch);
        cx.spawn(async move |maps, cx| {
            let _permit = permit;
            if let Err(e) = session.teleport(back.from, &move || epoch.strong_count() > 0).await {
                return log::warn!("teleport back: {e:#}");
            }
            maps.update(cx, |maps, cx| {
                // A teleport landed meanwhile is the one to undo.
                if maps.back == Some(back) {
                    maps.back = Some(Back { from: back.to, to: back.from, ..back });
                    cx.emit(MapsEvent::Teleported { went: Went::Back, back: true });
                }
            })
            .ok();
        })
        .detach();
    }

    /// A board's teleport landed: none to undo without a fix of where it started.
    pub(super) fn landed(&mut self, from: Option<[f64; 3]>, to: [f64; 3], cx: &App) {
        let run = self.runs.read(cx).live_run().and_then(|(_, run)| run.trainer?.tracker).map(|tracker| tracker.entity_id());
        self.back = from.zip(run).map(|(from, run)| Back { run, from, to });
    }
}
