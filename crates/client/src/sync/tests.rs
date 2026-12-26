use std::{
    fs,
    io::Write,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use flate2::{Compression, write::GzEncoder};
use futures::{FutureExt, executor::block_on, future::BoxFuture};
use model::{Cloud, Failure, FailureKind, Object, Point, Ref};
use parking_lot::Mutex;
use sha2::{Digest, Sha256};

use super::*;
use crate::{
    map::state::{PinEdit, Saved, merge_files, tests::id},
    storage::{TempPaths, hex, temp_paths},
};

/// `lines` as a bundle's bytes.
fn packed(lines: &str) -> Vec<u8> {
    let mut packer = GzEncoder::new(Vec::new(), Compression::default());
    packer.write_all(lines.as_bytes()).unwrap();
    packer.finish().unwrap()
}

type Objects = Vec<(Object, Vec<u8>)>;

/// A store in memory: names repeat, as in the real one.
#[derive(Clone, Default)]
struct Fake {
    objects: Arc<Mutex<Objects>>,
    offline: Arc<Mutex<bool>>,
    /// No room for a file.
    full: Arc<Mutex<bool>>,
    puts: Arc<AtomicUsize>,
    opens: Arc<AtomicUsize>,
    made: Arc<AtomicUsize>,
}

impl Fake {
    fn answer<T: Send + 'static>(&self, work: impl FnOnce(&mut Objects) -> T) -> BoxFuture<'static, Result<T, Failure>> {
        let result = match *self.offline.lock() {
            true => Err(Failure::new(FailureKind::Offline)),
            false => Ok(work(&mut self.objects.lock())),
        };
        async move { result }.boxed()
    }
}

impl Cloud for Fake {
    fn list(&self) -> BoxFuture<'static, Result<Vec<Object>, Failure>> {
        self.answer(|objects| objects.iter().map(|(object, _)| object.clone()).collect())
    }

    fn put(&self, name: &str, bytes: Vec<u8>, replace: Option<&str>) -> BoxFuture<'static, Result<Object, Failure>> {
        self.puts.fetch_add(1, Ordering::Relaxed);
        let (name, replace) = (name.to_owned(), replace.map(str::to_owned));
        let made = self.made.fetch_add(1, Ordering::Relaxed) + 1;
        self.answer(move |objects| {
            let checksum = hex(&Sha256::digest(&bytes));
            let handle = replace.unwrap_or_else(|| format!("h{made}"));
            let at = objects.iter().position(|(kept, _)| kept.handle == handle);
            // A replacement keeps its name.
            let name = at.map_or(name, |at| objects[at].0.name.clone());
            let object = Object { handle, name, size: bytes.len() as u64, checksum };
            match at {
                Some(at) => objects[at] = (object.clone(), bytes),
                None => objects.push((object.clone(), bytes)),
            }
            object
        })
    }

    fn delete(&self, handle: &str) -> BoxFuture<'static, Result<(), Failure>> {
        let handle = handle.to_owned();
        self.answer(move |objects| objects.retain(|(object, _)| object.handle != handle))
    }

    fn quota(&self) -> BoxFuture<'static, Result<Option<u64>, Failure>> {
        self.answer(|_| None)
    }

    fn upload(&self, name: &str, from: std::path::PathBuf) -> BoxFuture<'static, Result<Object, Failure>> {
        match fs::read(from) {
            _ if *self.full.lock() => async { Err(Failure::new(FailureKind::Full)) }.boxed(),
            Ok(bytes) => self.put(name, bytes, None),
            Err(_) => async { Err(Failure::new(FailureKind::NotFound)) }.boxed(),
        }
    }

    fn open(&self, handle: &str) -> BoxFuture<'static, Result<Box<dyn std::io::Read + Send>, Failure>> {
        self.opens.fetch_add(1, Ordering::Relaxed);
        let handle = handle.to_owned();
        let found = self.answer(move |objects| objects.iter().find(|(object, _)| object.handle == handle).map(|(_, bytes)| bytes.clone()));
        async move {
            let bytes = found.await?.ok_or_else(|| Failure::new(FailureKind::NotFound))?;
            Ok(Box::new(std::io::Cursor::new(bytes)) as Box<dyn std::io::Read + Send>)
        }
        .boxed()
    }
}

/// A PC: its own data folder and cursor.
struct Pc {
    paths: TempPaths,
    cursor: Stored<Cursor>,
    /// What the store held when the last round ended.
    stored: Held,
    /// The steps the last round reported.
    steps: Vec<Step>,
    /// Its pictures and clips go too.
    media: bool,
    /// Its hotkeys go too.
    keys: Option<crate::bindings::Store>,
}

