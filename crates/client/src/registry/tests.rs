use std::path::PathBuf;

use futures::{FutureExt, executor::block_on};
use model::{
    AccountMaps, Caches, Clear, Downloads, Folder, Folders, Games, ImportKind, ImportStep, Imported, Imports, Maps, Source, Store, Text,
};
use parking_lot::Mutex;

use super::*;

/// Answers with its own name; a map stream it was asked for stays open until the test sends on it.
struct Fake {
    id: SourceId,
    log: Mutex<Vec<String>>,
    open: Mutex<Vec<mpsc::UnboundedSender<Snapshot<Map>>>>,
}

impl Fake {
    fn new(name: &str) -> Arc<Self> {
        Arc::new(Self { id: SourceId::new(name).unwrap(), log: Mutex::default(), open: Mutex::default() })
    }

    fn folder(&self, path: Option<PathBuf>) -> Folder {
        let (label, hint, status) = (Text::Plain(String::new()), Text::Plain(String::new()), Ok(Text::Plain(self.id.as_str().to_owned())));
        Folder {
            id: Ref::new(&self.id, "f"),
            part: Ref::new(&self.id, "p"),
            name: None,
            label,
            hint,
            path,
            status,
            choices: Vec::new(),
            selected: None,
        }
    }

    fn logged(&self) -> Vec<String> {
        self.log.lock().clone()
    }
}

impl Source for Fake {
    fn id(&self) -> SourceId {
        self.id.clone()
    }
}

impl Games for Fake {
    fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>> {
        stream::empty().boxed()
    }
}

impl Maps for Fake {
    // "open" stays open; any other map answers with an error naming who answered.
    fn map(&self, offer: &MapOffer, _: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        if offer.id.id() == "open" {
            let (tx, rx) = mpsc::unbounded();
            self.open.lock().push(tx);
            return rx.boxed();
        }
        stream::iter([Snapshot::Fresh(Err(anyhow::anyhow!("{} has {}", self.id.as_str(), offer.id).into()))]).boxed()
    }

    fn refresh(&self, map: &Ref) {
        self.log.lock().push(format!("refresh {map}"));
    }
}

impl Downloads for Fake {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        Ok(format!("{} got {url}", self.id.as_str()).into_bytes())
    }
}

impl Folders for Fake {
    fn folders(&self) -> BoxFuture<'static, Vec<Folder>> {
        future::ready(vec![self.folder(None)]).boxed()
    }

    fn set_folder(&self, _: &Ref, path: PathBuf) -> BoxFuture<'static, Folder> {
        future::ready(self.folder(Some(path))).boxed()
    }
}

impl Caches for Fake {
    fn stores(&self) -> BoxFuture<'static, Vec<Store>> {
        let (name, hint) = (Text::Plain(String::new()), Text::Plain(String::new()));
        let store = Store { id: Ref::new(&self.id, "s"), name, hint, bytes: 1, clear: Clear::Now };
        future::ready(vec![store]).boxed()
    }

    fn clear(&self, id: &Ref) -> BoxFuture<'static, ()> {
        self.log.lock().push(format!("clear {id}"));
        future::ready(()).boxed()
    }
}

/// One trainer named after the source, which a stream keeps listing.
impl Imports for Fake {
    fn kind(&self) -> ImportKind {
        ImportKind {
            name: Text::Plain(String::new()),
            extensions: vec![self.id.as_str().to_owned()],
            engine: model::EngineId::new("e").unwrap(),
            about: None,
            off: None,
        }
    }

    fn imported(&self) -> BoxStream<'static, Vec<Imported>> {
        stream::once(future::ready(vec![self.trainer(self.id.as_str())])).chain(stream::pending()).boxed()
    }

    fn import(&self, path: PathBuf) -> BoxStream<'static, ImportStep<Imported>> {
        stream::iter([ImportStep::Done(Ok(self.trainer(&path.to_string_lossy())))]).boxed()
    }

    fn import_bytes(&self, name: String, bytes: Vec<u8>) -> BoxStream<'static, ImportStep<Imported>> {
        assert_eq!(bytes, b"<CheatTable/>");
        stream::iter([ImportStep::Done(Ok(self.trainer(&name)))]).boxed()
    }

    fn delete(&self, offer: &Offer) -> BoxFuture<'static, Result<(), Failure>> {
        self.log.lock().push(format!("delete {}", offer.id));
        let result = if offer.id.id() == "stale" { Err(Failure::new(FailureKind::Refused)) } else { Ok(()) };
        future::ready(result).boxed()
    }
}

