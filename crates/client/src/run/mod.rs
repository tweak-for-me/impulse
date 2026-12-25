//! Finding or starting the game and attaching its trainer.

mod join;
mod policy;
mod programs;
#[cfg(test)]
mod tests;

use std::{
    mem,
    sync::Arc,
    time::{Duration, Instant},
};

use blocking::unblock;
use futures::{FutureExt, StreamExt, channel::mpsc, future::Shared, stream::BoxStream};
use model::{Attach, Failure, FailureKind, Install, Launch, Live, Match, Plan, Process, Rival, Rule, Target, normalize_folder};

pub use join::join;
pub use policy::Denied;
pub(crate) use policy::admit;
pub use programs::programs;

type Result<T> = std::result::Result<T, Failure>;

// The launcher may open a window of its own first, where the user still has to press Play.
const STARTED_WITHIN: Duration = Duration::from_secs(180);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    Preparing,
    /// Another app the trainer must not run beside is open; the run waits for it to close.
    WaitingForApp,
    Launching,
    WaitingForGame,
    Attaching,
}

/// Where a trainer runs.
#[derive(Clone)]
pub struct Site {
    pub install: Install,
    /// What the trainer's record reads of it.
    pub matched: Option<Match>,
    /// The install's files that are other games (`Rule::except`).
    pub except: Vec<String>,
    /// The program to attach to in place of the one the trainer names, by its file name (`Game::process`).
    pub process: Option<Arc<str>>,
    /// Someone already started the game, maybe by a launcher of its own: it is waited for, never started.
    pub under_way: bool,
}

/// One process wait and one clock, independent of the trainer's event stream.
pub struct GameSession {
    pub process: Process,
    pub since: Instant,
    exit: Shared<agent::Exit>,
    closed: bool,
    pub install: Install,
}

impl GameSession {
    /// All listeners share one native wait on this process.
    pub fn exited(&self) -> impl Future<Output = ()> + use<> {
        self.exit.clone().map(drop)
    }

    pub fn has_exited(&self) -> bool {
        self.exited().now_or_never().is_some()
    }

    /// Whether `install` is the one this game started from: the same folders, whatever launcher recorded it.
    pub fn same_install(&self, install: &Install) -> bool {
        (self.install.location == install.location && self.install.alternates == install.alternates)
            || folders(&self.install) == folders(install)
    }

    /// Stop, process exit and quit can all close the same play.
    pub fn close(&mut self) -> Option<u64> {
        if mem::replace(&mut self.closed, true) {
            return None;
        }
        Some(self.since.elapsed().as_secs())
    }
}

fn folders(install: &Install) -> (String, Vec<String>) {
    let mut alternates: Vec<String> = install.alternates.iter().map(|folder| normalize_folder(folder)).collect();
    alternates.sort();
    alternates.dedup();
    (normalize_folder(&install.location), alternates)
}

/// Dropping the future abandons the start. A trainer already in the game ends with its session.
pub async fn start(site: Site, plan: Plan, mut stage: impl FnMut(Stage)) -> Result<(GameSession, Live)> {
    let rule = rule(&plan.target, &site);
    let build = site.matched.as_ref().and_then(|matched| matched.build);
    let prepared = prepare(&plan, &mut stage).await?;
    stage(Stage::WaitingForGame);
    // The launch guard stays through attach, including a failed attach.
    let (process, _ready) = match running(&rule, plan.launch, site.under_way).await? {
        Some(process) => (process, None),
        None if site.under_way => (come(&rule).await?, None),
        None => launch(prepared.as_ref(), &site, rule, plan, &mut stage).await?,
    };
    refuse_elevated(&process).await?;
    let found = process.clone();
    let mut exit = unblock(move || agent::exit(&[found])).await?;
    stage(Stage::Attaching);
    let trainer = prepared.attach(process.clone(), build).await?;
    if (&mut exit).now_or_never().is_some() {
        return Err(Failure::new(FailureKind::GameExited));
    }
    let game = GameSession { process, exit: exit.shared(), since: Instant::now(), closed: false, install: site.install };
    Ok((game, trainer))
}

/// The trainer ready to attach, once no rival of it runs.
async fn prepare(plan: &Plan, stage: &mut impl FnMut(Stage)) -> Result<Box<dyn Attach>> {
    stage(Stage::Preparing);
    let prepared = plan.runner.prepare().await?;
    if let Some(rival) = &plan.rival {
        wait_for_rival(rival, stage).await?;
    }
    Ok(prepared)
}