impl Pc {
    fn new() -> Self {
        let paths = temp_paths();
        let cursor = Cursor::open(&paths, "me");
        Self { paths, cursor, stored: Held::default(), steps: Vec::new(), media: false, keys: None }
    }

    /// A round over the maps this PC has, merged into its files; the cursor saved after, as the app does.
    fn round(&mut self, cloud: &Fake) -> Result<Report, Failure> {
        let paths = self.paths.clone();
        let local: Vec<Ref> = crate::map::state::known(&paths).unwrap().into_iter().map(|known| known.id).collect();
        let (mut steps, media) = (Vec::new(), self.media.then(|| paths.map_media()));
        let keys = self.keys.as_mut().map(|store| {
            async |documents: Vec<Vec<u8>>| {
                store.merge(&documents)?;
                Ok(store.document())
            }
        });
        let report = block_on(cycle(
            cloud,
            &mut self.cursor,
            &local,
            media,
            keys,
            |step| steps.push(step),
            async |id, documents| merge_files(&paths, &id, &documents),
        ));
        self.cursor.flush();
        let mut report = report?;
        // The sizes are the store's business: the reports are compared without them.
        self.stored = std::mem::take(&mut report.stored);
        self.steps = steps;
        Ok(report)
    }

    fn state(&self, map: &Ref) -> Saved {
        Saved::load(&self.paths, map, &crate::map::state::tests::map())
    }

    fn bytes(&self, map: &Ref) -> Vec<u8> {
        self.state(map).replica(map).bytes()
    }
}

#[test]
fn two_pcs_that_take_rounds_end_with_the_same_map_whoever_made_what() {
    let (cloud, m) = (Fake::default(), id("m"));
    let (mut a, mut b) = (Pc::new(), Pc::new());
    let mut saved = a.state(&m);
    saved.toggle_found("p");
    let spring = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
    saved.flush();

    assert_eq!(a.round(&cloud).unwrap(), Report { pushed: 1, ..Report::default() });
    let held: u64 = block_on(cloud.list()).unwrap().iter().map(|object| object.size).sum();
    assert!(a.stored.maps > 0 && a.stored.maps == held, "the round says how much the store holds");
    assert_eq!(a.steps, [Step::Maps { done: 0, of: 1 }, Step::Writing]);
    // B has nothing of the map: it learns it from the store.
    assert_eq!(b.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, ..Report::default() });
    assert!(b.state(&m).found("p") && b.state(&m).my_pins().any(|pin| pin.name == "Spring"));

    let mut saved = b.state(&m);
    saved.toggle_found("q");
    sleep_a_little();
    saved.edit_pin(&spring, PinEdit::Name("Spring 2".to_owned()));
    saved.flush();
    b.round(&cloud).unwrap();
    a.round(&cloud).unwrap();
    assert_eq!(a.bytes(&m), b.bytes(&m));
    assert!(a.state(&m).found("q") && a.state(&m).my_pins().any(|pin| pin.name == "Spring 2"));

    // A wrote after taking B in: B reads that once, and has nothing to add. Then nothing is read or written again.
    assert_eq!(b.round(&cloud).unwrap(), Report { merged: 1, ..Report::default() });
    let puts = cloud.puts.load(Ordering::Relaxed);
    assert_eq!(a.round(&cloud).unwrap(), Report::default());
    assert_eq!(b.round(&cloud).unwrap(), Report::default());
    assert_eq!(cloud.puts.load(Ordering::Relaxed), puts);
}

#[test]
fn a_delete_travels_and_a_store_out_of_reach_ends_the_round_leaving_the_state() {
    let (cloud, m) = (Fake::default(), id("m"));
    let (mut a, mut b) = (Pc::new(), Pc::new());
    let mut saved = a.state(&m);
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
    saved.flush();
    a.round(&cloud).unwrap();
    b.round(&cloud).unwrap();
    assert_eq!(b.state(&m).my_pins().count(), 1);

    sleep_a_little();
    let mut saved = a.state(&m);
    saved.delete_pin(&pin);
    saved.flush();
    *cloud.offline.lock() = true;
    assert_eq!(a.round(&cloud).unwrap_err().kind, FailureKind::Offline);
    *cloud.offline.lock() = false;
    a.round(&cloud).unwrap();
    b.round(&cloud).unwrap();
    assert_eq!(b.state(&m).my_pins().count(), 0);
    assert_eq!(a.bytes(&m), b.bytes(&m));
}

