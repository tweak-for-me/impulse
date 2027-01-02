//! Repositories of plugins: whom the user follows, what they offer, what is new of what is installed. All of it is a
//! stranger's text, checked by the host each time it is read; the package alone says what an install grants.

mod address;
mod book;
mod browse;
mod changelog;
mod download;
mod here;
mod look;
mod overview;
mod read;
#[cfg(test)]
mod tests;
mod texts;
mod update;
mod web;

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
    sync::{Arc, OnceLock, Weak},
    thread,
    time::Duration,
};

use futures::{StreamExt, channel::mpsc, stream::BoxStream};
use model::{Capabilities, Failure, FailureKind, Installed, PluginHost, SourceId, extensions::Active, market::Listed};
use parking_lot::{Mutex, MutexGuard, RwLock};
use semver::Version;

pub use address::Address;
pub use book::TurnedOff;
pub use browse::{Catalog, Elsewhere, Entry, Found, Search};
pub use changelog::{Changes, between, split as changes};
pub use download::Package;
pub use here::{Here, Runs, Standing, Update};
pub use look::{Look, Repository as Seen};
pub use overview::{Contact, From, Overview, Repository, Row};
pub use texts::{Documents, Readme};
pub use update::UpdateStep;
pub use web::Problem;
pub(crate) use web::{Internet, Web};

use self::{book::Book, read::Copy, texts::Shelf};
use super::{Event, Plugins};
use crate::{
    Registry,
    storage::{Paths, Stored, now},
};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// After the start, which has more to do.
const SETTLED: Duration = Duration::from_secs(60);
/// Addresses read at once: each waits for its own server.
const READERS: usize = 8;

pub(super) struct Market {
    host: Arc<dyn PluginHost>,
    web: Arc<dyn Web>,
    pub(super) here: Here,
    /// `repositories.json`, read on a worker when it is first asked for.
    book: OnceLock<RwLock<Stored<Book>>>,
    file: PathBuf,
    dir: PathBuf,
    /// The media cache its pictures and texts are kept in.
    pictures: PathBuf,
    shelf: Arc<Shelf>,
    /// The copies somebody holds; the rest are on disk.
    copies: Mutex<HashMap<Address, Weak<Copy>>>,
    /// Why each silent address is, since this start.
    problems: Mutex<BTreeMap<Address, Problem>>,
    reading: Mutex<HashSet<Address>>,
    /// What the Add dialog looked at last: adding it asks nothing again.
    looked: Mutex<look::Preview>,
    installed: Mutex<Arc<[Installed]>>,
    overview: RwLock<Option<Arc<Overview>>>,
    /// Held while an overview is made, so an older one never replaces a newer.
    making: Mutex<()>,
}

impl Market {
    pub fn new(host: Arc<dyn PluginHost>, web: Arc<dyn Web>, here: Here, paths: &Paths, registry: &Registry) -> Self {
        let shelf = Arc::new(Shelf::new(web.clone(), host.clone()));
        registry.add(Capabilities { downloads: Some(shelf.clone()), ..Capabilities::default() });
        Self {
            host,
            web,
            here,
            book: OnceLock::new(),
            file: paths.repositories(),
            dir: paths.plugin_cache().join("market"),
            pictures: paths.pictures(),
            shelf,
            copies: Mutex::default(),
            problems: Mutex::default(),
            reading: Mutex::default(),
            looked: Mutex::default(),
            installed: Mutex::new(Arc::default()),
            overview: RwLock::default(),
            making: Mutex::default(),
        }
    }

    fn book(&self) -> &RwLock<Stored<Book>> {
        self.book.get_or_init(|| {
            self.sweep();
            RwLock::new(Stored::load(self.file.clone()))
        })
    }

    /// What was not read today, or did not answer.
    fn due(&self) -> Vec<Address> {
        let mut due = self.followed();
        let book = self.book().read();
        due.retain(|address| book.reads.get(address).is_none_or(|read| read.silent.is_some() || over(read.at)));
        due
    }

