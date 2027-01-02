//! What there is to browse: the plugins of every repository that is on, merged by id. Made once when an index or an
//! installed plugin changes; a search only walks it.

use std::{cmp::Reverse, collections::HashMap, sync::Arc};

use model::{
    Installed, SourceId,
    market::{Day, Kind, Listed, Release},
};
use semver::Version;

use super::{Address, Here, Runs, Standing, read::Copy};

pub struct Catalog {
    /// By name.
    entries: Vec<Entry>,
    /// The entries' places, the latest release first; one without a date is last.
    newest: Vec<usize>,
    /// How many repositories they are from.
    pub repositories: usize,
}

pub struct Entry {
    pub id: SourceId,
    copy: Arc<Copy>,
    at: usize,
    /// What it is for, its main kind first.
    pub kinds: Vec<Kind>,
    pub standing: Standing,
    /// Some version of it runs on this PC.
    pub works: bool,
    /// The other repositories that list it, in the user's order.
    pub elsewhere: Vec<Elsewhere>,
    /// Name, author and description, in lower case.
    words: String,
    date: Option<Day>,
}

/// A repository that lists a plugin too.
#[derive(Clone, Debug, PartialEq)]
pub struct Elsewhere {
    pub address: Address,
    pub repository: String,
    pub version: Version,
}

#[derive(Clone, Debug, Default)]
pub struct Search {
    pub text: String,
    pub kind: Option<Kind>,
    pub repository: Option<Address>,
    /// Only what runs on this PC.
    pub works: bool,
    /// The latest release first, else by name.
    pub newest: bool,
}

/// What a search found, by its place in the catalog.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    pub rows: Vec<usize>,
    /// In this kind and repository before the text filter.
    pub total: usize,
    /// How many there are of each kind for the rest of the search, in `Kind::ALL`'s order.
    pub kinds: [usize; Kind::ALL.len()],
    /// Of all kinds together.
    pub every: usize,
}

impl Entry {
    /// What its repository says of it: the one it is installed from, else the first that lists it.
    pub fn listed(&self) -> &Listed {
        &self.copy.reading.index.plugins[self.at]
    }

    pub fn from(&self) -> &Address {
        &self.copy.address
    }

    pub fn repository(&self) -> &str {
        &self.copy.reading.index.name
    }

    /// The release its page is about: the one to install, else its newest.
    pub fn release(&self, here: &Here) -> &Release {
        here.best(self.listed()).unwrap_or(&self.listed().releases[0])
    }
}

impl Catalog {
    /// `copies`: the repositories in the user's order. `source`: where an installed plugin's updates are.
    pub(super) fn of(copies: &[Arc<Copy>], installed: &[Installed], source: impl Fn(&Installed) -> Option<Address>, here: &Here) -> Self {
        let installed: HashMap<_, _> = installed.iter().map(|plugin| (plugin.id.as_str(), (plugin, source(plugin)))).collect();
        let mut listings: HashMap<SourceId, Vec<(&Arc<Copy>, usize)>> = HashMap::new();
        for copy in copies {
            for (at, listed) in copy.reading.index.plugins.iter().enumerate() {
                let Some(id) = SourceId::plugin(&listed.id) else { continue };
                listings.entry(id).or_default().push((copy, at));
            }
        }
        let entry = |(id, mut listings): (SourceId, Vec<(&Arc<Copy>, usize)>)| {
            let (plugin, from) = installed.get(id.as_str()).map_or((None, None), |(plugin, from)| (Some(*plugin), from.as_ref()));
            // Stable: the rest keeps the user's order.
            listings.sort_by_key(|(copy, _)| Some(&copy.address) != from);
            let (copy, at) = listings[0];
            let listed = &copy.reading.index.plugins[at];
            // A plugin followed elsewhere is not updated from here.
            let here_from = plugin.filter(|_| from == Some(&copy.address));
            let standing = match plugin {
                Some(plugin) if here_from.is_none() => {
                    if plugin.enabled {
                        Standing::Installed
                    } else {
                        Standing::Off
                    }
                }
                _ => here.standing(listed, here_from),
            };
            let about = &listed.about;
            let words = [Some(listed.name.as_str()), about.author.as_deref(), about.description.as_deref()];
            let best = here.best(listed);
            Entry {
                id,
                kinds: Kind::of(&best.unwrap_or(&listed.releases[0]).adds),
                standing,
                // A withdrawal removes the download, not the installed copy or its warning.
                works: best.is_some() || plugin.is_some_and(|p| here.runs(&p.needs) == Runs::Yes),
                elsewhere: listings[1..].iter().map(|(copy, at)| Elsewhere::of(copy, &copy.reading.index.plugins[*at])).collect(),
                words: words.into_iter().flatten().collect::<Vec<_>>().join("\n").to_lowercase(),
                date: listed.releases.iter().filter(|release| release.withdrawn.is_none()).filter_map(|release| release.date).max(),
                copy: copy.clone(),
                at,
            }
        };
        let mut entries: Vec<_> = listings.into_iter().map(entry).collect();
        entries.sort_by_cached_key(|entry| (entry.listed().name.to_lowercase(), entry.listed().id.clone()));
        let mut newest: Vec<_> = (0..entries.len()).collect();
        newest.sort_by_key(|&at| Reverse(entries[at].date));
        Self { entries, newest, repositories: copies.len() }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn find(&self, id: &SourceId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == *id)
    }

    /// One pass over the entries: ten thousand take 8 ms in a debug build, so a key press may wait for it.
    pub fn search(&self, search: &Search) -> Found {
        let text = search.text.trim().to_lowercase();
        let terms: Vec<_> = text.split_whitespace().collect();
        let mut found = Found::default();
        let mut take = |at: usize| {
            let entry = &self.entries[at];
            let from = |address: &Address| entry.from() == address || entry.elsewhere.iter().any(|other| other.address == *address);
            if search.works && !entry.works || !search.repository.as_ref().is_none_or(from) {
                return;
            }
            let matches_kind = search.kind.is_none_or(|kind| entry.kinds.contains(&kind));
            found.total += usize::from(matches_kind);
            if !terms.iter().all(|term| entry.words.contains(term)) {
                return;
            }
            found.every += 1;
            for (kind, count) in Kind::ALL.iter().zip(&mut found.kinds) {
                *count += usize::from(entry.kinds.contains(kind));
            }
            if matches_kind {
                found.rows.push(at);
            }
        };
        if search.newest {
            self.newest.iter().for_each(|&at| take(at))
        } else {
            (0..self.entries.len()).for_each(take)
        }
        found
    }
}

impl Elsewhere {
    pub(super) fn of(copy: &Copy, listed: &Listed) -> Self {
        let version = listed.releases[0].version.clone();
        Self { address: copy.address.clone(), repository: copy.reading.index.name.clone(), version }
    }
}
