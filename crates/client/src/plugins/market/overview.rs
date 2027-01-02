//! The installed plugins beside what their repositories say of them, and the repositories themselves.

use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

use model::{
    Installed, SourceId,
    market::{Skipped, Withdrawn},
};

use super::{Address, Elsewhere, Market, Problem, TurnedOff, Update, book::Book, here::withdrawn, read::Copy};

/// What the screens of plugins draw. It never changes: another is made when something in it does.
#[derive(Debug, Default)]
pub struct Overview {
    /// By id.
    pub plugins: Vec<Row>,
    /// Impulse's own first, then the user's in their order. Plugins that are their own address are in `plugins`.
    pub repositories: Vec<Repository>,
    /// When all were last checked, ms since 1970.
    pub checked: Option<u64>,
}

#[derive(Debug)]
pub struct Row {
    pub plugin: Installed,
    /// Where its updates come from; `None` for one from a file.
    pub from: Option<From>,
    pub update: Option<Update>,
    /// Its repository no longer offers this version.
    pub withdrawn: Option<Withdrawn>,
    /// When Impulse turned it off for that; `None` once the user turned it on again.
    pub turned_off: Option<TurnedOff>,
    /// The other repositories that have it.
    pub elsewhere: Vec<Elsewhere>,
}

#[derive(Debug)]
pub struct From {
    pub address: Address,
    /// The repository's name; the plugin's for one that is its own address.
    pub name: String,
    /// It is the plugin's own address, no repository's.
    pub own: bool,
    /// Its repository is on the list and on: without that nothing updates it.
    pub followed: bool,
    pub contact: Contact,
}

/// How an address answers.
#[derive(Clone, Debug, Default)]
pub struct Contact {
    /// When it last did, ms since 1970: the age of what is shown.
    pub read: Option<u64>,
    /// It is being asked now.
    pub reading: bool,
    /// Since when it does not.
    pub silent: Option<u64>,
    /// Why, when it was asked since the app started.
    pub problem: Option<Problem>,
    /// Its new address, for the user to take.
    pub moved: Option<Address>,
}

#[derive(Debug)]
pub struct Repository {
    pub address: Address,
    /// Impulse's own: it can be turned off and stays on the list.
    pub official: bool,
    pub on: bool,
    /// `None` until it answered once.
    pub name: Option<String>,
    /// An address for `img`.
    pub icon: Option<String>,
    /// How many plugins its last answer has.
    pub plugins: usize,
    /// What of it could not be read.
    pub skipped: Vec<Skipped>,
    pub contact: Contact,
}

impl Overview {
    /// Indices in `plugins` that would lose updates if this repository were removed.
    pub fn installed_from(&self, address: &Address) -> Vec<usize> {
        self.plugins
            .iter()
            .enumerate()
            .filter_map(|(i, row)| row.from.as_ref().is_some_and(|from| !from.own && from.address == *address).then_some(i))
            .collect()
    }

    pub fn row(&self, id: &SourceId) -> Option<&Row> {
        let at = self.plugins.binary_search_by(|row| row.plugin.id.as_str().cmp(id.as_str())).ok()?;
        Some(&self.plugins[at])
    }
}