#[test]
fn a_document_of_a_newer_format_is_left_and_a_lost_cursor_only_costs_a_round() {
    let (cloud, m) = (Fake::default(), id("m"));
    let (mut a, mut b) = (Pc::new(), Pc::new());
    let mut saved = a.state(&m);
    saved.toggle_found("p");
    saved.flush();
    a.round(&cloud).unwrap();
    // Another PC, of a newer build, wrote a bundle this one cannot read.
    let newer = packed(&format!("{{\"v\":1}}\n{{\"v\":2,\"map\":\"{m}\"}}"));
    let name = bundle::KIND.name("0123abcd");
    block_on(cloud.put(&name, newer.clone(), None)).unwrap();
    assert_eq!(a.round(&cloud).unwrap().newer, 1);
    assert!(cloud.objects.lock().iter().any(|(object, bytes)| object.name == name && *bytes == newer));

    // Read once: the same bytes are not fetched again by a build that still cannot read them.
    let opens = cloud.opens.load(Ordering::Relaxed);
    assert_eq!(a.round(&cloud).unwrap().newer, 1);
    assert_eq!(cloud.opens.load(Ordering::Relaxed), opens);

    b.round(&cloud).unwrap();
    assert!(b.state(&m).found("p"));
    // A's cursor is gone: it is a new PC to the store, and its old document is just another PC's.
    fs::remove_file(a.paths.sync()).unwrap();
    a.cursor = Cursor::open(&a.paths, "me");
    a.round(&cloud).unwrap();
    assert_eq!(a.bytes(&m), b.bytes(&m));
    assert!(a.state(&m).found("p"));
}

#[test]
fn a_pins_picture_travels_before_its_document_and_a_bad_copy_is_neither_kept_nor_fetched_again() {
    let (cloud, m) = (Fake::default(), id("m"));
    let (mut a, mut b, mut off) = (Pc::new(), Pc::new(), Pc::new());
    (a.media, b.media) = (true, true);
    let shot = b"\xFF\xD8\xFF a shot";
    let name = crate::map::media::keep(&a.paths.map_media(), shot).unwrap();
    let mut saved = a.state(&m);
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
    saved.edit_pin(&pin, PinEdit::AddMedia(name.clone()));
    saved.flush();

    assert_eq!(a.round(&cloud).unwrap(), Report { pushed: 1, sent: 1, ..Report::default() });
    let moving = |done| Step::Files { done, of: 1 };
    assert_eq!(a.steps, [Step::Maps { done: 0, of: 1 }, moving(0), moving(1), Step::Writing]);
    let names: Vec<_> = cloud.objects.lock().iter().map(|(object, _)| object.name.clone()).collect();
    assert!(names[0] == format!("f-{name}") && names[1].starts_with("maps-"), "the file first: {names:?}");
    assert_eq!(a.stored.files, shot.len() as u64);

    assert_eq!(b.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, fetched: 1, ..Report::default() });
    assert_eq!(fs::read(b.paths.map_media().join(&name)).unwrap(), shot);
    assert_eq!(b.round(&cloud).unwrap(), Report::default(), "nothing moves twice");
    // Pictures off: the pin comes, its file does not.
    assert_eq!(off.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, ..Report::default() });
    assert!(off.state(&m).my_pins().next().is_some() && !off.paths.map_media().join(&name).exists());

    // The store's copy is not the bytes of its name: refused once, never kept, and sent again by a PC that has them.
    cloud.objects.lock().iter_mut().find(|(object, _)| object.name.starts_with("f-")).unwrap().1 = b"\xFF\xD8\xFF other".to_vec();
    let mut c = Pc::new();
    c.media = true;
    assert_eq!(c.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, damaged: 1, ..Report::default() });
    assert!(!c.paths.map_media().join(&name).exists());
    let opens = cloud.opens.load(Ordering::Relaxed);
    c.round(&cloud).unwrap();
    assert_eq!(cloud.opens.load(Ordering::Relaxed), opens, "not fetched again");
    a.round(&cloud).unwrap();
    assert_eq!(c.round(&cloud).unwrap().fetched, 0, "A's store holds a good copy only once A sends one");
    crate::map::media::keep(&c.paths.map_media(), shot).unwrap();
    assert_eq!(c.round(&cloud).unwrap().sent, 1);
    let mut d = Pc::new();
    d.media = true;
    assert_eq!(d.round(&cloud).unwrap().fetched, 1, "the good copy is the one brought");
}

