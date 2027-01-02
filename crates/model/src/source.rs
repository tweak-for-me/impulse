//! Where games, trainers, maps and the account come from: a source, and what it can do, one trait each.

use std::{path::PathBuf, sync::Arc};

use futures::{
    FutureExt as _, StreamExt as _,
    channel::mpsc::{self, UnboundedSender},
    future::{self, BoxFuture},
    stream::{self, BoxStream},
};

use crate::{
    AccountMap, EngineId, Failure, FailureKind, Game, Locale, Map, MapOffer, Offer, Ref, SourceId, StoreId, Text, Trainer, TrainerVersion,
};

macro_rules! capabilities {
    ($($field:ident: $capability:ident),+ $(,)?) => {
        /// One source's capabilities, registered and removed together.
        #[derive(Default)]
        pub struct Capabilities {
            $(pub $field: Option<Arc<dyn $capability>>,)+
        }

        impl Capabilities {
            /// Registration checks that every capability belongs to the same source.
            pub fn sources(&self) -> impl Iterator<Item = &dyn Source> {
                [$(self.$field.as_deref().map(|source| source as &dyn Source)),+].into_iter().flatten()
            }
        }
    };
}

capabilities! {
    accounts: Accounts,
    games: Games,
    trainers: Trainers,
    maps: Maps,
    account_maps: AccountMaps,
    titles: Titles,
    downloads: Downloads,
    folders: Folders,
    caches: Caches,
    setup: Setup,
    imports: Imports,
}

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

    /// Takes the session of the source's own app on this PC (`Form::app`), after a sign-out too; it ends as `sign_in` does.
    fn adopt(&self) -> BoxStream<'static, SignIn> {
        stream::iter([SignIn::Failed(Failure::new(FailureKind::Unsupported))]).boxed()
    }

    /// Forgets the session here, at the next start too, until the user signs in; the service is not told.
    fn sign_out(&self) -> BoxFuture<'static, Result<(), Failure>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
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
    /// The source's own app was here: its session may be taken (`Accounts::adopt`).
    pub app: bool,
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
    /// Read through the source before it is kept: a file it cannot run is refused. Its stages as they pass, then how it
    /// ended.
    fn import(&self, path: PathBuf) -> BoxStream<'static, ImportStep<Imported>>;
    /// As `import`, from confirmed bytes. `name` is a display label, never a path.
    fn import_bytes(&self, _name: String, _bytes: Vec<u8>) -> BoxStream<'static, ImportStep<Imported>> {
        stream::iter([ImportStep::Done(Err(Failure::new(FailureKind::Unsupported)))]).boxed()
    }
    /// A plugin's own choice, not an addition to the user's files. Still untrusted.
    fn import_asset(&self, _asset: &crate::discovery::Entry, _bytes: Vec<u8>) -> BoxStream<'static, ImportStep<Imported>> {
        stream::iter([ImportStep::Done(Err(Failure::new(FailureKind::Unsupported)))]).boxed()
    }
    /// `path` read as `import` reads it, to take `id`'s place: nothing changes until `replace` commits it.
    fn check(&self, _id: &Ref, _path: PathBuf) -> BoxStream<'static, ImportStep<Draft>> {
        stream::iter([ImportStep::Done(Err(Failure::new(FailureKind::Unsupported)))]).boxed()
    }
    /// `draft`'s file takes its import's place, under the same id; refused when the import changed since the check.
    fn replace(&self, _draft: Draft) -> BoxFuture<'static, Result<Imported, Failure>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
    /// A display name, never a path. A rename leaves the file and its trust alone.
    fn rename(&self, _id: &Ref, _name: String) -> BoxFuture<'static, Result<(), Failure>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
    /// Removes the import and its managed copy only if the file revision matches `offer`.
    fn delete(&self, _offer: &Offer) -> BoxFuture<'static, Result<(), Failure>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
    /// In offer order. A source with a shared index can commit and publish the accepted deletes once.
    fn delete_many(&self, offers: &[Offer]) -> BoxFuture<'static, Vec<Result<(), Failure>>> {
        let deletes: Vec<_> = offers.iter().map(|offer| self.delete(offer)).collect();
        stream::iter(deletes).buffered(1).collect().boxed()
    }
    /// The user's answer to `id`'s code (`Imported::code`) as of `revision`, the offer's they saw: refused once the
    /// import changed. The offer's revision changes with it.
    fn trust(&self, _id: &Ref, _revision: &str, _trusted: bool) -> BoxFuture<'static, Result<(), Failure>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
}

#[derive(Clone)]
pub struct ImportKind {
    pub name: Text,
    /// Without the dot.
    pub extensions: Vec<String>,
    /// What runs its imports.
    pub engine: EngineId,
    /// What an import is, in a line, where a game has none.
    pub about: Option<Text>,
    /// What turning a mod off restores, and what it does not.
    pub off: Option<Text>,
}

impl ImportKind {
    /// Limit for `Imports::import_bytes`, not files picked on disk.
    pub const MAX_BYTES: usize = 16 << 20;

