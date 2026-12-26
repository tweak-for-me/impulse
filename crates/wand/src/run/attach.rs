//! The one call from "this game process" to "a trainer running in it".

use std::{iter, path::Path, time::Duration};

use agent::Image;
use anyhow::{Context, Result, anyhow, bail, ensure};
use blocking::unblock;
use futures::{
    TryFutureExt,
    channel::{mpsc::Receiver, oneshot},
    future::{self, BoxFuture, Either, FutureExt},
};
use model::{Failure, FailureKind, Process};
use uuid::Uuid;

use super::{
    inject::{self, Startup},
    trainer_host::TrainerHost,
};
use crate::{
    binary,
    install::{PUBLISHERS, binaries, trainer_host},
    texts::{SERVICE_SILENT, SERVICE_TAKEN, text},
    tophat::{Channel, Event, Outcome, Run, Server, Session, within},
    trainer::Activate,
};

const DIAL_IN_WITHIN: Duration = Duration::from_secs(45);
// The wait for the last session's service to leave the process.
const TEARDOWN_WITHIN: Duration = Duration::from_secs(30);
// The wait for the game to take input before any trainer goes in.
const IDLE_WITHIN: Duration = Duration::from_secs(10);

pub struct Game<'a> {
    /// As found: injection refuses a process that is no longer this one.
    pub process: &'a Process,
    /// The game's version for the trainer: the install's build, 0 when unknown.
    pub version: u32,
    pub trainer: &'a Path,
    /// SHA-256 the trainer must have: checked on the locked file, not on the download.
    pub trainer_hash: &'a str,
    pub variables: &'a [String],
    pub activate: Activate,
    /// Where the service writes a dump of the game's crash or hang (`dumps::prepare` made it).
    pub dump_base: &'a Path,
}

/// A trainer running in the game, and the external host when it asked for one. On drop the session ends first,
/// then the service lock and host.
pub struct Attached {
    session: Session,
    _service: Image,
    _host: Option<TrainerHost>,
}

impl model::Session for Attached {
    fn set<'a>(&'a self, key: &'a str, value: f64) -> BoxFuture<'a, Result<(), Failure>> {
        async move {
            let refused = |detail: &str| Err(Failure { detail: detail.into(), ..Failure::new(FailureKind::Refused) });
            let outcome = self.session.set_value(key, value).await?;
            log::debug!("{key:?} = {value}: {outcome:?}");
            match outcome {
                Outcome::Failed(code) => refused(&format!("the trainer refused it (code {code})")),
                Outcome::PutBack => refused("the trainer turned it back off"),
                Outcome::Set | Outcome::Changed => Ok(()),
            }
        }
        .boxed()
    }

    fn stop(&self) -> BoxFuture<'_, Result<(), Failure>> {
        self.session.stop().map_err(Failure::from).boxed()
    }

    fn position(&self) -> BoxFuture<'_, Result<[f64; 3], Failure>> {
        self.session.position().map_err(Failure::from).boxed()
    }

    fn teleport<'a>(&'a self, to: [f64; 3], valid: &'a (dyn Fn() -> bool + Sync)) -> BoxFuture<'a, Result<(), Failure>> {
        self.session.teleport(to, valid).map_err(Failure::from).boxed()
    }
}

