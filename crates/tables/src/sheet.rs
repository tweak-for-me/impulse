//! A table's sheet: CE's records of its file, read once per revision and kept; mapped each time, which is quick.

use std::{sync::Arc, time::Duration};

use anyhow::{Context, Result, anyhow};
use futures::{
    FutureExt, StreamExt,
    stream::{self, BoxStream},
};
use model::{Failure, FailureKind, Launch, Pick, Plan, Snapshot, Target, Trainer};

use crate::{
    cheat_engine::CheatEngine,
    engine::{Engine, Record},
    failed,
    index::{Entry, Index},
    mapping::{Mapped, map},
    run::Runner,
    table::{self, ForCe},
    texts::{self, READ_FAILED},
};

/// What a run of a table waits for after its process shows, as for a trainer that says nothing.
const MINIMUM_AGE: Duration = Duration::from_secs(8);

pub fn trainer(index: Arc<Index>, ce: Arc<CheatEngine>, id: String) -> BoxStream<'static, Snapshot<Trainer>> {
    let kept = {
        let index = index.clone();
        blocking::unblock(move || {
            let entry = index.get(&id)?;
            let mapped = index.records(&entry.revision).map(|records| map(&records));
            // The count listed follows the mapping in use.
            mapped.iter().for_each(|mapped| index.set_cheats(&entry.id, cheats(mapped)));
            Some((mapped, entry))
        })
    };
    stream::once(kept)
        .flat_map(move |found| -> BoxStream<'static, Snapshot<Trainer>> {
            let Some((mapped, entry)) = found else {
                let gone = anyhow!("no such table").context(Failure::new(FailureKind::NotFound));
                return stream::iter([Snapshot::Cached(None), Snapshot::Fresh(Err(failed("table", gone)))]).boxed();
            };
            if let Some(mapped) = mapped {
                return stream::iter([Snapshot::Cached(Some(sheet(mapped, index.clone(), ce.clone(), entry.revision)))]).boxed();
            }
            let fresh = fresh(index.clone(), ce.clone(), entry).map(|fresh| Snapshot::Fresh(fresh.map_err(|e| failed("table", e))));
            stream::iter([Snapshot::Cached(None)]).chain(stream::once(fresh)).boxed()
        })
        .boxed()
}

/// Reads the table again and keeps what CE answered.
async fn fresh(index: Arc<Index>, ce: Arc<CheatEngine>, entry: Entry) -> Result<Trainer> {
    let table = {
        let (index, revision) = (index.clone(), entry.revision.clone());
        blocking::unblock(move || table::for_ce(&index.text(&revision)?).with_context(unread)).await?
    };
    let records = read(ce.clone(), table).await?;
    let mapped = map(&records);
    blocking::unblock(move || {
        index.set_cheats(&entry.id, cheats(&mapped));
        if let Err(e) = index.keep_records(&entry.revision, records) {
            log::warn!("table {}: records not kept: {e:#}", entry.id);
        }
        Ok(sheet(mapped, index, ce, entry.revision))
    })
    .await
}

/// CE's records of `table`, read by our copy of the user's CE.
pub async fn read(ce: Arc<CheatEngine>, table: ForCe) -> Result<Vec<Record>> {
    let copy = blocking::unblock(move || ce.copy()).await?;
    let engine = Engine::start(&copy).await.with_context(unread)?;
    engine.load(table).await.with_context(unread)
}

fn unread() -> Failure {
    Failure::new(FailureKind::Internal).saying(texts::text(READ_FAILED))
}

/// The cheats that set something.
pub fn cheats(mapped: &Mapped) -> u32 {
    mapped.cheats.iter().filter(|cheat| cheat.key.is_some()).count() as u32
}

/// Run on the install's biggest process: a table names no executable.
fn sheet(mapped: Mapped, index: Arc<Index>, ce: Arc<CheatEngine>, revision: String) -> Trainer {
    let target = Target { image: None, minimum_age: MINIMUM_AGE, pick: Pick::Biggest, arguments: None };
    let runner = Arc::new(Runner::new(index, ce, revision, mapped.bindings));
    Trainer {
        cheats: mapped.cheats,
        pinned: Vec::new(),
        location: false,
        teleport: false,
        notes: None,
        version: None,
        plan: Plan { target, launch: Launch::User, launch_arguments: None, launch_within: None, rival: None, runner },
    }
}