/// Waits (on the rival's own close) until none of `rival` runs.
async fn wait_for_rival(rival: &Rival, stage: &mut impl FnMut(Stage)) -> Result<()> {
    loop {
        let rival = rival.clone();
        let open = unblock(move || agent::all(&rival)).await?;
        if open.is_empty() {
            return Ok(());
        }
        stage(Stage::WaitingForApp);
        unblock(move || agent::exit(&open)).await?.await;
    }
}

/// The game's process when it runs already. One still starting up is waited for, never started a second time.
async fn running(rule: &Rule, launch: Launch, under_way: bool) -> Result<Option<Process>> {
    let mut rule = rule.clone();
    // A game the run must start counts at any age: one started a moment ago runs all the same.
    if launch == Launch::Required {
        rule.target.minimum_age = Duration::ZERO;
    }
    match (agent::settled(&rule).await?, launch) {
        (running, Launch::Required) if running.is_some() || under_way => Err(Failure::new(FailureKind::Restart)),
        (None, Launch::User) => Err(Failure::new(FailureKind::ExternalLaunch)),
        (running, _) => Ok(running),
    }
}

/// The process of a game someone else starts: its launcher may stay open for as long as the user likes.
async fn come(rule: &Rule) -> Result<Process> {
    log::info!("waiting for {} in {}", rule.target.image.as_deref().unwrap_or("any program"), rule.location.display());
    agent::wait(rule, Duration::MAX).await?.ok_or_else(|| Failure::new(FailureKind::NotRunning))
}

/// Starts the game and waits for its process; with it, what `prepared` holds while the game starts.
async fn launch(
    prepared: &dyn Attach,
    Site { install, matched, .. }: &Site,
    rule: Rule,
    plan: Plan,
    stage: &mut impl FnMut(Stage),
) -> Result<(Process, Option<Box<dyn Send>>)> {
    let ready = prepared.before_start(&install.origin, &rule.location).await?;
    stage(Stage::Launching);
    let app = matched.as_ref().and_then(|matched| matched.app.clone());
    let (origin, location, arguments) = (install.origin.clone(), rule.location.clone(), plan.launch_arguments);
    // The launch call holds the stand-in until it returns, even when the run is dropped meanwhile.
    let launched = unblock(move || launchers::start(&origin, &location, app.as_deref(), arguments.as_deref()).map(|on| (ready, on)));
    let (ready, started) = launched.await?;
    stage(Stage::WaitingForGame);
    let within = plan.launch_within.map_or(STARTED_WITHIN, |own| own.max(STARTED_WITHIN));
    if let Some(process) = agent::wait(&rule, within).await? {
        return Ok((process, ready));
    }
    // Its timeout says who was to start the game.
    let kind = if started { FailureKind::NotStarted } else { FailureKind::NotRunning };
    Err(programs::absent(rule, kind, within).await)
}

/// Hotkeys and the overlay cannot reach an elevated game from a plain process.
async fn refuse_elevated(process: &Process) -> Result<()> {
    let process = process.clone();
    if unblock(move || agent::needs_elevation(&process)).await {
        return Err(Failure::new(FailureKind::Elevation));
    }
    Ok(())
}

/// The game alone through its launcher, as the user would start it (blocking): for a trainer that attaches only then.
pub fn start_game(Site { install, matched, .. }: &Site) -> Result<()> {
    let app = matched.as_ref().and_then(|matched| matched.app.as_deref());
    let started = launchers::start(&install.origin, &install.location, app, None)?;
    let none = || Failure { detail: "no launcher here starts the game".into(), ..Failure::new(FailureKind::LaunchFailed) };
    started.then_some(()).ok_or_else(none)
}

/// The process `target` names at a `Site`, or the program the user chose there.
pub fn rule(target: &Target, Site { install, except, process, .. }: &Site) -> Rule {
    let (target, except) = match process {
        Some(name) => (Target { image: Some(name.to_string()), arguments: None, ..target.clone() }, Vec::new()),
        None => (target.clone(), except.clone()),
    };
    Rule { target, location: install.location.clone(), alternates: install.alternates.clone(), except }
}

/// Whether `rule`'s process runs now, then each change, at any age; dropping the stream stops the watch. For a
/// trainer that attaches only to a game the user started: Attach waits for it.
pub fn seen(rule: Rule) -> Result<BoxStream<'static, Option<Process>>> {
    let (sender, receiver) = mpsc::unbounded();
    let watch = agent::watch(rule, move |process| sender.unbounded_send(process).is_ok())?;
    Ok(receiver
        .map(move |process| {
            // The stream holds the watch: it ends with it.
            let _held = &watch;
            process
        })
        .boxed())
}

/// Ends the processes of `rival` (blocking), as the user asked while a run waits for them to close.
pub fn close(rival: &Rival) -> Result<()> {
    Ok(agent::end(&agent::all(rival)?)?)
}