    /// Whether its server asked not to be asked yet.
    fn waits(&self, address: &Address) -> bool {
        let again = self.book().read().reads.get(address).map_or(0, |read| read.again);
        (1..=DAY.as_millis()).contains(&u128::from(again.saturating_sub(now())))
    }

    /// Where `plugin`'s updates are.
    fn source(&self, plugin: &Installed) -> Option<Address> {
        self.book().read().source(&plugin.origin).map(|(address, _)| address)
    }
}

/// A download as it goes. Dropping the stream stops it.
#[derive(Debug)]
pub enum Step {
    /// Bytes here so far, and in all when that is known.
    Downloading {
        done: u64,
        total: Option<u64>,
    },
    Ready(Box<Package>),
    Failed(Problem),
}

/// The market. Calls that read a file or the network say so: those block.
impl Plugins {
    /// What the screens draw, as it was last made; `None` before the first [`Self::refresh`].
    pub fn overview(&self) -> Option<Arc<Overview>> {
        self.market.overview.read().clone()
    }

    /// Makes the overview anew from the installed plugins and the kept copies (blocking).
    pub fn refresh(&self) -> Arc<Overview> {
        let making = self.market.making.lock();
        *self.market.installed.lock() = self.host.list().into();
        self.reckoned(making)
    }

    /// [`Self::refresh`] when somebody looks at the overview.
    pub(super) fn touch(&self) {
        if self.market.overview.read().is_some() {
            self.refresh();
        }
    }

    fn reckon(&self) -> Arc<Overview> {
        self.reckoned(self.market.making.lock())
    }

    fn reckoned(&self, _making: MutexGuard<()>) -> Arc<Overview> {
        let installed = self.market.installed.lock().clone();
        let overview = Arc::new(self.market.summary(&installed));
        *self.market.overview.write() = Some(overview.clone());
        self.tell(Event::Market);
        overview
    }

    /// The plugins of every repository that is on (blocking, a file each unless an earlier catalog is still held). It
    /// does not change: `Event::Market` says when to make another.
    pub fn catalog(&self) -> Arc<Catalog> {
        let market = &self.market;
        let addresses = market.book().read().repositories();
        let copies: Vec<_> = addresses.iter().filter(|(_, on)| *on).filter_map(|(address, _)| market.copy(address)).collect();
        let installed = market.installed.lock().clone();
        Arc::new(Catalog::of(&copies, &installed, |plugin| market.source(plugin), &market.here))
    }

    /// One page from a link, before following it. The kept copy is still checked at download (blocking).
    pub fn catalog_at(&self, address: &Address) -> Arc<Catalog> {
        let market = &self.market;
        let copies: Vec<_> = market.copy(address).into_iter().collect();
        let installed = market.installed.lock().clone();
        Arc::new(Catalog::of(&copies, &installed, |plugin| market.source(plugin), &market.here))
    }

    /// This Impulse and its system, which decide what runs.
    pub fn here(&self) -> &Here {
        &self.market.here
    }

    /// What is at the address the user typed (blocking).
    pub fn look(&self, typed: &str) -> Look {
        self.market.look(typed)
    }

    /// Follows the repository at `address` (blocking): as [`Self::look`] just read it, else read now.
    pub fn add_repository(&self, address: &Address) -> Result<(), Failure> {
        let market = &self.market;
        if !market.edit(|book| book.add(address.clone())) {
            return Err(Failure::new(FailureKind::Full));
        }
        let looked = market.looked.lock().answer.take_if(|looked| looked.copy.address == *address);
        match looked {
            Some(answer) => drop(market.keep(answer)?),
            None => self.read_all(vec![address.clone()]),
        }
        self.refresh();
        Ok(())
    }

