//! Where games, trainers, maps and the account come from: a source, and what it can do, one trait each.

use std::{path::PathBuf, sync::Arc};

use futures::{
    FutureExt as _, StreamExt as _,
    future::{self, BoxFuture},
    stream::{self, BoxStream},
};

use crate::{AccountMap, Failure, FailureKind, Game, Locale, Map, MapOffer, Offer, Ref, SourceId, StoreId, Text, Trainer, TrainerVersion};

pub trait Source: Send + Sync {
    /// The source of every `Ref` it mints, and the domain of its texts.
    fn id(&self) -> SourceId;

    fn texts(&self) -> Files {
        Files::default()
    }

    /// Built in with the app: its messages are the app's own catalogs, under its id's prefix, not files of its own.
    fn bundled(&self) -> bool {
        false
    }

    /// What the user calls it, where sources are told apart.
    fn name(&self) -> Text {
        Text::Plain(self.id().as_str().to_owned())
    }
}

/// Catalogs: a language tag and its Fluent source each. Owned: a plugin's are read when it opens.
pub type Files = Arc<[(Arc<str>, Arc<str>)]>;

pub trait Accounts: Source {
    fn sign_in(&self) -> BoxStream<'static, SignIn>;

    /// Whether the user can sign in here with a login and a password.
    fn form(&self) -> Option<Form> {
        None
    }

    /// The form's sign-in; it ends as `sign_in` does. Dropping the stream ends it.
    fn log_in(&self, _login: String, _password: String) -> BoxStream<'static, SignIn> {
        stream::iter([SignIn::Failed(Failure::new(FailureKind::Unsupported))]).boxed()
    }
}

/// A source's sign-in form.
pub struct Form {
    /// Where an account is made, opened in the browser.
    pub sign_up: String,
    /// Where a forgotten password is reset.
    pub reset: String,
    /// The source's words under the form: other ways in, what an account needs.
    pub notes: Vec<Text>,
}

pub trait Games: Source {
    fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>>;
}

pub trait Trainers: Source {
    /// `build`: the installed one; `None` when unknown or not installed. `version`: a release the user chose from
    /// `versions` (a `TrainerVersion::id`), in place of the one that fits `build`.
    fn trainer(&self, offer: &Offer, build: Option<u32>, locale: &Locale, version: Option<&str>) -> BoxStream<'static, Snapshot<Trainer>>;

    /// The trainer's releases, newest first; none for a source that keeps no history.
    fn versions(&self, _offer: &Offer, _locale: &Locale) -> BoxFuture<'static, Result<Vec<TrainerVersion>, Failure>> {
        future::ready(Ok(Vec::new())).boxed()
    }
}

/// Trainers the user brings as files; `Trainers` gives their sheets.
pub trait Imports: Source {
    /// What a file picker offers for it.
    fn kind(&self) -> ImportKind;
    /// The trainers imported, then again after every change to them.
    fn imported(&self) -> BoxStream<'static, Vec<Imported>>;
    /// Read through the source before it is kept: a file it cannot run is refused.
    fn import(&self, path: PathBuf) -> BoxFuture<'static, Result<Imported, Failure>>;
    fn remove(&self, offer: &Ref) -> BoxFuture<'static, Result<(), Failure>>;
}

pub struct ImportKind {
    pub name: Text,
    /// Without the dot.
    pub extensions: Vec<String>,
}

#[derive(Clone)]
pub struct Imported {
    pub offer: Offer,
    /// The file's name as imported, without its extension.
    pub name: String,
}

pub trait Maps: Source {
    fn map(&self, offer: &MapOffer, locale: &Locale) -> BoxStream<'static, Snapshot<Map>>;

    /// Marks the copy of `map` stale, so the next `map` asks again. Nothing for a source whose copies follow their
    /// revision alone.
    fn refresh(&self, _map: &Ref) {}
}

/// The user's record of the source's maps, kept in their account there.
pub trait AccountMaps: Source {
    /// What the signed-in account keeps of `map`; asked each time.
    fn account_map(&self, map: &Ref) -> BoxFuture<'static, Result<AccountMap, Failure>>;
}