#[test]
fn add_keeps_the_clicked_file_and_never_downloads_for_a_replaced_intake() {
    use model::discovery::{Confirmed, Entry, Finder, Page, Site, Target};
    struct Files(Mutex<Vec<Ref>>);
    impl Finder for Files {
        fn current(&self) -> bool {
            true
        }
        fn sites(&self) -> &[Site] {
            &[]
        }
        fn search(&self, _: &Ref, _: Locale, _: &str, _: Option<&Entry>, _: Option<&str>) -> BoxFuture<'static, Result<Page, Failure>> {
            panic!("no second search on Add")
        }
        fn download(&self, file: Confirmed) -> BoxFuture<'static, Result<Vec<u8>, Failure>> {
            self.0.lock().push(file.entry().id.clone());
            future::ready(Ok(b"<CheatTable/>".to_vec())).boxed()
        }
    }
    let (registry, source, _) = registry();
    let finder = Arc::new(Files(Mutex::default()));
    let id = Ref::parse("plugin-demo:assets/one.ct").unwrap();
    let mut file = Entry {
        id: id.clone(),
        site: Ref::parse("plugin-demo:local").unwrap(),
        name: "Display name".into(),
        host: "Demo".into(),
        target: Target::Asset("assets/one.ct".into()),
        table: true,
        author: None,
        version: None,
        date: None,
        game: None,
        games: None,
        size: None,
    };
    let mut add = registry.add_table(&source.id, finder.clone(), &file);
    file.target = Target::Asset("assets/two.ct".into());
    assert!(matches!(block_on(add.next()), Some(ImportStep::Done(Ok(t))) if t.name == "one.ct"));
    let mut stale = registry.add_table(&source.id, finder.clone(), &file);
    registry.remove(&source.id);
    registry.add(every(&source));
    assert!(block_on(stale.next()).is_none());
    assert_eq!(&*finder.0.lock(), &[id]);
}

#[test]
fn deleting_many_keeps_the_running_and_replaced_tables_in_their_groups() {
    use crate::{
        library::{DeleteEnd, GameId, Holds, Selections, TableAction},
        storage::temp_paths,
    };
    let (registry, source, _) = registry();
    let paths = temp_paths();
    let mut selections = Selections::load(&paths);
    let holds = Holds::default();
    let game = GameId::parse("game").unwrap();
    let tables = ["one", "running", "stale", "two"].map(|name| {
        let mut table = source.trainer(name);
        table.offer.id = Ref::new(&source.id, name);
        table
    });
    let engine = &tables[0].offer.engine;
    let group = selections.new_group("Game", Some(&game), engine, &tables).unwrap();
    selections.change_tables(TableAction::Use(game.clone()), &tables.each_ref(), &holds).unwrap();
    let offers = tables.each_ref().map(|table| table.offer.clone());
    let _hold = holds.hold(GameId::parse("other").unwrap(), engine.clone(), offers[1].id.clone());
    let ends = block_on(selections.delete_tables(&registry, &offers, &holds));
    assert!(matches!(&ends[..], [(_, DeleteEnd::Deleted), (_, DeleteEnd::Running), (_, DeleteEnd::Failed(_)), (_, DeleteEnd::Deleted)]));
    assert_eq!(source.logged(), ["delete a:one", "delete a:stale", "delete a:two"]);
    let mut saved = Selections::load(&paths);
    assert_eq!(offers.each_ref().map(|o| saved.groups().of(&o.id)), [None, Some(group), Some(group), None]);
    saved.ungroup(group).unwrap();
    assert_eq!(saved.ungrouped(&game, engine, &tables), [offers[1].id.clone(), offers[2].id.clone()]);
}