    /// Turns a repository on or off (blocking): one that is off is not read, offers nothing and updates nothing.
    pub fn turn_repository(&self, address: &Address, on: bool) {
        self.market.edit(|book| book.turn(address, on));
        self.reckon();
        if on {
            self.read_all(vec![address.clone()]);
        }
    }

    /// Forgets a repository (blocking). What is installed from it stays, without updates; Impulse's own is only turned off.
    pub fn remove_repository(&self, address: &Address) {
        self.market.edit(|book| book.remove(address));
        self.market.prune();
        self.reckon();
    }

    /// Takes the new address of a repository or a plugin that moved (blocking); nothing changes unless it answers.
    pub fn follow_move(&self, old: &Address) -> Result<(), Problem> {
        let market = &self.market;
        let Some(new) = market.book().read().reads.get(old).and_then(|read| read.moved.clone()) else { return Ok(()) };
        if let read::Asked::New(answer) = market.ask(&new, None)? {
            market.keep(answer)?;
            market.edit(|book| book.follow(old, new));
        }
        self.reckon();
        Ok(())
    }

    /// Reads every repository that is on and every plugin's own address now (blocking). Each is shown as it answers.
    pub fn check(&self) {
        self.refresh();
        self.check_these(self.market.followed());
    }

    fn check_these(&self, addresses: Vec<Address>) {
        self.read_all(addresses);
        self.market.edit(|book| book.checked = Some(now()));
        self.market.prune();
        self.turn_off_withdrawn();
        self.refresh();
    }

    /// Reads one address again (blocking).
    pub fn check_one(&self, address: &Address) {
        self.read_all(vec![address.clone()]);
    }

    /// Reads what was not read today, or did not answer (blocking): what the browse page needs when it opens.
    pub fn check_due(&self) {
        let due = self.market.due();
        if !due.is_empty() {
            self.read_all(due);
            self.turn_off_withdrawn();
            self.refresh();
        }
    }

    /// Checks once a day for as long as it is polled. With nothing installed that a repository or an author updates, no
    /// server is asked.
    pub async fn keep_checked(self: Arc<Self>) {
        let mut wait = SETTLED;
        loop {
            async_io::Timer::after(wait).await;
            let plugins = self.clone();
            wait = blocking::unblock(move || {
                let updated = || plugins.host.list().iter().any(|plugin| plugins.market.source(plugin).is_some());
                let checked = plugins.market.book().read().checked.unwrap_or_default();
                if over(checked) && !plugins.safe_mode() && updated() {
                    plugins.refresh();
                    plugins.check_these(plugins.market.due());
                    return DAY;
                }
                DAY.saturating_sub(Duration::from_millis(now().saturating_sub(checked))).max(SETTLED)
            })
            .await;
        }
    }

    fn read_all(&self, addresses: Vec<Address>) {
        let market = &self.market;
        let asked = addresses.into_iter().filter(|address| !market.waits(address));
        let asked: Vec<_> = asked.filter(|address| market.reading.lock().insert(address.clone())).collect();
        if self.overview().is_some() {
            self.reckon();
        }
        // Held while the overview is made again and again, or each time would read every copy from disk.
        let held: Mutex<Vec<_>> = Mutex::new(market.followed().iter().filter_map(|address| market.copy(address)).collect());
        let left = Mutex::new(asked.iter());
        thread::scope(|scope| {
            for _ in 0..asked.len().min(READERS) {
                scope.spawn(|| {
                    while let Some(address) = { left.lock().next() } {
                        let copy = market.read(address);
                        held.lock().extend(copy);
                        market.reading.lock().remove(address);
                        self.reckon();
                    }
                });
            }
        });
    }