/// Discovery: the games a source has maps for, matched to the library by store id.
pub trait Titles: Source {
    fn titles(&self, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<Title>>>;
    fn offers(&self, title: &Ref, locale: &Locale) -> BoxStream<'static, Snapshot<Vec<MapOffer>>>;
}

/// A game as a discovering source names it.
#[derive(Clone, Debug, PartialEq)]
pub struct Title {
    pub id: Ref,
    pub name: String,
    pub stores: Vec<StoreId>,
}

/// The bytes behind URLs a source put in its data, under that source's network scope.
pub trait Downloads: Source {
    /// Blocking. `NotFound`: the server lacks it; `Refused`: never to be fetched; any other kind may pass.
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure>;
}

pub trait Folders: Source {
    fn folders(&self) -> BoxFuture<'static, Vec<Folder>>;
    /// Saves `path` when its status is `Ok`. Calls are ordered: an older one never saves over a newer.
    fn set_folder(&self, id: &Ref, path: PathBuf) -> BoxFuture<'static, Folder>;
}

pub trait Caches: Source {
    /// What it keeps on disk (sizes are read when asked).
    fn stores(&self) -> BoxFuture<'static, Vec<Store>>;
    /// Empties the store `id` names; the next use downloads it again.
    fn clear(&self, id: &Ref) -> BoxFuture<'static, ()>;
}

/// What a source needs on this PC beyond the app, and its download.
pub trait Setup: Source {
    /// What is on this PC now, without the network.
    fn parts(&self) -> BoxFuture<'static, Vec<Part>>;
    /// `parts` with `newer` set where the network has a newer one the source keeps itself.
    fn check(&self) -> BoxFuture<'static, Result<Vec<Part>, Failure>>;
    /// Downloads and installs the newest of `part`. Dropped before `Installing`, it stops and keeps nothing; from
    /// there it finishes on its own. A stream that ends without `Done` installed nothing.
    fn get(&self, part: &Ref) -> BoxStream<'static, Step>;
}

pub struct Part {
    pub id: Ref,
    pub name: Text,
    /// What it is for.
    pub about: Text,
    /// The version on this PC; `None`: missing, and what needs it does not work.
    pub found: Option<Text>,
    /// The version `get` would install over `found` (`check`'s).
    pub newer: Option<Text>,
    /// The maker's own way to it, offered beside `get` while it is missing.
    pub elsewhere: Option<Elsewhere>,
    /// Whether `get` installs it; else only `elsewhere` does.
    pub get: bool,
    /// Only some of the source's work needs it: missing, it is listed, never asked for.
    pub optional: bool,
}

/// A page where the user gets a part by hand.
pub struct Elsewhere {
    /// What to do there, in the source's words.
    pub text: Text,
    pub url: String,
}

pub enum Step {
    /// Bytes downloaded, of `total` once known.
    Progress {
        done: u64,
        total: Option<u64>,
    },
    Installing,
    Done(Result<(), Failure>),
}

/// Files a source keeps, of one kind.
pub struct Store {
    pub id: Ref,
    pub name: Text,
    pub hint: Text,
    pub bytes: u64,
    pub clear: Clear,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Clear {
    Now,
    /// Only while nothing uses it: at the next start. `asked` once it is due.
    NextStart {
        asked: bool,
    },
}

/// A snapshot stream yields `Cached` first, then `Fresh` only when the copy was missing or stale (a copy in another
/// locale is stale).
pub enum Snapshot<T> {
    /// The disk copy, if any.
    Cached(Option<T>),
    /// An `Err` keeps the cached value.
    Fresh(Result<T, Failure>),
}

pub enum SignIn {
    /// Cached first, then fresh.
    Account(Account),
    /// A new session superseded the cached account before the fresh one arrived.
    Cleared,
    /// Whether the source's own window asks the user to confirm a human check; the sign-in goes on after.
    Confirming(bool),
    /// No session: signed out, offline or the source cannot start; the failure says which.
    Failed(Failure),
}

pub struct Account {
    pub name: String,
}

/// A folder a source reads from, set in Settings.
pub struct Folder {
    pub id: Ref,
    pub label: Text,
    pub hint: Text,
    /// The saved choice, else the source's default.
    pub path: Option<PathBuf>,
    /// What `path` holds, or why it cannot be used.
    pub status: Result<Text, Failure>,
    /// Ready picks: a label and a path.
    pub choices: Vec<(String, PathBuf)>,
    /// The pick `path` lies in.
    pub selected: Option<PathBuf>,
}