impl model::Accounts for Fake {
    fn sign_in(&self) -> BoxStream<'static, SignIn> {
        stream::iter([SignIn::Cleared]).boxed()
    }
}

impl AccountMaps for Fake {
    fn account_map(&self, map: &Ref) -> BoxFuture<'static, Result<AccountMap, Failure>> {
        self.log.lock().push(format!("account_map {map}"));
        future::ready(Err(Failure::new(FailureKind::Unsupported))).boxed()
    }
}

impl Fake {
    fn trainer(&self, name: &str) -> Imported {
        let offer = Offer {
            id: Ref::new(&self.id, "t"),
            engine: model::EngineId::new("e").unwrap(),
            cheats: 0,
            builds: None,
            revision: None,
            retired: false,
        };
        Imported {
            offer,
            name: name.to_owned(),
            file: None,
            filename: String::new(),
            asset: None,
            duplicate: false,
            imported: None,
            code: None,
        }
    }
}

fn every(fake: &Arc<Fake>) -> Capabilities {
    Capabilities {
        maps: Some(fake.clone()),
        downloads: Some(fake.clone()),
        folders: Some(fake.clone()),
        caches: Some(fake.clone()),
        imports: Some(fake.clone()),
        ..Capabilities::default()
    }
}

fn registry() -> (Registry, Arc<Fake>, Arc<Fake>) {
    let (a, b) = (Fake::new("a"), Fake::new("b"));
    let registry = Registry::default();
    registry.add(every(&a));
    registry.add(every(&b));
    (registry, a, b)
}

fn ask(registry: &Registry, id: &str) -> BoxStream<'static, Snapshot<Map>> {
    let offer = MapOffer { id: Ref::parse(id).unwrap(), name: String::new(), thumbnail: None, revision: None };
    registry.map(&offer, &Locale::new("en"))
}

fn answer(registry: &Registry, id: &str) -> String {
    match block_on(ask(registry, id).next()) {
        Some(Snapshot::Fresh(Err(e))) => e.detail,
        _ => panic!("one fresh error"),
    }
}

#[test]
fn a_ref_reaches_its_own_source_and_an_unknown_one_fails() {
    let (registry, a, b) = registry();
    assert_eq!(answer(&registry, "b:x"), "b has b:x");
    assert_eq!(answer(&registry, "a:x"), "a has a:x");
    assert_eq!(answer(&registry, "c:x"), "no source for c:x");
    block_on(registry.clear(&Ref::parse("b:s").unwrap()));
    block_on(registry.clear(&Ref::parse("app:pictures").unwrap()));
    registry.refresh(&Ref::parse("b:m").unwrap());
    assert!(a.logged().is_empty());
    assert_eq!(b.logged(), ["clear b:s", "refresh b:m"]);
    let set = block_on(registry.set_folder(&Ref::parse("b:f").unwrap(), "x".into()).unwrap());
    assert!(matches!(set.status, Ok(Text::Plain(name)) if name == "b"));
    assert!(registry.set_folder(&Ref::parse("c:f").unwrap(), "x".into()).is_none());
}

#[test]
fn a_download_goes_to_the_source_its_url_names() {
    let (registry, ..) = registry();
    assert_eq!(registry.download("b://tiles.io/1.png").unwrap(), b"b got b://tiles.io/1.png");
    for unrouted in ["c://tiles.io/1.png", "https://tiles.io/1.png", "no scheme"] {
        assert_eq!(registry.download(unrouted).unwrap_err().kind, FailureKind::Unsupported, "{unrouted}");
    }
    let leaked = registry.download("c://tiles.io/1.png?token=secret#frag").unwrap_err();
    assert!(!leaked.detail.contains("secret"), "{}", leaked.detail);
}