    /// A version its repository withdrew is turned off, once: the user may turn it on again.
    fn turn_off_withdrawn(&self) {
        for (id, version) in self.market.withdrawn() {
            // Another version may have come since the check began.
            let turned = self.change(|| {
                let there = self.host.list().iter().any(|plugin| plugin.id == id && plugin.version == version);
                if there {
                    self.host.set_enabled(&id, false)?;
                    self.publish(&id, None);
                }
                Ok(there)
            });
            match turned {
                Ok(true) => {
                    self.market.edit(|book| book.turned_off.insert(id.as_str().to_owned(), TurnedOff { version, at: now() }));
                }
                Ok(false) => {}
                Err(e) => log::warn!("{}: withdrawn and not turned off: {e}", id.as_str()),
            }
        }
    }

    /// Brings the plugin `id` from `address`, `version` of it or the newest that runs here. Nothing is installed: the
    /// package waits for [`Self::install_package`].
    pub fn download(self: &Arc<Self>, address: Address, id: SourceId, version: Option<Version>) -> BoxStream<'static, Step> {
        let (tx, rx) = mpsc::unbounded();
        let plugins = self.clone();
        let work = move || {
            let mut steps = paced(|done, total| tx.unbounded_send(Step::Downloading { done, total }).is_ok());
            let step = match plugins.market.download(&address, &id, version.as_ref(), &mut steps) {
                Ok(package) => Step::Ready(package.into()),
                Err(problem) => Step::Failed(problem),
            };
            let _ = tx.unbounded_send(step);
        };
        blocking::unblock(work).detach();
        rx.boxed()
    }

    /// Installs what the user approved and turns it on (blocking). Over a plugin from another place it keeps the
    /// settings and takes updates from the new one.
    pub fn install_package(&self, package: &Package) -> Result<(), Problem> {
        self.put_in(package, None)?;
        let market = &self.market;
        let looked =
            market.looked.lock().answer.take_if(
                |looked| matches!(&package.origin, model::PluginOrigin::Direct { address } if *address == looked.copy.address.url()),
            );
        if let Some(answer) = looked {
            market.keep(answer)?;
        }
        self.touch();
        Ok(())
    }

    fn put_in(&self, package: &Package, over: Option<&Installed>) -> Result<(), Problem> {
        let Package { approval, origin, file } = package;
        self.admit(&file.0, approval, origin, over)
    }

    /// What `listed` in `address` tells of itself (blocking, kept); what `own`, the installed version, brought stands in for
    /// what cannot be read. [`between`] picks an update's versions.
    pub fn documents(&self, address: &Address, listed: &Listed, own: Option<&Installed>) -> Documents {
        self.market.documents(address, &listed.id, own, &self.registry)
    }

    /// An icon, a screenshot or a look's picture of an index as an address for `img`.
    pub fn picture(&self, listed: &Listed, url: &str) -> Option<String> {
        self.market.picture(listed, url)
    }

    /// A picture among an installed plugin's files (its icon, a look's) as an address for `img`.
    pub fn own_picture(&self, plugin: &Installed, name: &str) -> String {
        self.market.file_picture(&plugin.id, &plugin.digest, name)
    }

    /// The icon of one that runs, as an address for `img`.
    pub fn icon(&self, plugin: &Active) -> Option<String> {
        Some(self.market.file_picture(&plugin.id, &plugin.digest, plugin.icon.as_deref()?))
    }

    /// The address for `img` of a picture a README names; `None`: its text stands for it.
    pub fn readme_picture(&self, readme: &Readme, named: &str) -> Option<String> {
        self.market.readme_picture(readme, named)
    }
}

/// Whether a day went by since `at`, or the clock went back past it.
fn over(at: u64) -> bool {
    now().checked_sub(at).is_none_or(|since| u128::from(since) >= DAY.as_millis())
}

/// `tell` once a percent, or each 64 KB of a length nobody told.
fn paced(mut tell: impl FnMut(u64, Option<u64>) -> bool) -> impl FnMut(u64, Option<u64>) -> bool {
    let mut next = 0;
    move |done, total| {
        if done < next {
            return true;
        }
        next = done + total.map_or(64 << 10, |total| total / 100);
        tell(done, total)
    }
}
