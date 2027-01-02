//! What the market asks the network for, and every way that fails, as facts for the UI to word.

use std::{
    io::{self, ErrorKind},
    path::{Component, Path, Prefix},
    time::Duration,
};

use fetch::Refused;
use model::{
    Failure, FailureKind, Refusal,
    market::{System, Withdrawn},
};
use semver::Version;

use super::address::host;

const TEXT_TIME: Duration = Duration::from_secs(60);
/// Of a whole package: a stalled server is given up on long before.
const PACKAGE_TIME: Duration = Duration::from_secs(30 * 60);

/// Https GETs of public addresses; blocking.
pub(crate) trait Web: Send + Sync {
    /// `url`'s body of at most `most` bytes, or that it is still the one `etag` names.
    fn read(&self, url: &str, etag: Option<&str>, most: u64) -> Result<Got, Problem>;
    /// `url`'s body in pieces, at most `most` bytes in all; an `Err` of `chunk` ends it. Returns whether it is there.
    fn save(&self, url: &str, most: u64, chunk: &mut dyn FnMut(&[u8]) -> anyhow::Result<()>) -> anyhow::Result<bool>;
}

/// An answer, `at` the address that gave it.
pub(crate) enum Got {
    Same { at: String },
    Found { at: String, body: Vec<u8>, etag: Option<String> },
    Missing,
}

/// Why something of the market did not happen.
#[derive(Clone, Debug)]
pub enum Problem {
    /// No answer: this PC is offline, or that host is.
    Offline {
        host: String,
    },
    /// It answered with an error.
    Server {
        host: String,
        status: u16,
        /// How long it asked not to be asked again.
        wait: Option<Duration>,
    },
    /// It no longer has the file.
    Missing {
        host: String,
    },
    /// The download ended early.
    Broken {
        host: String,
        done: u64,
        total: Option<u64>,
    },
    /// The file is not the one its repository lists: nothing of it was used.
    Differs {
        host: String,
    },
    /// What came cannot be installed, and what its author has to mend.
    Refused(Refusal),
    /// It needs a newer Impulse than `Plugins::here`. `older`: a version that runs on this one.
    NeedsNewer {
        needs: Version,
        older: Option<Version>,
    },
    /// It is for other systems.
    NotHere {
        systems: Vec<System>,
    },
    Withdrawn(Withdrawn),
    /// No room on `drive` (`C:`).
    NoSpace {
        drive: String,
        needed: u64,
        free: u64,
    },
    Other(Failure),
}

impl From<Failure> for Problem {
    fn from(failure: Failure) -> Self {
        Self::Other(failure)
    }
}

impl From<anyhow::Error> for Problem {
    fn from(error: anyhow::Error) -> Self {
        Self::Other(error.into())
    }
}

impl Problem {
    pub(super) fn refused(detail: &str) -> Self {
        Self::Other(Failure { detail: detail.into(), ..Failure::new(FailureKind::Refused) })
    }

    /// Why a read of `url` gave nothing.
    fn of(url: &str, error: anyhow::Error) -> Self {
        if error.is::<Refused>() {
            return Self::Other(error.context(Failure::new(FailureKind::Refused)).into());
        }
        log::debug!("plugins: {error:#}");
        Self::Offline { host: host(url).to_owned() }
    }

    /// `of` a write into `dir` of `needed` bytes that failed.
    pub(super) fn written(error: anyhow::Error, dir: &Path, needed: u64) -> Self {
        let full = |error: &io::Error| matches!(error.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded);
        if error.chain().any(|cause| cause.downcast_ref().is_some_and(full)) {
            return Self::NoSpace { drive: drive(dir), needed, free: disk::free(dir).unwrap_or_default() };
        }
        error.into()
    }

    /// An `Err` when `dir`'s drive has no room for `needed` bytes.
    pub(in crate::plugins) fn room(dir: &Path, needed: u64) -> Result<(), Self> {
        match disk::free(dir) {
            Some(free) if free < needed => Err(Self::NoSpace { drive: drive(dir), needed, free }),
            _ => Ok(()),
        }
    }
}

fn drive(path: &Path) -> String {
    match path.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => format!("{}:", char::from(letter)),
            _ => prefix.as_os_str().to_string_lossy().into_owned(),
        },
        _ => String::new(),
    }
}

pub(crate) struct Internet;

impl Web for Internet {
    fn read(&self, url: &str, etag: Option<&str>, most: u64) -> Result<Got, Problem> {
        let (at, answer) = fetch::guarded_since(url, &|_| true, etag, most, TEXT_TIME).map_err(|e| Problem::of(url, e))?;
        match answer.status {
            200 => Ok(Got::Found { at, body: answer.body, etag: answer.etag }),
            304 => Ok(Got::Same { at }),
            404 | 410 => Ok(Got::Missing),
            status => Err(Problem::Server { host: host(url).to_owned(), status, wait: answer.wait }),
        }
    }

    fn save(&self, url: &str, most: u64, chunk: &mut dyn FnMut(&[u8]) -> anyhow::Result<()>) -> anyhow::Result<bool> {
        match fetch::guarded_chunks(url, &|_| true, most, PACKAGE_TIME, chunk)? {
            200 => Ok(true),
            404 | 410 => Ok(false),
            status => Err(anyhow::Error::new(Status(status))),
        }
    }
}

/// A refusal of the server, found in an error by its type.
#[derive(Debug)]
pub(super) struct Status(pub u16);

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HTTP {}", self.0)
    }
}

impl std::error::Error for Status {}
