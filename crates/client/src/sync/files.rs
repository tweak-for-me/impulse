//! The pictures, clips and icons the maps name, one object each: `f-<name>`, the same on every PC, as a file is named by
//! its bytes. A PC sends what it has and the store lacks, and brings what it lacks and the store has, a few at a time.
//! The store may hold a file twice (two PCs sent it at once): both are the same bytes, so neither is removed. A file no
//! map names any more goes a day after a round first found it so.

use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

use blocking::unblock;
use futures::{StreamExt, stream};
use model::{Cloud, Failure, FailureKind, Object};

use super::{Cursor, Report};
use crate::{
    map::{media, state::Unread},
    storage::{self, Stored},
};

const PREFIX: &str = "f-";
/// The most a picture or clip may weigh to travel; an icon's bound is its own.
const MAX_FILE: u64 = 1 << 30;
/// Files moving at once: each waits on the store more than on its bytes.
const AT_ONCE: usize = 4;
/// How long a file no map names stays: one just sent waits for the bundle that names it.
pub(super) const GRACE_MS: u64 = 24 * 60 * 60 * 1000;

/// The kept file an object of the store is.
pub(super) fn parse_name(name: &str) -> Option<&str> {
    name.strip_prefix(PREFIX).filter(|name| media::canonical(name, false) || media::canonical(name, true))
}

/// A file one side lacks: this PC (with the store's copies not refused, in order), or the store.
enum Move {
    Bring(String, Vec<Object>),
    Send(String),
}

/// How a move ended; a failure ends the round.
enum Outcome {
    Brought,
    Sent(u64),
    /// Not moved this round: no copy of the store was its bytes, or the store has no room.
    Skipped,
    /// Not moved this round, and why.
    Failed(String),
}

/// A move's outcome and the store's copies it found not to be their name's bytes.
struct Moved {
    refused: Vec<(Object, String)>,
    outcome: Result<Outcome, Failure>,
}

/// The store's bytes as they come, and whether a read of them failed: the connection's failure, not this PC's.
struct Remote {
    body: Box<dyn Read + Send>,
    broke: bool,
}

impl Read for Remote {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.body.read(buf).inspect_err(|_| self.broke = true)
    }
}

fn round_ending(failure: &Failure) -> bool {
    matches!(failure.kind, FailureKind::Offline | FailureKind::SignedOut)
}

impl Moved {
    /// Counts it into the round's `report`; a copy refused is not fetched again. A failure ends the round.
    fn settle(self, cursor: &mut Stored<Cursor>, report: &mut Report) -> Result<(), Failure> {
        for (object, why) in self.refused {
            cursor.get_mut().skip(&object, &Unread::Damaged(why), "a file of the store");
            report.damaged += 1;
        }
        match self.outcome? {
            Outcome::Brought => report.fetched += 1,
            Outcome::Sent(size) => {
                report.sent += 1;
                report.stored.files += size;
            }
            Outcome::Failed(why) => {
                log::warn!("{why}");
                report.failed += 1;
            }
            Outcome::Skipped => {}
        }
        Ok(())
    }
}

/// Brings and sends the files `named` (kept in `dir`) that one side lacks, `AT_ONCE` at a time; `at` hears how many
/// moved, of all. `there`: the store's files.
pub(super) async fn carry(
    cloud: &dyn Cloud,
    cursor: &mut Stored<Cursor>,
    dir: PathBuf,
    there: HashMap<String, Vec<Object>>,
    named: BTreeSet<String>,
    report: &mut Report,
    mut at: impl FnMut(usize, usize),
) -> Result<(), Failure> {
    let moves = plan(cursor, &dir, &there, named).await;
    let of = moves.len();
    if of == 0 {
        return Ok(());
    }
    at(0, of);
    let full = Cell::new(false);
    let (dir, full) = (dir.as_path(), &full);
    let mut moving = stream::iter(moves)
        .map(|one| async move {
            match one {
                Move::Bring(name, copies) => bring(cloud, dir, name, copies).await,
                Move::Send(name) => Moved { refused: Vec::new(), outcome: send(cloud, dir, name, full).await },
            }
        })
        .buffer_unordered(AT_ONCE);
    let mut done = 0;
    while let Some(moved) = moving.next().await {
        moved.settle(cursor, report)?;
        done += 1;
        at(done, of);
    }
    report.full = full.get();
    Ok(())
}