/// `trainerlib` is the directory of Wand's service and plugin DLLs. Every DLL is checked before
/// it enters the game. Dropping the returned session ends it; `stop` is the clean way.
pub async fn attach(server: &Server, trainerlib: &Path, game: Game<'_>) -> Result<(Attached, Receiver<Event>)> {
    let Game { process, version, variables, activate, .. } = game;
    log::debug!("attach: {} (pid {}), game version {version}, activate.flags {}", process.path.display(), process.pid, activate.0);
    let (Files { service, plugin, trainer }, host) = open(trainerlib, &game).await?;
    // The service goes into the host when there is one; the trainer always works on the game.
    let target = host.as_ref().map_or(process, |host| &host.process).clone();

    // A trainer stopped a moment ago may still be tearing its service down in this process. Apart from the
    // injection: a run dropped while it waits injects nothing. One still there goes on anyway: a service that never
    // dialed in does not keep ours out, one with a live session (another app's) does.
    let torn_down = format!(r"Local\TophatService_TeardownComplete_{}", target.pid);
    let taken = unblock(move || agent::signaled(&torn_down, TEARDOWN_WITHIN)).await.inspect_err(|e| log::warn!("{e:#}")).is_err();
    let held = hold(process, activate).await?;

    let client_id = Uuid::new_v4().to_string();
    // Before the injection: the service dials in as soon as it starts.
    let waiting = server.expect(&client_id);
    let (port, id, dumps) = (server.port, client_id.clone(), game.dump_base.to_owned());
    let service = unblock(move || {
        let startup = Startup { wand_port: port, client_id: &id, trainer_session_id: &Uuid::new_v4().to_string(), dump_base_dir: &dumps };
        inject::tophat(&target, &service, &startup)?;
        Ok(service)
    })
    .await
    .map_err(unless_marked(FailureKind::LoadFailed))?;

    let Some(channel) = dial_in(server, waiting, process, host.as_ref()).await? else {
        let silent = if taken {
            Failure::new(FailureKind::LoadFailed).saying(text(SERVICE_TAKEN))
        } else {
            // Seen with an outdated Wand.
            Failure::new(FailureKind::SetupNeeded).saying(text(SERVICE_SILENT))
        };
        bail!(anyhow!("the service from {} did not dial in", trainerlib.display()).context(silent));
    };
    let (session, events) = Session::open(server.runtime.clone(), channel, &client_id);
    let run = Run { process_id: process.pid, game_version: version, trainer, variables };
    session.start(plugin, run).await.map_err(unless_marked(FailureKind::TrainerFailed))?;
    if let Some(held) = held {
        held.ready(activate.resume()).await.context("cannot let the game go after the trainer's setup")?;
    }
    Ok((Attached { session, _service: service, _host: host }, events))
}

/// What goes into the game, each file checked and locked against a swap.
struct Files {
    service: Image,
    plugin: Image,
    trainer: Image,
}

impl Files {
    fn open(trainerlib: &Path, trainer: &Path, hash: &str) -> Result<Self> {
        let trainer = Image::open(trainer, PUBLISHERS)?;
        // The download was checked earlier; the file may have been swapped before it was locked.
        let found = binary::hash_of(trainer.path()).context("cannot read the trainer")?;
        ensure!(found.eq_ignore_ascii_case(hash), "the trainer on disk does not match its hash");
        // Of the trainer's architecture; the injection checks it against the game's.
        let [service, plugin] = binaries(trainerlib, trainer.x64());
        Ok(Self { service: Image::open(&service, PUBLISHERS)?, plugin: Image::open(&plugin, PUBLISHERS)?, trainer })
    }
}

/// The run's files, and the external host when the trainer asks for one.
async fn open(trainerlib: &Path, game: &Game<'_>) -> Result<(Files, Option<TrainerHost>)> {
    let (trainerlib, trainer, hash) = (trainerlib.to_owned(), game.trainer.to_owned(), game.trainer_hash.to_owned());
    let (process, external) = (game.process.clone(), game.activate.external_host());
    unblock(move || {
        let files = Files::open(&trainerlib, &trainer, &hash).map_err(unless_marked(FailureKind::LoadFailed))?;
        let host = external.then(|| TrainerHost::start(&trainer_host(&trainerlib, files.trainer.x64()), &process)).transpose()?;
        Ok((files, host))
    })
    .await
}

/// The service's stream once it dials in; `None` when it stays silent. The game or the host gone ends the wait.
async fn dial_in(
    server: &Server,
    waiting: oneshot::Receiver<Channel>,
    game: &Process,
    host: Option<&TrainerHost>,
) -> Result<Option<Channel>> {
    // The game first, as the host goes with it.
    let watched: Vec<Process> = iter::once(game).chain(host.map(|host| &host.process)).cloned().collect();
    let exit = unblock(move || agent::exit(&watched)).await?;
    match within(&server.runtime, DIAL_IN_WITHIN, future::select(waiting, exit)).await {
        None => Ok(None),
        Some(Either::Left((channel, _))) => Ok(Some(channel.context("the server dropped the service")?)),
        Some(Either::Right((process, _))) => {
            let gone = anyhow!("{} exited before the trainer's service dialed in", process.path.display());
            Err(if process == *game { gone.context(Failure::new(FailureKind::GameExited)) } else { gone })
        }
    }
}

/// Marks an error `kind` unless a step inside marked it already.
fn unless_marked(kind: FailureKind) -> impl FnOnce(anyhow::Error) -> anyhow::Error {
    move |e| if e.downcast_ref::<Failure>().is_some() { e } else { e.context(Failure::new(kind)) }
}

