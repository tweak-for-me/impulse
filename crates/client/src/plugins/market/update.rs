//! Installed plugins brought to their newest versions, one after another.

use std::sync::Arc;

use futures::{StreamExt, channel::mpsc, stream::BoxStream};
use model::{Replaced, SourceId};

use super::{Problem, paced};
use crate::plugins::Plugins;

/// How the update of one plugin stands.
#[derive(Debug)]
pub enum UpdateStep {
    /// Its turn comes.
    Waiting,
    Downloading {
        done: u64,
        total: Option<u64>,
    },
    Updated {
        from: String,
        to: String,
    },
    /// It asks for more than the user approved: the version in place stays until they say so.
    Review,
    /// The version in place stays.
    Failed(Problem),
}

impl Plugins {
    /// Updates each of `ids` that has an update and asks for nothing new, by what its package says: the index is not
    /// believed. Dropping the stream stops it between two bytes; what is done stays done.
    pub fn update(self: &Arc<Self>, ids: Vec<SourceId>) -> BoxStream<'static, (SourceId, UpdateStep)> {
        let (tx, rx) = mpsc::unbounded();
        let plugins = self.clone();
        let work = move || {
            let overview = plugins.overview().unwrap_or_else(|| plugins.refresh());
            let rows = ids.iter().filter_map(|id| overview.row(id));
            let rows: Vec<_> = rows.filter_map(|row| Some((row, row.update.as_ref()?, row.from.as_ref()?))).collect();
            let tell = |id: &SourceId, step| tx.unbounded_send((id.clone(), step)).is_ok();
            for (row, update, _) in &rows {
                tell(&row.plugin.id, if update.quiet() { UpdateStep::Waiting } else { UpdateStep::Review });
            }
            for (row, update, from) in rows.iter().filter(|(_, update, _)| update.quiet()) {
                let id = &row.plugin.id;
                if !tell(id, UpdateStep::Downloading { done: 0, total: update.release.package.as_ref().map(|archive| archive.size) }) {
                    break;
                }
                let mut progress = paced(|done, total| tell(id, UpdateStep::Downloading { done, total }));
                let package = plugins.market.download(&from.address, id, Some(&update.release.version), &mut progress);
                let step = match package {
                    Ok(package) if package.approval.replaces.as_ref().is_none_or(Replaced::widens) => UpdateStep::Review,
                    // Inspecting takes a while and tells nothing: the user may have stopped it meanwhile.
                    Ok(_) if tx.is_closed() => break,
                    Ok(package) => match plugins.put_in(&package, Some(&row.plugin)) {
                        Ok(()) => UpdateStep::Updated { from: row.plugin.version.clone(), to: package.approval.version.clone() },
                        Err(problem) => UpdateStep::Failed(problem),
                    },
                    Err(problem) => UpdateStep::Failed(problem),
                };
                tell(id, step);
            }
            plugins.refresh();
        };
        blocking::unblock(work).detach();
        rx.boxed()
    }
}