/// The moves that leave the files `named` on both sides.
async fn plan(cursor: &Cursor, dir: &Path, there: &HashMap<String, Vec<Object>>, named: BTreeSet<String>) -> Vec<Move> {
    // Looked for now: a file attached since the round began is on disk before a map names it.
    let kept = dir.to_owned();
    let size = move |name: &str| fs::metadata(media::path(&kept, name)).ok().map(|meta| meta.len());
    let sizes: Vec<_> = unblock(move || named.into_iter().map(|name| (size(&name), name)).collect()).await;
    let refused = |object: &&Object| cursor.skipped.get(&object.handle).is_some_and(|skipped| skipped.checksum == object.checksum);
    let mut moves = Vec::new();
    for (size, name) in sizes {
        let copies: Vec<Object> = there.get(&name).into_iter().flatten().filter(|object| !refused(object)).cloned().collect();
        match (size, copies.is_empty()) {
            (None, false) => moves.push(Move::Bring(name, copies)),
            (Some(size), true) if size > MAX_FILE => log::warn!("a file of {size} bytes not sent: past the bound"),
            (Some(_), true) => moves.push(Move::Send(name)),
            _ => {}
        }
    }
    moves
}

/// `name` from the first of the store's `copies` that is its bytes; one that is not is refused for good.
async fn bring(cloud: &dyn Cloud, dir: &Path, name: String, copies: Vec<Object>) -> Moved {
    // An SVG is read whole to be told from other markup: an icon's bound keeps that small.
    let bound = if name.ends_with(".svg") { media::ICON_BYTES } else { MAX_FILE };
    let mut refused = Vec::new();
    for object in copies {
        if object.size > bound {
            refused.push((object, format!("{name} past its bound")));
            continue;
        }
        let body = match cloud.open(&object.handle).await {
            Ok(body) => body,
            Err(failure) if round_ending(&failure) => return Moved { refused, outcome: Err(failure) },
            Err(failure) => {
                return Moved { refused, outcome: Ok(Outcome::Failed(format!("a file of the store not opened: {failure}"))) };
            }
        };
        let (kept, file, most) = (dir.to_owned(), name.clone(), object.size);
        let (taken, broke) = unblock(move || {
            let mut remote = Remote { body, broke: false };
            let taken = media::take(&kept, &file, &mut remote, most);
            (taken, remote.broke)
        })
        .await;
        let outcome = match taken {
            Ok(()) => Ok(Outcome::Brought),
            Err(e) if broke => Err(Failure { detail: format!("{e:#}"), ..Failure::new(FailureKind::Offline) }),
            Err(e) if e.downcast_ref::<media::Unfit>().is_some() => {
                refused.push((object, format!("{e:#}")));
                continue;
            }
            Err(e) => Ok(Outcome::Failed(format!("a file of the store not kept: {e:#}"))),
        };
        return Moved { refused, outcome };
    }
    Moved { refused, outcome: Ok(Outcome::Skipped) }
}

/// Removes the store's files `unnamed` (no map names them) once rounds found them so for `GRACE_MS`. Only a round that
/// took every bundle and map in and wrote this PC's (`whole`) starts a file's time or removes one; any round ends the
/// time of a file named again.
pub(super) async fn sweep(
    cloud: &dyn Cloud,
    cursor: &mut Stored<Cursor>,
    unnamed: Vec<Object>,
    whole: bool,
    report: &mut Report,
) -> Result<(), Failure> {
    let now = storage::now();
    let first = |object: &Object| cursor.unnamed.get(&object.handle).copied().or(whole.then_some(now));
    let mut since: HashMap<String, u64> = unnamed.iter().filter_map(|object| Some((object.handle.clone(), first(object)?))).collect();
    let past = |object: &&Object| whole && since.get(&object.handle).is_some_and(|first| now.saturating_sub(*first) >= GRACE_MS);
    let due: Vec<&Object> = unnamed.iter().filter(past).collect();
    let mut ended = Ok(());
    for object in due {
        match cloud.delete(&object.handle).await {
            Ok(()) => {
                since.remove(&object.handle);
                report.stored.files = report.stored.files.saturating_sub(object.size);
            }
            Err(failure) if round_ending(&failure) => {
                ended = Err(failure);
                break;
            }
            Err(failure) => log::warn!("a file no map names not removed: {failure}"),
        }
    }
    if since != cursor.unnamed {
        cursor.get_mut().unnamed = since;
    }
    ended
}

/// `name` to the store, unless it said it has no room (`full`, then no more is sent this round).
async fn send(cloud: &dyn Cloud, dir: &Path, name: String, full: &Cell<bool>) -> Result<Outcome, Failure> {
    if full.get() {
        return Ok(Outcome::Skipped);
    }
    match cloud.upload(&format!("{PREFIX}{name}"), media::path(dir, &name)).await {
        Ok(object) => Ok(Outcome::Sent(object.size)),
        Err(failure) if round_ending(&failure) => Err(failure),
        Err(failure) if failure.kind == FailureKind::Full => {
            full.set(true);
            Ok(Outcome::Skipped)
        }
        Err(failure) => Ok(Outcome::Failed(format!("a file not sent: {failure}"))),
    }
}
