//! `model::Runner` for a WeMod trainer: its DLL from the CDN, Wand's service and plugin in the game.

mod attach;
mod dumps;
mod inject;
mod trainer_host;

use std::{
    future::ready,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result, anyhow};
use blocking::unblock;
use futures::{FutureExt, StreamExt, future::BoxFuture};
use model::{Attach, Failure, FailureKind, Live, Origin, Process};
use parking_lot::Mutex;

use self::attach::{Game, attach};
use crate::{
    binary,
    install::{PUBLISHERS, folder::Setting, trainer_caches},
    proxy::{self, Proxy},
    texts::{ACTIVATE_UNSUPPORTED, FOLDER_UNSET, PROXY_FAILED, PROXY_MISSING, PROXY_RESTART, text},
    tophat::{Event, Server},
    trainer::{Activate, Binary, Load},
};

type Answer<T> = std::result::Result<T, Failure>;

/// Runs WeMod trainers on one Tophat server, started with the first run and kept for the app's life.
#[derive(Clone)]
pub struct Host {
    data_dir: PathBuf,
    folder: Arc<Setting>,
    server: Arc<Mutex<Option<Arc<Server>>>>,
}

impl Host {
    pub fn new(data_dir: PathBuf, folder: Arc<Setting>) -> Self {
        Self { data_dir, folder, server: Arc::default() }
    }

    pub fn runner(&self, load: Load) -> Arc<dyn model::Runner> {
        Arc::new(Runner { host: self.clone(), load })
    }

    /// What a run needs before the game is up (blocking). Refused before anything is downloaded.
    fn prepare(&self, load: Load) -> Result<Prepared> {
        let Load { variables, binary, proxy, activate } = load;
        let unsupported = |why: String| anyhow!(why).context(Failure::new(FailureKind::Unsupported));
        let Binary { url, hash } = binary.map_err(unsupported)?;
        let proxy = proxy.map_err(unsupported)?;
        let unset = || Failure::new(FailureKind::SetupNeeded).saying(text(FOLDER_UNSET));
        let install = self.folder.install().context("Wand's folder is not set").with_context(unset)?;
        let server = self.server()?;
        let trainer = binary::ensure(&self.data_dir, &trainer_caches(), &url, &hash)?;
        dumps::prepare(&self.data_dir);
        Ok(Prepared {
            server,
            trainerlib: install.trainerlib(),
            trainer,
            hash,
            variables,
            proxy: proxy.map(|proxy| (proxy, install.game_launcher())),
            activate,
            dump_base: self.data_dir.clone(),
        })
    }

    fn server(&self) -> Result<Arc<Server>> {
        let mut server = self.server.lock();
        if let Some(server) = &*server {
            return Ok(server.clone());
        }
        let started = Arc::new(Server::start()?);
        *server = Some(started.clone());
        Ok(started)
    }
}

struct Runner {
    host: Host,
    load: Load,
}

impl model::Runner for Runner {
    fn prepare(&self) -> BoxFuture<'_, Answer<Box<dyn Attach>>> {
        let (host, load) = (self.host.clone(), self.load.clone());
        async move {
            let prepared = unblock(move || host.prepare(load)).await?;
            Ok(Box::new(prepared) as Box<dyn Attach>)
        }
        .boxed()
    }
}

struct Prepared {
    server: Arc<Server>,
    trainerlib: PathBuf,
    trainer: PathBuf,
    hash: String,
    variables: Vec<String>,
    /// With the stand-in for the game's launcher.
    proxy: Option<(Proxy, PathBuf)>,
    activate: Activate,
    dump_base: PathBuf,
}

impl Attach for Prepared {
    /// The stand-in for a store's start only: a picked executable starts as it is.
    fn before_start(&self, origin: &Origin, install: &Path) -> BoxFuture<'static, Answer<Option<Box<dyn Send>>>> {
        let Some((proxy, stand_in)) = self.proxy.clone().filter(|_| matches!(origin, Origin::Launcher(_))) else {
            return async { Ok(None) }.boxed();
        };
        let install = install.to_owned();
        async move {
            let mounted = unblock(move || {
                if !stand_in.is_file() {
                    let missing = Failure::new(FailureKind::SetupNeeded).saying(text(PROXY_MISSING));
                    return Err(Failure { detail: format!("{} is missing", stand_in.display()), ..missing });
                }
                proxy::mount(&stand_in, &install, &proxy, |copy| agent::signed(copy, PUBLISHERS))
                    .map_err(|e| Failure::from(e).saying(text(PROXY_FAILED)))
            })
            .await?;
            Ok(Some(Box::new(mounted) as Box<dyn Send>))
        }
        .boxed()
    }

    fn attach(self: Box<Self>, process: Process, build: Option<u32>) -> BoxFuture<'static, Answer<Live>> {
        async move {
            let game = Game {
                process: &process,
                version: build.unwrap_or(0),
                trainer: &self.trainer,
                trainer_hash: &self.hash,
                variables: &self.variables,
                activate: self.activate,
                dump_base: &self.dump_base,
            };
            let attached = attach(&self.server, &self.trainerlib, game).await;
            let (session, events) = attached.map_err(|e| self.explained(e.into()))?;
            Ok(Live { session: Box::new(session), events: events.filter_map(|event| ready(told(event))).boxed() })
        }
        .boxed()
    }
}

impl Prepared {
    /// `failure` of an attach, with what this run knows of its cause.
    fn explained(&self, failure: Failure) -> Failure {
        match failure.kind {
            // Started elsewhere, the game runs the anti-cheat our start avoids.
            FailureKind::Protected if self.proxy.is_some() => failure.saying(text(PROXY_RESTART)),
            // The classic loader takes this trainer, which may be why it failed.
            FailureKind::Internal | FailureKind::LoadFailed | FailureKind::TrainerFailed if self.activate.classic() => {
                let detail = format!("{} (activate.flags {})", failure.detail, self.activate.0);
                Failure { detail, ..failure.saying(text(ACTIVATE_UNSUPPORTED)) }
            }
            _ => failure,
        }
    }
}

/// What a run tells of the trainer's `event`.
fn told(event: Event) -> Option<model::Event> {
    match event {
        // The trainer logs every position asked for, a line per variable.
        Event::Log(text) if text.contains("wm_coord_") => None,
        Event::Log(text) => Some(model::Event::Log(text)),
        Event::Status(text) => Some(model::Event::Status(text)),
        Event::Value { name, value, .. } if !name.starts_with("wm_") => Some(model::Event::Value { key: name, value }),
        _ => None,
    }
}