impl Market {
    pub(super) fn summary(&self, installed: &[Installed]) -> Overview {
        let book: Book = (**self.book().read()).clone();
        let repositories = book.repositories();
        let on: HashSet<_> = repositories.iter().filter(|(_, on)| *on).map(|(address, _)| address).collect();
        let sources: Vec<_> = installed.iter().map(|plugin| book.source(&plugin.origin)).collect();
        let own = sources.iter().flatten().filter(|(_, own)| *own).map(|(address, _)| address);
        let copies: BTreeMap<_, _> = repositories
            .iter()
            .map(|(address, _)| address)
            .chain(own)
            .filter_map(|address| Some((address.clone(), self.copy(address)?)))
            .collect();
        let plugins = installed.iter().zip(&sources).map(|(plugin, source)| {
            let id = plugin.id.plugin_id().unwrap_or_default();
            let from = source.as_ref().map(|(address, own)| From {
                name: copies.get(address).map_or_else(|| address.to_string(), |copy| copy.reading.index.name.clone()),
                own: *own,
                followed: *own || on.contains(address),
                contact: self.contact(&book, address),
                address: address.clone(),
            });
            let listed = from.as_ref().filter(|from| from.followed).and_then(|from| copies.get(&from.address)?.listed(id));
            let withdrawn = listed.and_then(|listed| withdrawn(listed, &plugin.version)).cloned();
            let other = |(address, on): &(Address, bool)| {
                let copy = copies.get(address).filter(|_| *on && from.as_ref().is_none_or(|from| from.address != *address))?;
                Some(Elsewhere::of(copy, copy.listed(id)?))
            };
            Row {
                update: listed.and_then(|listed| self.here.update(listed, plugin)),
                turned_off: book.turned_off(&plugin.id, &plugin.version).filter(|_| !plugin.enabled).cloned(),
                withdrawn,
                elsewhere: repositories.iter().filter_map(other).collect(),
                plugin: plugin.clone(),
                from,
            }
        });
        let mut plugins: Vec<_> = plugins.collect();
        plugins.sort_unstable_by(|a, b| a.plugin.id.as_str().cmp(b.plugin.id.as_str()));
        let official = book.official();
        let repositories = repositories.iter().map(|(address, on)| {
            let copy = copies.get(address);
            Repository {
                official: *address == official,
                on: *on,
                name: copy.map(|copy| copy.reading.index.name.clone()),
                icon: copy.and_then(|copy| self.icon(copy)),
                plugins: copy.map_or(0, |copy| copy.reading.index.plugins.len()),
                skipped: copy.map(|copy| copy.reading.skipped.clone()).unwrap_or_default(),
                contact: self.contact(&book, address),
                address: address.clone(),
            }
        });
        Overview { repositories: repositories.collect(), plugins, checked: book.checked }
    }

    fn contact(&self, book: &Book, address: &Address) -> Contact {
        let read = book.reads.get(address);
        Contact {
            read: read.map(|read| read.at).filter(|&at| at > 0),
            reading: self.reading.lock().contains(address),
            silent: read.and_then(|read| read.silent),
            problem: self.problems.lock().get(address).cloned(),
            moved: read.and_then(|read| read.moved.clone()),
        }
    }

    pub(super) fn icon(&self, copy: &Arc<Copy>) -> Option<String> {
        self.shelf.web("picture", &copy.stamp, copy.reading.index.icon.as_deref()?)
    }

    /// Every address whose answer is used: the repositories that are on and the plugins that are their own.
    pub(super) fn followed(&self) -> Vec<Address> {
        let installed = self.installed.lock().clone();
        let book = self.book().read();
        let repositories = book.repositories().into_iter().filter(|(_, on)| *on).map(|(address, _)| address);
        let own = installed.iter().filter_map(|plugin| book.source(&plugin.origin)).filter(|(_, own)| *own).map(|(address, _)| address);
        let mut all: Vec<_> = repositories.chain(own).collect();
        let mut seen = HashSet::new();
        all.retain(|address| seen.insert(address.clone()));
        all
    }

    /// Forgets the answers nobody uses any more.
    pub(super) fn prune(&self) {
        let used = self.followed();
        let gone: Vec<_> = {
            let book = self.book().read();
            book.reads.keys().filter(|address| !used.contains(address) && !book.has(address)).cloned().collect()
        };
        for address in &gone {
            let _ = std::fs::remove_file(self.file(address));
        }
        if !gone.is_empty() {
            self.edit(|book| gone.iter().for_each(|address| drop(book.reads.remove(address))));
        }
    }

    /// The running plugins whose version was withdrawn and that were not turned off for it before, with that version.
    pub(super) fn withdrawn(&self) -> Vec<(SourceId, String)> {
        let installed = self.installed.lock().clone();
        let book: Book = (**self.book().read()).clone();
        let rows = self.summary(&installed).plugins;
        let news = rows.into_iter().filter(|row| row.withdrawn.is_some() && row.plugin.enabled);
        let news = news.filter(|row| book.turned_off(&row.plugin.id, &row.plugin.version).is_none());
        news.map(|row| (row.plugin.id, row.plugin.version)).collect()
    }
}
