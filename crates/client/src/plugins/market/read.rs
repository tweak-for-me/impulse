//! One address read: its `index.json`, else its `manifest.json`, kept on disk as it came.

use std::{
    path::PathBuf,
    sync::{Arc, Weak},
    time::Duration,
};

use model::{
    Failure, PluginHost,
    market::{Index, Listed, Reading},
};
use sha2::{Digest, Sha256};

use super::{
    Address, DAY, Market, Problem,
    book::{Book, Read},
    web::Got,
};
use crate::storage::{hex, now};

/// An index of ten thousand plugins is smaller.
const INDEX: u64 = 16 << 20;

/// What an address answered last, checked.
pub(super) struct Copy {
    pub address: Address,
    pub reading: Reading,
    by_id: Vec<usize>,
    /// Of its bytes: what the index names without a version is asked for again when it changes.
    pub stamp: String,
}

impl Copy {
    fn of(host: &dyn PluginHost, address: &Address, bytes: &[u8], from: &str, single: bool) -> Result<Self, Failure> {
        let reading = if single {
            let plugin = host.alone(bytes, from)?;
            let index = Index { name: plugin.name.clone(), icon: plugin.about.icon.clone(), moved: None, plugins: vec![plugin] };
            Reading { index, skipped: Vec::new() }
        } else {
            host.index(bytes, from)?
        };
        let mut by_id: Vec<_> = (0..reading.index.plugins.len()).collect();
        by_id.sort_unstable_by_key(|&at| &reading.index.plugins[at].id);
        Ok(Self { address: address.clone(), reading, by_id, stamp: hex(&Sha256::digest(bytes)[..4]) })
    }

    pub fn listed(&self, id: &str) -> Option<&Listed> {
        let plugins = &self.reading.index.plugins;
        let i = self.by_id.binary_search_by(|&at| plugins[at].id.as_str().cmp(id)).ok()?;
        Some(&plugins[self.by_id[i]])
    }
}

pub(super) enum Asked {
    /// As the copy we have; where it is now, when that is elsewhere.
    Same(Option<Address>),
    New(Answer),
}

/// What an address says now, not kept yet.
pub(super) struct Answer {
    body: Vec<u8>,
    pub read: Read,
    pub copy: Arc<Copy>,
}

impl Market {
    pub(super) fn file(&self, address: &Address) -> PathBuf {
        self.dir.join(format!("{}.json", hex(&Sha256::digest(address.url())[..12])))
    }

    /// The last good copy of `address`; read from disk unless somebody still holds it.
    pub(super) fn copy(&self, address: &Address) -> Option<Arc<Copy>> {
        let mut copies = self.copies.lock();
        if let Some(copy) = copies.get(address).and_then(Weak::upgrade) {
            return Some(copy);
        }
        let read = self.book().read().reads.get(address)?.clone();
        let bytes = disk::bounded_file(&self.file(address), INDEX).ok()?;
        let copy = Copy::of(&*self.host, address, &bytes, &read.from, read.single);
        let copy = Arc::new(copy.inspect_err(|e| log::warn!("plugins: the copy of {address}: {e}")).ok()?);
        copies.insert(address.clone(), Arc::downgrade(&copy));
        Some(copy)
    }

    /// Asks `address`; without `known` it is read whole.
    pub(super) fn ask(&self, address: &Address, known: Option<&Read>) -> Result<Asked, Problem> {
        // What the user followed as a repository does not turn into a plugin of its own, nor the other way.
        let kinds = match known {
            Some(read) if read.single => &[true][..],
            Some(_) => &[false],
            None => &[false, true],
        };
        for &single in kinds {
            let url = if single { address.manifest() } else { address.url().to_owned() };
            let mut got = self.web.read(&url, known.and_then(|read| read.etag.as_deref()), INDEX)?;
            // An ETag says nothing of another address, where a redirect may lead now.
            if matches!(&got, Got::Same { at } if known.is_some_and(|read| read.from != *at)) {
                got = self.web.read(&url, None, INDEX)?;
            }
            match got {
                Got::Missing => {}
                Got::Same { at } => {
                    let said = self.copy(address).and_then(|copy| copy.reading.index.moved.clone());
                    let etag = known.and_then(|read| read.etag.as_deref());
                    return Ok(Asked::Same(self.moved(address, single, &at, etag, said.as_deref())));
                }
                Got::Found { at, body, etag } => {
                    let copy = Arc::new(Copy::of(&*self.host, address, &body, &at, single)?);
                    let moved = self.moved(address, single, &at, etag.as_deref(), copy.reading.index.moved.as_deref());
                    let read = Read { at: now(), from: at, etag, single, moved, ..Read::default() };
                    return Ok(Asked::New(Answer { body, read, copy }));
                }
            }
        }
        Err(Problem::Missing { host: address.host().to_owned() })
    }

    /// Where `address` is now, when it says so or sends there.
    fn moved(&self, address: &Address, single: bool, at: &str, etag: Option<&str>, said: Option<&str>) -> Option<Address> {
        let sent = || match address.github() {
            // A renamed repository's raw files answer under its old name; its pages send to the new one.
            Some((owner, name)) => {
                let file = if single { "manifest.json" } else { "index.json" };
                match self.web.read(&format!("https://github.com/{owner}/{name}/raw/HEAD/{file}"), etag, INDEX) {
                    Ok(Got::Same { at } | Got::Found { at, .. }) => Address::parse(&at),
                    _ => None,
                }
            }
            // A query is a storage's pass for one download, not an address.
            None => Address::parse(at).filter(|_| !at.contains('?')),
        };
        said.and_then(Address::parse).or_else(sent).filter(|moved| moved != address)
    }

    /// Keeps `answer` as the last good copy.
    pub(super) fn keep(&self, answer: Answer) -> Result<Arc<Copy>, Failure> {
        let Answer { body, read, copy } = answer;
        let address = copy.address.clone();
        disk::replace(&self.file(&address), &body)?;
        self.copies.lock().insert(address.clone(), Arc::downgrade(&copy));
        self.edit(|book| book.reads.insert(address, read));
        Ok(copy)
    }

    /// Reads `address` again, keeping the last good copy of one that is silent; what it says now, or said then.
    pub(super) fn read(&self, address: &Address) -> Option<Arc<Copy>> {
        let copy = self.copy(address);
        let known = copy.as_ref().and_then(|_| self.book().read().reads.get(address).cloned());
        let asked = self.ask(address, known.as_ref()).and_then(|answer| match answer {
            Asked::New(answer) => Ok(Some(self.keep(answer)?)),
            Asked::Same(moved) => {
                self.edit(|book| {
                    let read = book.reads.entry(address.clone()).or_default();
                    (read.at, read.silent, read.again, read.moved) = (now(), None, 0, moved);
                });
                Ok(copy.clone())
            }
        });
        match asked {
            Ok(copy) => {
                self.problems.lock().remove(address);
                copy
            }
            Err(problem) => {
                log::warn!("plugins: {address} not read: {problem:?}");
                let wait = if let Problem::Server { wait: Some(wait), .. } = &problem { (*wait).min(DAY) } else { Duration::ZERO };
                self.edit(|book| {
                    let read = book.reads.entry(address.clone()).or_default();
                    read.silent.get_or_insert_with(now);
                    read.again = now() + wait.as_millis() as u64;
                });
                self.problems.lock().insert(address.clone(), problem);
                copy
            }
        }
    }

    pub(super) fn edit<R>(&self, change: impl FnOnce(&mut Book) -> R) -> R {
        self.book().write().edit(change)
    }
}