    /// A single display name, with an optional matching extension removed.
    pub fn byte_name<'a>(&self, name: &'a str) -> Option<&'a str> {
        if name.len() > 255 || name.contains(['/', '\\', ':']) || name.chars().any(char::is_control) {
            return None;
        }
        let name = name.trim();
        let name = match name.rsplit_once('.') {
            Some((stem, ext)) if self.extensions.iter().any(|known| known.eq_ignore_ascii_case(ext)) => stem.trim_end(),
            _ => name,
        };
        name.chars().any(|c| c != '.' && !c.is_whitespace()).then_some(name)
    }
}

#[derive(Clone)]
pub struct Imported {
    pub offer: Offer,
    /// The user's name, initially the file stem.
    pub name: String,
    /// The original leaf name, also for downloads without a local path.
    pub filename: String,
    /// A plugin's private choice. Add or a local import makes a user copy of the same revision.
    pub asset: Option<Ref>,
    /// Only true on an import receipt for an already registered revision.
    pub duplicate: bool,
    /// Where the file was imported from; `None` for a new import from bytes.
    pub file: Option<PathBuf>,
    /// When, in Unix seconds.
    pub imported: Option<u64>,
    /// What of it would run its own code on this PC, as last read; `None`: nothing.
    pub code: Option<Code>,
}

/// Cheats that run a trainer's own code on this PC: listed, never set, until the user trusts that file.
#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    /// Their names, in the sheet's order.
    pub cheats: Vec<String>,
    pub trust: Trust,
    /// What the code can do, in the source's words.
    pub about: Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    Unasked,
    Trusted,
    KeptOff,
}

/// How an import or a check goes: the source's stages in its own words, then how it ended.
pub enum ImportStep<T> {
    Stage(ImportStage),
    Done(Result<T, Failure>),
}

pub struct ImportStage {
    pub name: Text,
    pub detail: Option<Text>,
    /// Bytes done of a total, while it copies.
    pub bytes: Option<(u64, u64)>,
}

/// A file checked to take an import's place (`Imports::check`), not kept yet.
#[derive(Clone)]
pub struct Draft {
    pub id: Ref,
    /// What the source commits; no one else reads it.
    pub token: String,
    /// The cheats that set something, by id and name: the import's now, then the file's.
    pub before: Vec<(String, String)>,
    pub after: Vec<(String, String)>,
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
    /// What is on this PC now, without the network; what the network has is as the last `check` found it.
    fn parts(&self) -> BoxFuture<'static, Vec<Part>>;
    /// Asks the network which versions there are: `parts` tells of them from then on.
    fn check(&self) -> BoxFuture<'static, Result<(), Failure>>;
    /// Puts `version` of `part` to use (a `Version::label`; `None`: the newest), downloaded and installed first when it
    /// is not here. Dropped before `Installing`, it stops and keeps nothing; from there it finishes on its own. A
    /// stream that ends without `Done` changed nothing.
    fn get(&self, part: &Ref, version: Option<&str>) -> BoxStream<'static, Step>;

    /// Deletes a `removable` version of `part`.
    fn remove(&self, _part: &Ref, _version: &str) -> BoxFuture<'static, Result<(), Failure>> {
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
}

pub struct Part {
    pub id: Ref,
    pub name: Text,
    /// What it is for.
    pub about: Text,
    /// The version on this PC; `None`: missing, and what needs it does not work.
    pub found: Option<Text>,
    /// The newest one, when it is not here: `get` would put it to use over `found`.
    pub newer: Option<Text>,
    /// Those the user may use, newest first; none where there is no choice.
    pub versions: Vec<Version>,
    /// The maker's own way to it, offered beside `get` while it is missing.
    pub elsewhere: Option<Elsewhere>,
    /// Whether `get` installs it; else only `elsewhere` does.
    pub get: bool,
    /// Only some of the source's work needs it: missing, it is listed, never asked for.
    pub optional: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    /// As `Part::found` says it.
    pub label: String,
    /// On this PC; else `get` downloads it.
    pub here: bool,
    pub used: bool,
    pub removable: bool,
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

/// A stream of what `body` sends, in order, ending with it; polling the stream runs the body (a `Setup::get`'s worker).
pub fn channel<T, F>(body: impl FnOnce(UnboundedSender<T>) -> F) -> BoxStream<'static, T>
where
    T: Send + 'static,
    F: Future<Output = ()> + Send + 'static,
{
    let (tx, rx) = mpsc::unbounded();
    stream::select(rx.map(Some), stream::once(body(tx)).map(|()| None)).filter_map(future::ready).boxed()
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
    /// The user signed out here: only they sign in again.
    Out,
    /// No session: signed out, offline or the source cannot start; the failure says which.
    Failed(Failure),
}

pub struct Account {
    pub name: String,
}

/// A folder a source reads from, set in Settings.
pub struct Folder {
    pub id: Ref,
    /// The part of `Setup` read from it.
    pub part: Ref,
    pub label: Text,
    pub hint: Text,
    /// The saved choice, else the source's default.
    pub path: Option<PathBuf>,
    /// What its field says in place of `path`: a folder of the app's own.
    pub name: Option<Text>,
    /// What `path` holds, or why it cannot be used.
    pub status: Result<Text, Failure>,
    /// Ready picks: a label and a path.
    pub choices: Vec<(Text, PathBuf)>,
    /// The pick `path` lies in.
    pub selected: Option<PathBuf>,
}
