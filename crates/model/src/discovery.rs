//! Public listings. Only the query, site and paging context cross the finder boundary.

use std::sync::Arc;

use futures::future::BoxFuture;

use crate::{Failure, Locale, Ref};

pub const QUERY_BYTES: usize = 160;
pub const PAGE_SIZE: usize = 64;

pub trait Finder: Send + Sync {
    fn current(&self) -> bool;
    fn sites(&self) -> &[Site];
    /// Local offers for Choose. No guest call and no game identity.
    fn tables(&self) -> &[Entry] {
        &[]
    }
    /// One site, or one of its results. A cursor belongs to that listing only.
    fn search(
        &self,
        site: &Ref,
        locale: Locale,
        query: &str,
        group: Option<&Entry>,
        cursor: Option<&str>,
    ) -> BoxFuture<'static, Result<Page, Failure>>;
    /// Bytes for native intake only. Never imports, trusts code or selects a game.
    fn download(&self, confirmed: Confirmed) -> BoxFuture<'static, Result<Vec<u8>, Failure>>;
}

#[derive(Clone, Debug)]
pub struct Site {
    pub id: Ref,
    pub plugin: Arc<str>,
    pub title: Arc<str>,
    /// None for the plugin's own files.
    pub host: Option<Arc<str>>,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub enum Status {
    #[default]
    Ready,
    /// Unix seconds, not a countdown from when the UI next opens.
    Busy {
        until: u64,
    },
    Closed {
        page: Arc<str>,
    },
    Unavailable,
}

#[derive(Default, Debug)]
pub struct Page {
    pub rows: Vec<Entry>,
    pub next: Option<String>,
    pub status: Status,
    pub partial: bool,
    /// The site is still being looked through: `next` is no page more, but the rest of this answer.
    pub going: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Page(Arc<str>),
    Url { url: Arc<str>, member: Option<Arc<str>> },
    Asset(Arc<str>),
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: Ref,
    pub site: Ref,
    pub name: Arc<str>,
    /// From the checked address, or the plugin's name for an asset.
    pub host: Arc<str>,
    pub target: Target,
    pub table: bool,
    pub author: Option<Arc<str>>,
    pub version: Option<Arc<str>>,
    /// ISO calendar date, when stated.
    pub date: Option<Arc<str>>,
    pub games: Option<u32>,
    pub size: Option<u64>,
    pub game: Option<Arc<str>>,
}

pub struct Confirmed(Entry);

impl Entry {
    /// Whether it is a table that can be added, not a page to open.
    pub fn can_confirm(&self) -> bool {
        self.table && !matches!(self.target, Target::Page(_))
    }

    /// Capture the exact file under Add, not an index into mutable results.
    pub fn confirm(&self) -> Option<Confirmed> {
        self.can_confirm().then(|| Confirmed(self.clone()))
    }

    pub fn filename(&self) -> &str {
        match &self.target {
            Target::Asset(path) => path.rsplit('/').next().unwrap_or(path),
            _ => &self.name,
        }
    }
}

impl Confirmed {
    pub fn entry(&self) -> &Entry {
        &self.0
    }
}

/// Name matching only, never a claim about game compatibility.
pub fn compact(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