#[test]
fn a_store_with_no_room_for_a_file_still_takes_the_documents() {
    let (cloud, m) = (Fake::default(), id("m"));
    let mut a = Pc::new();
    a.media = true;
    let mut saved = a.state(&m);
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
    for shot in [&b"\xFF\xD8\xFF a shot"[..], b"\xFF\xD8\xFF another"] {
        saved.edit_pin(&pin, PinEdit::AddMedia(crate::map::media::keep(&a.paths.map_media(), shot).unwrap()));
    }
    saved.flush();
    *cloud.full.lock() = true;
    assert_eq!(a.round(&cloud).unwrap(), Report { pushed: 1, full: true, ..Report::default() });
    let names: Vec<_> = cloud.objects.lock().iter().map(|(object, _)| object.name.clone()).collect();
    assert!(names.len() == 1 && names[0].starts_with("maps-"), "{names:?}");
    *cloud.full.lock() = false;
    assert_eq!(a.round(&cloud).unwrap(), Report { sent: 2, ..Report::default() }, "the files go once there is room");
}

#[test]
fn a_file_no_map_names_leaves_the_store_a_day_after_a_round_found_it_so() {
    let (cloud, m) = (Fake::default(), id("m"));
    let (mut a, mut b) = (Pc::new(), Pc::new());
    (a.media, b.media) = (true, true);
    let name = crate::map::media::keep(&a.paths.map_media(), b"\xFF\xD8\xFF a shot").unwrap();
    let mut saved = a.state(&m);
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
    saved.edit_pin(&pin, PinEdit::AddMedia(name.clone()));
    saved.flush();
    a.round(&cloud).unwrap();
    b.round(&cloud).unwrap();
    let file = format!("f-{name}");
    let held = || cloud.objects.lock().iter().any(|(object, _)| object.name == file);
    assert!(held() && a.cursor.unnamed.is_empty(), "a file a pin holds stays");

    sleep_a_little();
    let mut saved = a.state(&m);
    saved.delete_pin(&pin);
    saved.flush();
    a.round(&cloud).unwrap();
    assert!(held() && a.cursor.unnamed.len() == 1, "kept for a day: another PC's map may name it soon");
    let backdate = |pc: &mut Pc| pc.cursor.get_mut().unnamed.values_mut().for_each(|since| *since -= files::GRACE_MS);
    backdate(&mut a);
    // A bundle this build cannot read may name it.
    let newer = block_on(cloud.put(&bundle::KIND.name("0123abcd"), packed(r#"{"v":2}"#), None)).unwrap();
    a.round(&cloud).unwrap();
    assert!(held());
    block_on(cloud.delete(&newer.handle)).unwrap();
    a.round(&cloud).unwrap();
    assert!(!held() && a.cursor.unnamed.is_empty() && a.stored.files == 0);
    assert_eq!(b.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, ..Report::default() });
    assert_eq!(b.state(&m).my_pins().count(), 0);
}

#[test]
fn a_damaged_map_in_a_bundle_leaves_the_others_taken() {
    let (cloud, m) = (Fake::default(), id("m"));
    let mut a = Pc::new();
    let mut saved = Pc::new().state(&m);
    saved.toggle_found("p");
    let good = String::from_utf8(saved.replica(&m).bytes()).unwrap();
    block_on(cloud.put(&bundle::KIND.name("0123abcd"), packed(&format!("{{\"v\":1}}\n{{\"v\":1}}\n{good}")), None)).unwrap();
    assert_eq!(a.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, damaged: 1, ..Report::default() });
    assert!(a.state(&m).found("p"));
    assert_eq!(a.round(&cloud).unwrap().damaged, 1, "read again: what its damaged map names is unknown");
    block_on(cloud.put(&bundle::KIND.name("4567abcd"), b"not gzip".to_vec(), None)).unwrap();
    assert_eq!(a.round(&cloud).unwrap().damaged, 2);
}

fn sleep_a_little() {
    std::thread::sleep(std::time::Duration::from_millis(3));
}

#[test]
fn a_bundle_past_the_bound_is_damaged_and_not_fetched() {
    let (cloud, mut a) = (Fake::default(), Pc::new());
    block_on(cloud.put(&bundle::KIND.name("0123abcd"), vec![0; bundle::MAX_BUNDLE as usize + 1], None)).unwrap();
    assert_eq!(a.round(&cloud).unwrap().damaged, 1);
    assert_eq!(cloud.opens.load(Ordering::Relaxed), 0);
}

#[test]
fn names_say_the_pc_and_nothing_else_is_ours() {
    let name = bundle::KIND.name("0123abcd");
    assert!(bundle::KIND.is_name(&name));
    let others = ["maps-x.jsonl.gz", "notes.json", "m-0123.0123abcd.json", &name.replace(".gz", ".bak")];
    assert!(!others.iter().any(|name| bundle::KIND.is_name(name)));
}

#[test]
fn a_newer_build_s_bundle_of_this_pc_is_not_written_over_and_a_repeated_one_is_merged_first() {
    let (cloud, m) = (Fake::default(), id("m"));
    let mut a = Pc::new();
    let mut saved = a.state(&m);
    saved.toggle_found("p");
    saved.flush();
    let own = bundle::KIND.name(&a.cursor.device);
    // This PC's own bundle, of a newer format (this build is older than the one that wrote it).
    block_on(cloud.put(&own, packed(r#"{"v":2}"#), None)).unwrap();
    let mut saved = a.state(&m);
    saved.toggle_found("q");
    saved.flush();
    assert_eq!(a.round(&cloud).unwrap(), Report { newer: 1, ..Report::default() });
    assert_eq!(cloud.puts.load(Ordering::Relaxed), 1, "only the test's own write");

    // A bundle of this PC written twice: what the second holds is merged before one stays.
    let (cloud, mut b) = (Fake::default(), Pc::new());
    let mut saved = b.state(&m);
    saved.toggle_found("p");
    saved.flush();
    b.round(&cloud).unwrap();
    let own = bundle::KIND.name(&b.cursor.device);
    let other = Pc::new();
    let mut saved = other.state(&m);
    saved.toggle_found("z");
    saved.flush();
    let (_, extra) = bundle::pack(&[other.state(&m).replica(&m).bytes()], None).unwrap().unwrap();
    block_on(cloud.put(&own, extra, None)).unwrap();
    saved = b.state(&m);
    saved.toggle_found("r");
    saved.flush();
    b.round(&cloud).unwrap();
    let copies = || cloud.objects.lock().iter().filter(|(object, _)| object.name == own).count();
    assert_eq!(copies(), 1);
    assert!(b.state(&m).found("z") && b.state(&m).found("r") && b.state(&m).found("p"));

    // The same bytes twice, as a write retried after its answer was lost: the repeat goes though nothing changed.
    let copy = cloud.objects.lock().iter().find(|(object, _)| object.name == own).unwrap().1.clone();
    block_on(cloud.put(&own, copy, None)).unwrap();
    let puts = cloud.puts.load(Ordering::Relaxed);
    assert_eq!(b.round(&cloud).unwrap(), Report { merged: 1, ..Report::default() });
    assert_eq!((copies(), cloud.puts.load(Ordering::Relaxed)), (1, puts));
}

#[test]
fn maps_past_what_a_reader_takes_are_not_packed() {
    assert!(bundle::pack(&[vec![b'x'; bundle::MAX_BUNDLE as usize]], None).is_err());
}

#[test]
fn hotkeys_go_with_a_round_and_are_written_only_when_they_change() {
    use crate::bindings::{Choice, Global, Store, Target};
    let cloud = Fake::default();
    let (mut a, mut b) = (Pc::new(), Pc::new());
    a.keys = Some(Store::load(&a.paths));
    b.keys = Some(Store::load(&b.paths));
    a.keys.as_mut().unwrap().choose(&Target::Global(Global::Minimap), Choice::Unbound);
    a.round(&cloud).unwrap();
    let puts = cloud.puts.load(Ordering::Relaxed);
    a.round(&cloud).unwrap();
    assert_eq!(cloud.puts.load(Ordering::Relaxed), puts, "unchanged, not written again");
    b.round(&cloud).unwrap();
    assert_eq!(b.keys.as_ref().unwrap().global(Global::Minimap), None);

    // A body of this format that is no document counts as damage.
    let stranger = keys::KIND.name(&"ab".repeat(super::cursor::DEVICE_BYTES));
    block_on(cloud.put(&stranger, br#"{"v":1}"#.to_vec(), None)).unwrap();
    assert_eq!(b.round(&cloud).unwrap().damaged, 1);

    // A newer build's own document is left as it is.
    let own = keys::KIND.name(&a.cursor.device);
    let newer = br#"{"v":99}"#.to_vec();
    block_on(cloud.put(&own, newer.clone(), None)).unwrap();
    a.keys.as_mut().unwrap().choose(&Target::Global(Global::Minimap), Choice::Default);
    let report = a.round(&cloud).unwrap();
    assert!(report.newer > 0);
    let stored = cloud.objects.lock().iter().filter(|(object, _)| object.name == own).map(|(_, bytes)| bytes.clone()).collect::<Vec<_>>();
    assert!(stored.contains(&newer), "never written over");
}
