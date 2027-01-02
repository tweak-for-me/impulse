//! What is at an address, before the user follows it.

use std::sync::Arc;

use model::market::{Kind, Listed, Skipped};

use super::{
    Address, Market, Problem,
    read::{Answer, Asked},
};

#[derive(Debug)]
pub enum Look {
    /// The text is no web address.
    NotAnAddress,
    /// It is on the list already.
    Known(Address),
    Repository(Box<Repository>),
    /// One plugin, which its own address would update: [`super::Plugins::download`] takes it from there.
    Plugin {
        address: Address,
        listed: Box<Listed>,
        moved: Option<Address>,
    },
    /// It answers, and has neither an `index.json` nor a `manifest.json`.
    Nothing(Address),
    Failed(Address, Problem),
}

/// A repository not followed yet.
#[derive(Debug)]
pub struct Repository {
    pub address: Address,
    /// Where it says it is now.
    pub moved: Option<Address>,
    pub name: String,
    /// An address for `img`.
    pub icon: Option<String>,
    pub plugins: usize,
    /// The first three names and their icon URLs for the Add dialog.
    pub sample: Vec<(String, Option<String>)>,
    /// How many there are of each kind, in `Kind::ALL`'s order.
    pub kinds: [usize; Kind::ALL.len()],
    pub skipped: Vec<Skipped>,
}

#[derive(Default)]
pub(super) struct Preview {
    request: u64,
    pub answer: Option<Answer>,
}

impl Market {
    pub(super) fn look(&self, typed: &str) -> Look {
        let Some(address) = Address::parse(typed) else { return Look::NotAnAddress };
        if self.book().read().has(&address) {
            return Look::Known(address);
        }
        // Cancelling Add does not stop the blocking read. A late answer must not evict a newer preview.
        let request = {
            let mut preview = self.looked.lock();
            preview.request += 1;
            preview.request
        };
        let answer = match self.ask(&address, None) {
            Ok(Asked::New(answer)) => answer,
            Ok(Asked::Same(_)) | Err(Problem::Missing { .. }) => return Look::Nothing(address),
            Err(problem) => return Look::Failed(address, problem),
        };
        let Answer { read, copy, .. } = &answer;
        let moved = read.moved.clone();
        let index = &copy.reading.index;
        let look = if read.single {
            Look::Plugin { address: address.clone(), listed: Box::new(index.plugins[0].clone()), moved }
        } else {
            let mut kinds = [0; Kind::ALL.len()];
            for listed in &index.plugins {
                let of = Kind::of(&self.here.best(listed).unwrap_or(&listed.releases[0]).adds);
                kinds.iter_mut().zip(Kind::ALL).for_each(|(count, kind)| *count += usize::from(of.contains(&kind)));
            }
            Look::Repository(Box::new(Repository {
                address: address.clone(),
                moved,
                name: index.name.clone(),
                icon: self.icon(copy),
                plugins: index.plugins.len(),
                sample: index
                    .plugins
                    .iter()
                    .take(3)
                    .map(|p| {
                        let art = p.about.icon.as_deref().and_then(|url| self.picture(p, url));
                        (p.name.clone(), art)
                    })
                    .collect(),
                kinds,
                skipped: copy.reading.skipped.clone(),
            }))
        };
        let mut preview = self.looked.lock();
        if preview.request == request {
            self.copies.lock().insert(address, Arc::downgrade(copy));
            preview.answer = Some(answer);
        }
        look
    }
}