/// The step before every trainer: the game is let take input first, then held still if the trainer asks.
async fn hold(game: &Process, activate: Activate) -> Result<Option<Held>> {
    let game = game.clone();
    unblock(move || {
        if !agent::idle(&game, IDLE_WITHIN)? {
            log::debug!("the game took no input in {IDLE_WITHIN:?}; the trainer goes in anyway");
        }
        if !activate.suspend() {
            return Ok(None);
        }
        // Wand's service holds an elevated game too; ours would need a prompt for it, so the trainer loads as it did.
        Ok(agent::suspend(&game)
            .inspect_err(|e| log::warn!("the game runs on while the trainer sets up: {e:#}"))
            .ok()
            .map(|()| Held(Some(game))))
    })
    .await
}

/// A game held still, let go when this drops unless `ready` says the trainer keeps it so.
struct Held(Option<Process>);

impl Held {
    /// Disarmed only in the worker: a run dropped before it runs still resumes the game, once.
    async fn ready(mut self, resume: bool) -> Result<()> {
        unblock(move || match self.0.take() {
            Some(game) if resume => agent::resume(&game),
            _ => Ok(()),
        })
        .await
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(game) = self.0.take()
            && let Err(e) = agent::resume(&game)
        {
            log::warn!("{e:#}");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs, path::PathBuf, thread::sleep};

    use futures::executor::block_on;
    use serde_json::Value;

    use super::*;

    fn var(name: &str) -> Option<String> {
        env::var(format!("IMPULSE_E2E_{name}")).ok()
    }

    /// Hand-run against a game at its main menu; the variables are in the ignore reason below.
    /// Sets the values and stops the trainer cleanly. The game keeps running.
    #[test]
    #[ignore = "injects into a running game; needs IMPULSE_E2E_{PID,GAME_EXE,TRAINER,BLUEPRINT}, optional _VERSION, _FLAGS (activate.flags), _SET=name=1;name=2 and _HOLD=secs"]
    fn a_running_game_takes_values() {
        let pid: u32 = var("PID").expect("IMPULSE_E2E_PID").parse().unwrap();
        let exe = PathBuf::from(var("GAME_EXE").expect("IMPULSE_E2E_GAME_EXE"));
        let trainer = PathBuf::from(var("TRAINER").expect("IMPULSE_E2E_TRAINER"));
        // A wrong pid would put the service into some other program.
        let process = agent::of(pid).expect("a process with that id");
        assert!(process.path.to_string_lossy().eq_ignore_ascii_case(&exe.to_string_lossy()), "process {pid} is not {}", exe.display());

        let blueprint = fs::read_to_string(var("BLUEPRINT").expect("IMPULSE_E2E_BLUEPRINT")).unwrap();
        let blueprint: Value = serde_json::from_str(blueprint.trim_start_matches('\u{feff}')).unwrap();
        let mut variables: Vec<String> = Vec::new();
        for target in blueprint["cheats"].as_array().unwrap().iter().filter_map(|cheat| cheat["target"].as_str()) {
            if !variables.iter().any(|known| known == target) {
                variables.push(target.to_owned());
            }
        }

        let server = Server::start().unwrap();
        let trainerlib = crate::install::installs().first().expect("a Wand install").trainerlib();
        let hash = binary::hash_of(&trainer).unwrap();
        let version = var("VERSION").map_or(0, |version| version.parse().unwrap());
        let activate = Activate(var("FLAGS").map_or(0, |flags| flags.parse().unwrap()));
        let game = Game {
            process: &process,
            version,
            trainer: &trainer,
            trainer_hash: &hash,
            variables: &variables,
            activate,
            dump_base: &env::temp_dir(),
        };
        let (attached, mut events) = block_on(attach(&server, &trainerlib, game)).unwrap();
        println!("attached, phase {:?}, host {:?}", attached.session.phase(), attached._host.as_ref().map(|host| host.process.pid));

        for pair in var("SET").iter().flat_map(|sets| sets.split(';')) {
            let (name, value) = pair.split_once('=').expect("name=value");
            let outcome = block_on(attached.session.set_value(name, value.parse().unwrap())).unwrap();
            assert!(matches!(outcome, Outcome::Set | Outcome::Changed), "{name}={value}: {outcome:?}");
        }
        sleep(Duration::from_secs(var("HOLD").map_or(0, |secs| secs.parse().unwrap())));
        block_on(attached.session.stop()).unwrap();
        while let Ok(event) = events.try_recv() {
            match event {
                Event::Buffer { kind, data } => println!("buffer {kind}, {} bytes", data.len()),
                event => println!("{event:?}"),
            }
        }
        // The host ends a moment after the session, off this thread: the test outlives that.
        let hosted = attached._host.as_ref().map(|host| host.process.clone());
        drop(attached);
        if let Some(hosted) = hosted {
            sleep(Duration::from_secs(3));
            assert!(agent::of(hosted.pid).is_none_or(|now| now != hosted), "the host outlived its session");
        }
    }
}