#[test]
fn imports_list_every_source_and_go_to_the_one_named() {
    let (registry, ..) = registry();
    let first: Vec<Imported> = block_on(registry.imported().next()).unwrap();
    let mut names: Vec<&str> = first.iter().map(|imported| imported.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["a", "b"], "once every source answered");
    assert_eq!(block_on(Registry::default().imported().collect::<Vec<_>>()).len(), 1, "none imports: one empty list");
    let kinds: Vec<Vec<String>> = registry.import_kinds().into_iter().map(|(_, kind)| kind.extensions).collect();
    assert_eq!(kinds, [["a"], ["b"]]);

    let done = |source: &str, path: &str| match block_on(
        registry.import(&SourceId::new(source).unwrap(), PathBuf::from(path)).collect::<Vec<_>>(),
    )
    .pop()
    {
        Some(ImportStep::Done(done)) => done,
        _ => panic!("no end"),
    };
    let imported = done("b", "file").ok().unwrap();
    assert_eq!((imported.offer.id.to_string(), imported.name), ("b:t".into(), "file".into()));
    assert_eq!(done("c", "").err().map(|e| e.kind), Some(FailureKind::Unsupported));
}

#[test]
fn folders_and_caches_list_every_source() {
    let (registry, ..) = registry();
    let folders: Vec<_> = block_on(registry.folders()).iter().map(|folder| folder.id.to_string()).collect();
    assert_eq!(folders, ["a:f", "b:f"]);
    let stores: Vec<_> = block_on(registry.stores()).iter().map(|store| store.id.to_string()).collect();
    assert_eq!(stores, ["a:s", "b:s"]);
    assert!(matches!(block_on(Registry::default().sign_in().next()), Some(SignIn::Failed(_))));
}

fn with_account(fake: &Arc<Fake>) -> Capabilities {
    Capabilities { accounts: Some(fake.clone()), ..every(fake) }
}

#[test]
fn an_account_source_waits_for_its_own_consent_and_an_accountless_one_for_none() {
    let (a, b) = (Fake::new("a"), Fake::new("b"));
    let registry = Registry::default();
    registry.add(with_account(&a));
    registry.add(every(&b));
    let (mut map, mut sign_in) = (ask(&registry, "a:x"), registry.sign_in());
    assert!(matches!(ask(&registry, "b:x").next().now_or_never(), Some(Some(Snapshot::Fresh(Err(_))))), "no account, no wait");
    registry.consent(&b.id);
    assert!(map.next().now_or_never().is_none() && sign_in.next().now_or_never().is_none(), "nothing before its consent");
    registry.consent(&a.id);
    assert!(matches!(block_on(map.next()), Some(Snapshot::Fresh(Err(_)))), "asked before, answered once agreed");
    assert!(matches!(block_on(sign_in.next()), Some(SignIn::Cleared)));
}

#[test]
fn a_wait_for_consent_ends_with_its_registration_and_consent_outlives_it() {
    let a = Fake::new("a");
    let registry = Registry::default();
    registry.add(with_account(&a));
    let mut waiting = ask(&registry, "a:x");
    registry.remove(&a.id);
    assert!(block_on(waiting.next()).is_none(), "removed while waiting: ends, never asks the old one");
    registry.consent(&a.id);
    registry.add(with_account(&a));
    assert!(matches!(ask(&registry, "a:x").next().now_or_never(), Some(Some(Snapshot::Fresh(Err(_))))), "agreed before it came back");
}

#[test]
fn a_removed_source_ends_its_streams_lets_nothing_late_through_and_answers_again_once_added() {
    let (registry, a, _) = registry();
    let changes = registry.changes();
    let mut open = ask(&registry, "a:open");
    registry.remove(&a.id);
    a.open.lock()[0].unbounded_send(Snapshot::Cached(None)).unwrap();
    assert!(open.next().now_or_never().is_some_and(|item| item.is_none()), "the late copy is dropped and the stream ends");
    assert_eq!(answer(&registry, "a:x"), "no source for a:x");
    assert_eq!(registry.texts().len(), 1);
    registry.add(every(&a));
    assert_eq!(answer(&registry, "a:x"), "a has a:x");
    let mut again = ask(&registry, "a:open");
    a.open.lock()[1].unbounded_send(Snapshot::Cached(None)).unwrap();
    assert!(matches!(block_on(again.next()), Some(Snapshot::Cached(None))), "the new registration answers");
    registry.add(every(&a));
    assert!(again.next().now_or_never().is_some_and(|item| item.is_none()), "added again: the older registration's streams end");
    drop(registry);
    let changes: Vec<_> = block_on(changes.collect());
    let told = |added| Change { source: a.id.clone(), added, plays: false };
    let (added, removed) = (told(true), told(false));
    assert_eq!(changes, [removed.clone(), added.clone(), removed, added]);
}

