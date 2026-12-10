//! A run of a table: our copy of the user's CE opens the game, loads the table and sets what the sheet's cheats bind.
//! A stop or the drop switches every record off before CE ends: CE ended with a hook on leaves the game patched.

#[cfg(test)]
mod tests;

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result};
use blocking::unblock;
use futures::{
    FutureExt, StreamExt,
    future::{self, BoxFuture},
    stream::{self, BoxStream},
};
use model::{Attach, Event, Failure, FailureKind, Live, Process};

use crate::{
    cheat_engine::CheatEngine,
    engine::{Engine, Write},
    failed,
    index::Index,
    mapping::Binding,
    table::{self, ForCe},
    texts::{CE_CLOSED, SET_REFUSED, UNREACHED, text},
};

type Answer<T> = std::result::Result<T, Failure>;
type Bindings = Arc<HashMap<String, Binding>>;

/// A table's revision with the bindings its sheet was mapped with.
pub struct Runner {
    index: Arc<Index>,
    ce: Arc<CheatEngine>,
    revision: String,
    bindings: Bindings,
}

impl Runner {
    pub fn new(index: Arc<Index>, ce: Arc<CheatEngine>, revision: String, bindings: HashMap<String, Binding>) -> Self {
        Self { index, ce, revision, bindings: Arc::new(bindings) }
    }
}

impl model::Runner for Runner {
    /// Our copy of CE and the table's text: no CE fails before the game is looked for.
    fn prepare(&self) -> BoxFuture<'_, Answer<Box<dyn Attach>>> {
        let (index, ce, revision, bindings) = (self.index.clone(), self.ce.clone(), self.revision.clone(), self.bindings.clone());
        async move {
            let prepared = unblock(move || {
                let folder = ce.copy()?;
                let table = table::for_ce(&index.text(&revision)?).context(Failure::new(FailureKind::TrainerFailed))?;
                anyhow::Ok((folder, table))
            });
            let (folder, table) = prepared.await.map_err(|e| failed("table run", e))?;
            Ok(Box::new(Prepared { folder, table, bindings }) as Box<dyn Attach>)
        }
        .boxed()
    }
}

struct Prepared {
    folder: PathBuf,
    table: ForCe,
    bindings: Bindings,
}

impl Attach for Prepared {
    fn attach(self: Box<Self>, process: Process, _: Option<u32>) -> BoxFuture<'static, Answer<Live>> {
        async move {
            let (session, events) = self.run(process).await.map_err(|e| failed("table run", e))?;
            Ok(Live { session: Box::new(session), events })
        }
        .boxed()
    }
}

impl Prepared {
    /// The events end with the game, or fail with CE.
    async fn run(self, game: Process) -> Result<(Session, BoxStream<'static, Event>)> {
        let engine = Engine::start(&self.folder).await.context(Failure::new(FailureKind::LoadFailed))?;
        engine.open(game.pid).await.context(Failure::new(FailureKind::LoadFailed))?;
        let found = game.clone();
        if !unblock(move || running(&found)).await {
            return Err(anyhow::anyhow!("the game exited as Cheat Engine opened it").context(Failure::new(FailureKind::GameExited)));
        }
        engine.load(self.table).await.context(Failure::new(FailureKind::TrainerFailed))?;

        let (ce, watched) = (engine.pid(), game.clone());
        let exit = unblock(move || agent::exit(&[watched, agent::of(ce).context("Cheat Engine is gone")?])).await?;
        let ending = Arc::<AtomicBool>::default();
        let session = Session { engine: Arc::new(engine), bindings: self.bindings, game: game.clone(), ending: ending.clone() };
        let events = stream::once(exit).filter_map(move |gone| {
            let failed = gone != game && !ending.load(Ordering::SeqCst);
            future::ready(failed.then(|| Event::Failed(Failure::new(FailureKind::TrainerFailed).saying(text(CE_CLOSED)))))
        });
        Ok((session, events.boxed()))
    }
}

struct Session {
    engine: Arc<Engine>,
    bindings: Bindings,
    game: Process,
    /// Set once a stop or the drop starts: CE ending after it is no failure.
    ending: Arc<AtomicBool>,
}

impl Session {
    /// `false`: CE cannot reach the value yet.
    async fn write(&self, binding: &Binding, value: f64) -> Result<bool> {
        let engine = &self.engine;
        match binding {
            Binding::Active(id) => engine.switch(*id, value != 0.).await.map(|()| true),
            Binding::Value { record, float: true, .. } => engine.write(*record, Write::Number(value)).await,
            Binding::Value { record, hex, .. } => engine.write(*record, Write::Text(&integer(value, *hex))).await,
            Binding::Choice { record, values } => {
                engine.write(*record, Write::Text(values.get(value as usize).context("no such entry")?)).await
            }
            Binding::Hotkey { record, hotkey } => engine.hotkey(*record, *hotkey).await,
        }
    }
}

impl model::Session for Session {
    fn set<'a>(&'a self, key: &'a str, value: f64) -> BoxFuture<'a, Answer<()>> {
        async move { self.write(self.bindings.get(key).context("no such cheat")?, value).await }
            .map(|reached| {
                let refused = |detail, message| Err(Failure { detail, ..Failure::new(FailureKind::Refused).saying(text(message)) });
                match reached {
                    Ok(true) => Ok(()),
                    Ok(false) => refused("no address yet".into(), UNREACHED),
                    Err(e) => refused(format!("{e:#}"), SET_REFUSED),
                }
            })
            .boxed()
    }

    fn stop(&self) -> BoxFuture<'_, Answer<()>> {
        self.ending.store(true, Ordering::SeqCst);
        self.engine.stop().map(|stopped| stopped.map_err(Failure::from)).boxed()
    }

    fn position(&self) -> BoxFuture<'_, Answer<[f64; 3]>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }

    fn teleport(&self, _: [f64; 3]) -> BoxFuture<'_, Answer<()>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
}

/// The stop, off the dropping thread; after one it ends at once. CE ends with the last `Engine`.
impl Drop for Session {
    fn drop(&mut self) {
        self.ending.store(true, Ordering::SeqCst);
        let (engine, game) = (self.engine.clone(), self.game.clone());
        unblock(move || {
            // A game gone has nothing to switch off.
            if running(&game)
                && let Err(e) = async_io::block_on(engine.stop())
            {
                log::warn!("Cheat Engine let go, its records maybe on: {e:#}");
            }
        })
        .detach();
    }
}

/// Still the process found: its pid goes to another only once it is gone.
fn running(game: &Process) -> bool {
    agent::of(game.pid).is_some_and(|now| now == *game)
}

/// As CE reads the record's value: in hex when it shows hex.
fn integer(value: f64, hex: bool) -> String {
    let value = value.round() as i64;
    match hex {
        true if value < 0 => format!("-{:X}", value.unsigned_abs()),
        true => format!("{value:X}"),
        false => value.to_string(),
    }
}
