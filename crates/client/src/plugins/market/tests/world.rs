//! A network and a store in memory, and the facade over them.

use std::{collections::HashMap, sync::Arc, time::Duration};

use futures::StreamExt;
use model::{
    Approval, Installed, PluginOrigin,
    market::{Access, Archive, Index, Listed, Needs, Part, Place, Reading, Release, System},
};
use parking_lot::Mutex;
use semver::Version;
use sha2::{Digest, Sha256};

use crate::{
    Registry,
    plugins::{
        Address, Here, Overview, Package, Plugins, Problem, Row, Step,
        market::web::{Got, Status, Web},
        tests::host::{Fake, approval, id, plugin},
    },
    storage::{TempPaths, hex, temp_paths},
};

/// What a server answers at a URL.
#[derive(Clone)]
pub enum Answer {
    Body(String),
    /// From another address, as after a redirect.
    From(&'static str, String),
    /// The same, from a server that gives every body one `ETag`.
    Tagged(&'static str, String),
    Status(u16),
    Silent,
    /// The connection ends after so many bytes.
    Cut(String, usize),
}

/// Every URL it does not know is missing. A body's `ETag` is the body.
#[derive(Default)]
pub struct Net {
    pub answers: Mutex<HashMap<String, Answer>>,
    /// Each request, one with an `ETag` that still held marked `=`.
    pub asked: Mutex<Vec<String>>,
    pub pause: Mutex<Option<Arc<std::sync::Barrier>>>,
}

impl Web for Net {
    fn read(&self, url: &str, etag: Option<&str>, most: u64) -> Result<Got, Problem> {
        let answer = self.answers.lock().get(url).cloned();
        let pause = self.pause.lock().take();
        if let Some(barrier) = pause {
            barrier.wait();
            barrier.wait();
        }
        let same = matches!(&answer, Some(Answer::Body(body)) if etag == Some(body));
        self.asked.lock().push(format!("{}{url}", if same { "=" } else { "" }));
        let host = || "test".to_owned();
        match answer {
            None => Ok(Got::Missing),
            Some(Answer::Body(_)) if same => Ok(Got::Same { at: url.into() }),
            Some(Answer::Body(body)) => {
                assert!(body.len() as u64 <= most);
                Ok(Got::Found { at: url.into(), etag: Some(body.clone()), body: body.into() })
            }
            Some(Answer::Tagged(at, _)) if etag == Some("tag") => Ok(Got::Same { at: at.into() }),
            Some(Answer::Tagged(at, body)) => Ok(Got::Found { at: at.into(), etag: Some("tag".into()), body: body.into() }),
            Some(Answer::From(at, body)) => Ok(Got::Found { at: at.into(), etag: None, body: body.into() }),
            Some(Answer::Status(status)) => {
                Err(Problem::Server { host: host(), status, wait: (status == 429).then_some(Duration::from_secs(600)) })
            }
            Some(Answer::Silent | Answer::Cut(..)) => Err(Problem::Offline { host: host() }),
        }
    }

    fn save(&self, url: &str, most: u64, chunk: &mut dyn FnMut(&[u8]) -> anyhow::Result<()>) -> anyhow::Result<bool> {
        self.asked.lock().push(url.into());
        let Some(answer) = self.answers.lock().get(url).cloned() else { return Ok(false) };
        let (body, cut) = match &answer {
            Answer::Body(body) | Answer::From(_, body) | Answer::Tagged(_, body) => (body.as_bytes(), false),
            Answer::Cut(body, at) => (&body.as_bytes()[..*at], true),
            Answer::Status(status) => return Err(Status(*status).into()),
            Answer::Silent => anyhow::bail!("no answer"),
        };
        let mut room = most;
        for piece in body.chunks(4) {
            room = room.checked_sub(piece.len() as u64).ok_or_else(|| fetch::TooLong::error(most))?;
            chunk(piece)?;
        }
        anyhow::ensure!(!cut, "cut");
        Ok(true)
    }
}

pub struct World {
    pub net: Arc<Net>,
    pub host: Arc<Fake>,
    pub registry: Arc<Registry>,
    pub plugins: Arc<Plugins>,
    pub paths: Arc<TempPaths>,
}

pub fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

pub fn here() -> Here {
    Here { version: version("2.3.0"), system: System::Windows }
}

pub fn at(name: &str) -> Address {
    Address::parse(&format!("https://{name}.test/index.json")).unwrap()
}

/// Where the package of `name`'s release `number` is.
pub fn package(name: &str, number: &str) -> String {
    format!("https://files.test/{name}-{number}.zip")
}

/// The release `number` of `demo`, as [`World::pack`] puts it on the network.
pub fn release(name: &str, number: &str) -> Release {
    let body = format!("{name} {number}");
    Release {
        version: version(number),
        date: None,
        package: Some(Archive { url: package(name, number), size: body.len() as u64, sha256: hex(&Sha256::digest(&body)) }),
        needs: Needs::default(),
        adds: vec![Part { id: "map".into(), place: Place::Maps, title: "Map".into(), description: None }],
        access: Access::default(),
        withdrawn: None,
    }
}

pub fn listed(name: &str, numbers: &[&str]) -> Listed {
    let releases = numbers.iter().map(|number| release(name, number)).collect();
    Listed { id: name.into(), name: name.into(), releases, ..Listed::default() }
}

pub fn hosts(names: &[&str]) -> Access {
    Access { hosts: names.iter().map(|&name| name.to_owned()).collect(), ..Access::default() }
}

impl World {
    /// Nobody is followed: the official repository is off.
    pub fn new() -> Self {
        Self::over(temp_paths().into(), Arc::default(), Arc::default())
    }

    pub fn over(paths: Arc<TempPaths>, net: Arc<Net>, host: Arc<Fake>) -> Self {
        let registry = Arc::new(Registry::default());
        let plugins = Arc::new(Plugins::over(host.clone(), registry.clone(), &paths, net.clone(), here()));
        plugins.turn_repository(&Address::official(), false);
        Self { net, host, registry, plugins, paths }
    }

    /// The same PC after a restart.
    pub fn again(&self) -> Self {
        Self::over(self.paths.clone(), self.net.clone(), self.host.clone())
    }

    pub fn answer(&self, url: &str, answer: Answer) {
        self.net.answers.lock().insert(url.into(), answer);
    }

    /// `index` at `address`, its bytes `body`.
    pub fn publish(&self, address: &Address, body: &str, index: Index) {
        self.host.indexes.lock().insert(body.into(), Reading { index, skipped: Vec::new() });
        self.answer(address.url(), Answer::Body(body.into()));
    }

    /// A repository called `name` with these plugins, published and followed.
    pub fn follow(&self, name: &str, plugins: Vec<Listed>) -> Address {
        let address = at(name);
        self.offer(name, name, plugins);
        self.plugins.add_repository(&address).unwrap();
        address
    }

    pub fn offer(&self, name: &str, body: &str, plugins: Vec<Listed>) {
        self.publish(&at(name), body, Index { name: name.into(), plugins, ..Index::default() });
    }

    /// The package of `name`'s release `number`, which grants what `change` makes of it.
    pub fn pack(&self, name: &str, number: &str, change: impl FnOnce(&mut Approval)) {
        let body = format!("{name} {number}");
        let map = release(name, number).adds;
        let mut granted = Approval { parts: map, ..approval(&format!("plugin-{name}"), number) };
        change(&mut granted);
        self.host.picks.lock().insert(body.clone(), granted);
        self.answer(&package(name, number), Answer::Body(body));
    }

    /// `name` at its own address: its manifest `says` one version, its package is `packed`.
    pub fn alone(&self, name: &str, says: &str, packed: &str) {
        let mut alone = listed(name, &[says]);
        alone.releases[0].package = None;
        let index = Index { name: name.into(), plugins: vec![alone], ..Index::default() };
        let manifest = format!("manifest {says}");
        self.host.indexes.lock().insert(manifest.clone(), Reading { index, skipped: Vec::new() });
        self.answer(&format!("https://{name}.test/manifest.json"), Answer::Body(manifest));
        self.pack(name, packed, |_| {});
        self.answer(&format!("https://{name}.test/{name}.zip"), Answer::Body(format!("{name} {packed}")));
    }

    /// `name` installed from `address`, its version `number`.
    pub fn have(&self, name: &str, number: &str, address: &Address) {
        let origin = PluginOrigin::Repository { address: address.url().into() };
        self.host.installed.lock().push(Installed {
            version: number.into(),
            parts: release(name, number).adds,
            origin,
            ..plugin(&format!("plugin-{name}"))
        });
    }

    pub fn overview(&self) -> Arc<Overview> {
        self.plugins.refresh()
    }

    pub fn row<R>(&self, name: &str, read: impl FnOnce(&Row) -> R) -> R {
        read(self.overview().row(&id(&format!("plugin-{name}"))).unwrap())
    }

    pub fn bring(&self, address: &Address, name: &str, number: Option<&str>) -> Result<Package, Problem> {
        let steps = self.plugins.download(address.clone(), id(&format!("plugin-{name}")), number.map(version));
        match futures::executor::block_on(steps.collect::<Vec<_>>()).pop() {
            Some(Step::Ready(package)) => Ok(*package),
            Some(Step::Failed(problem)) => Err(problem),
            other => panic!("{other:?}"),
        }
    }

    pub fn versions(&self) -> Vec<(String, String)> {
        let installed = self.host.installed.lock();
        installed.iter().map(|plugin| (plugin.id.as_str().to_owned(), plugin.version.clone())).collect()
    }

    /// What was asked since the last time.
    pub fn asked(&self) -> Vec<String> {
        std::mem::take(&mut *self.net.asked.lock())
    }

    /// The downloaded packages on disk.
    pub fn brought(&self) -> usize {
        let files = std::fs::read_dir(self.paths.plugin_cache().join("market"));
        files.into_iter().flatten().filter(|file| file.as_ref().unwrap().path().extension().is_some_and(|ending| ending == "zip")).count()
    }
}