#[test]
fn a_source_plays_only_with_games_trainers_or_accounts_and_each_change_says_so_of_its_own_registration() {
    let (registry, a, b) = registry();
    let changes = registry.changes();
    registry.add(Capabilities { games: Some(a.clone()), ..Capabilities::default() });
    assert!(registry.plays(&a.id));
    assert!(!registry.plays(&b.id));
    assert!(!registry.plays(&SourceId::new("c").unwrap()));
    registry.remove(&a.id);
    drop(registry);
    let told: Vec<_> = block_on(changes.collect::<Vec<_>>()).into_iter().map(|change| (change.added, change.plays)).collect();
    // The fixture's `a` had none of them: replaced, it says so; the new one gone says it played.
    assert_eq!(told, [(false, false), (true, true), (false, true)]);
}

#[test]
#[should_panic(expected = "a capability of another source")]
fn a_capability_of_another_source_is_refused() {
    let (a, b) = (Fake::new("a"), Fake::new("b"));
    Registry::default().add(Capabilities { maps: Some(a), caches: Some(b), ..Capabilities::default() });
}

#[test]
fn the_releases_of_a_trainer_nobody_serves_fail_as_unsupported() {
    let offer = Offer {
        id: Ref::parse("c:x").unwrap(),
        engine: model::EngineId::new("e").unwrap(),
        cheats: 1,
        builds: None,
        revision: None,
        retired: false,
    };
    let failure = block_on(registry().0.versions(&offer, &Locale::new("en"))).unwrap_err();
    assert_eq!((failure.kind, failure.detail.as_str()), (FailureKind::Unsupported, "no source for c:x"));
}

#[test]
fn an_account_map_asked_before_consent_is_never_asked_of_a_removed_registration() {
    let a = Fake::new("a");
    let registry = Registry::default();
    registry.add(Capabilities { account_maps: Some(a.clone()), ..with_account(&a) });
    let mut asked = registry.account_map(&Ref::parse("a:m").unwrap());
    assert!((&mut asked).now_or_never().is_none(), "no consent yet");
    registry.remove(&a.id);
    let again = Fake::new("a");
    registry.add(Capabilities { account_maps: Some(again.clone()), ..with_account(&again) });
    registry.consent(&a.id);
    assert!(block_on(asked).is_err(), "the registration ended before consent");
    assert!(a.logged().is_empty() && again.logged().is_empty(), "no source was asked");
}

#[test]
fn an_accountless_source_removed_before_its_ask_is_first_polled_is_never_asked() {
    let a = Fake::new("a");
    let registry = Registry::default();
    registry.add(Capabilities { account_maps: Some(a.clone()), ..every(&a) });
    let asked = registry.account_map(&Ref::parse("a:m").unwrap());
    registry.remove(&a.id);
    assert!(block_on(asked).is_err());
    assert!(a.logged().is_empty(), "the removed registration was not asked");
}

#[test]
fn a_batch_accepts_more_files_and_ends_each_even_after_the_source_goes() {
    let (registry, a, _) = registry();
    let (send, mut steps) = registry.import_many(&a.id);
    send.unbounded_send("first".into()).unwrap();
    let Some((0, ImportStep::Done(Ok(table)))) = block_on(steps.next()) else { panic!() };
    assert_eq!(table.name, "first");
    send.unbounded_send("second".into()).unwrap();
    send.unbounded_send("third".into()).unwrap();
    drop(send);
    registry.remove(&a.id);
    for index in 1..=2 {
        assert!(matches!(block_on(steps.next()), Some((i, ImportStep::Done(Err(_)))) if i == index));
    }
    assert!(block_on(steps.next()).is_none());
}
