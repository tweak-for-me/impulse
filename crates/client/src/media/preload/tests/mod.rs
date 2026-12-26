mod regions;

use std::{fs, sync::mpsc};

use blocking::unblock;
use futures::{FutureExt, executor::block_on};
use model::{Downloads, Failure, Picture, Point, Region, Source, SourceId};

use super::*;
use crate::{
    Capabilities,
    map::state::tests::{map, pin},
    media::{
        Fetched, known_missing,
        limit::MAX_BYTES,
        panel, path, picture,
        tests::{asked, served},
    },
};

const SMALL: &str = "server://cdn/small";
const FULL: &str = "server://cdn/full";
const PICTURES: Include = Include { pictures: true, videos: false };
const BOTH: Include = Include { pictures: true, videos: true };

async fn everything(map: &Map, paths: Paths, limit: Option<u64>) -> Plan {
    Catalog::inspect(map, paths, limit).await.plan(Vec::new()).await
}

fn photos(preview: &str, full: &str) -> Map {
    let mut map = map();
    let mut place = pin("place");
    place.image = Some(Picture { preview: preview.into(), full: full.into() });
    map.pins.push(place);
    map
}

#[test]
fn ten_thousand_pins_share_previews_and_originals_but_videos_are_opt_in() {
    let (paths, registry, server) = served();
    let registry = Arc::new(registry);
    let mut map = map();
    for id in 0..10_000 {
        let mut place = pin(&id.to_string());
        place.image = Some(Picture { preview: SMALL.into(), full: FULL.into() });
        place.video = Some(FULL.into());
        map.pins.push(place);
    }
    let inspect = || block_on(everything(&map, paths.clone(), None));
    let plan = inspect();
    assert_eq!((plan.pictures(), plan.videos(), asked(&server)), (2, 1, 0));
    assert_eq!(plan.progress(PICTURES).available, MAX_BYTES);
    let mut steps = Vec::new();
    let result = block_on(plan.run(PICTURES, registry.clone(), Arc::default(), |p| {
        if p.done > steps.len() {
            steps.push((p.done, p.total));
        }
    }));
    assert_eq!(steps, [(1, 2), (2, 2)]);
    assert_eq!(result.bytes, (SMALL.len() + FULL.len()) as u64);
    assert!(!result.full && result.failed == 0 && !paths.videos().exists());
    assert_eq!(picture(&paths.pictures(), FULL, &registry).unwrap().unwrap(), FULL.as_bytes());
    assert!(matches!(panel::picture(&paths.pictures(), SMALL, &registry, 1024), Fetched::Ready(b) if b == SMALL.as_bytes()));
    let plan = inspect();
    assert_eq!((plan.progress(PICTURES).cached, plan.total(PICTURES), plan.total(BOTH), asked(&server)), (2, 0, 1, 2));
    let result = block_on(plan.run(BOTH, registry.clone(), Arc::default(), |_| {}));
    assert_eq!((result.total, result.bytes), (1, FULL.len() as u64));
    assert!(path(&paths.videos(), FULL, &registry).is_ok());
    let plan = inspect();
    assert_eq!((plan.progress(BOTH).cached, plan.total(BOTH), asked(&server)), (3, 0, 3));
    assert!(!paths.tiles().exists() && !paths.map_media().exists());
}

#[test]
fn a_restart_only_fetches_missing_files_and_rechecks_before_each_request() {
    let (paths, registry, server) = served();
    let registry = Arc::new(registry);
    let map = photos(SMALL, FULL);
    let tile = paths.tiles().join("terrain");
    disk::replace(&tile, b"kept").unwrap();
    let inspect = |limit| block_on(everything(&map, paths.clone(), Some(limit)));
    let plan = inspect(4 + SMALL.len() as u64);
    let result = block_on(plan.run(PICTURES, registry.clone(), Arc::default(), |_| {}));
    assert!(result.full);
    assert_eq!((result.done, result.total, asked(&server)), (1, 2, 1));
    assert_eq!(inspect(1).progress(PICTURES).available, 0);
    let plan = inspect(1024);
    assert_eq!((plan.total(BOTH), plan.progress(BOTH).cached), (1, 1));
    let result = block_on(plan.run(PICTURES, registry.clone(), Arc::default(), |_| {}));
    assert_eq!((result.bytes, asked(&server)), (FULL.len() as u64, 2));
    assert_eq!(fs::read(tile).unwrap(), b"kept");
    let new = "server://cdn/another";
    let plan = block_on(everything(&photos(new, new), paths.clone(), None));
    assert_eq!(plan.pictures(), 1);
    picture(&paths.pictures(), new, &registry).unwrap();
    let result = block_on(plan.run(PICTURES, registry, Arc::default(), |_| {}));
    assert_eq!((result.done, result.failed, result.bytes, asked(&server)), (1, 0, 0, 3));
}

#[test]
fn an_exhausted_budget_only_stops_at_a_file_still_missing() {
    let (paths, registry, server) = served();
    let registry = Arc::new(registry);
    let plan = block_on(everything(&photos(SMALL, FULL), paths.clone(), Some(SMALL.len() as u64)));
    let result = block_on(plan.run(PICTURES, registry.clone(), Arc::default(), |step| {
        if step.done == 1 {
            picture(&paths.pictures(), FULL, &registry).unwrap();
        }
    }));
    assert_eq!((result.done, result.total, result.full, asked(&server)), (2, 2, false, 2));
}

#[test]
fn simultaneous_batch_card_and_panel_reads_fetch_a_single_copy() {
    let (paths, registry, server) = served();
    let registry = Arc::new(registry);
    let plan = block_on(everything(&photos(SMALL, SMALL), paths.clone(), None));
    let start = std::sync::Barrier::new(3);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            assert_eq!(picture(&paths.pictures(), SMALL, &registry).unwrap().unwrap(), SMALL.as_bytes());
        });
        scope.spawn(|| {
            start.wait();
            assert!(matches!(panel::picture(&paths.pictures(), SMALL, &registry, 1024), Fetched::Ready(b) if b == SMALL.as_bytes()));
        });
        start.wait();
        let result = block_on(plan.run(PICTURES, registry.clone(), Arc::default(), |_| {}));
        assert_eq!((result.done, result.failed), (1, 0));
    });
    assert_eq!(asked(&server), 1);
}

#[test]
fn estimates_use_only_this_maps_positive_samples_per_kind_and_follow_the_video_choice() {
    let (paths, registry, server) = served();
    let mut map = photos(SMALL, FULL);
    map.pins[0].video = Some(SMALL.into());
    let mut second = pin("second");
    second.image = Some(Picture { preview: "server://cdn/p2".into(), full: "server://cdn/f2".into() });
    second.video = Some("server://cdn/v2".into());
    map.pins.push(second);
    let inspect = || block_on(everything(&map, paths.clone(), None));
    disk::replace(&file(&paths.pictures(), SMALL), &[1; 5]).unwrap();
    disk::replace(&file(&paths.pictures(), "other"), &[1; 1024]).unwrap();
    assert_eq!(inspect().progress(PICTURES).estimate, None);
    disk::replace(&file(&paths.pictures(), FULL), &[1; 30]).unwrap();
    assert_eq!(inspect().progress(PICTURES).estimate, Some(35));
    assert_eq!(inspect().progress(BOTH).estimate, None);
    disk::replace(&file(&paths.videos(), SMALL), &[1; 200]).unwrap();
    let plan = inspect();
    assert_eq!(plan.progress(BOTH).estimate, Some(235));
    assert_eq!(asked(&server), 0);
    let mut steps = Vec::new();
    let result = block_on(plan.run(BOTH, Arc::new(registry), Arc::default(), |step| steps.push(step)));
    let first = steps.iter().find(|step| step.done == 1).unwrap();
    assert_eq!(first.estimate, Some(first.bytes + 230));
    assert_eq!(result.estimate, Some(result.bytes));
    assert_eq!(result.available, MAX_BYTES - result.bytes);
}

#[test]
fn a_shared_picture_always_belongs_to_the_preview_phase() {
    let (paths, registry, _) = served();
    let mut map = photos(SMALL, FULL);
    let mut second = pin("second");
    second.image = Some(Picture { preview: FULL.into(), full: "server://cdn/other".into() });
    second.video = Some(SMALL.into());
    map.pins.push(second);
    let plan = block_on(everything(&map, paths.clone(), None));
    assert!(plan.groups[0].urls.iter().map(AsRef::as_ref).eq([SMALL, FULL]));
    assert!(plan.groups[1].urls.iter().map(AsRef::as_ref).eq(["server://cdn/other"]));
    let mut done = 0;
    let result = block_on(plan.run(BOTH, Arc::new(registry), Arc::default(), |step| {
        if step.done == done {
            return;
        }
        done = step.done;
        if step.done == 2 {
            assert!(!paths.videos().exists());
            assert!(!file(&paths.pictures(), "server://cdn/other").exists());
        }
        if step.done == 3 {
            assert!(file(&paths.pictures(), "server://cdn/other").exists());
            assert!(!paths.videos().exists());
        }
    }));
    assert_eq!(result.done, 4);
}

#[test]
fn the_eta_uses_remaining_bytes_and_requires_a_rate_and_room_to_finish() {
    let mut step = Progress { total: 2, estimate: Some(1001), bytes: 500, available: 501, ..Progress::default() };
    assert_eq!(step.seconds_left(), None);
    step.per_second = 100;
    assert_eq!(step.seconds_left(), Some(6));
    step.available = 500;
    assert_eq!(step.seconds_left(), None);
    step.estimate = None;
    assert_eq!(step.seconds_left(), None);
}

#[test]
fn a_background_refresh_only_invalidates_changed_media() {
    let first = photos(SMALL, FULL);
    let mut next = photos(SMALL, FULL);
    next.pins[0].name = "changed".into();
    assert!(same_media(&first, &next));
    next.pins[0].video = Some(FULL.into());
    assert!(!same_media(&first, &next));
    assert!(!same_media(&first, &photos(SMALL, SMALL)));
    let mut moved = photos(SMALL, FULL);
    moved.pins[0].at = Point { x: 0.25, y: 0.75 };
    assert!(!same_media(&first, &moved));
}

#[test]
fn an_oversize_file_is_not_published_and_only_a_real_absence_is_remembered() {
    let (paths, registry, server) = served();
    let registry = Arc::new(registry);
    let plan = block_on(everything(&photos(SMALL, FULL), paths.clone(), Some(1)));
    let mut last = None;
    let result = block_on(plan.run(PICTURES, registry.clone(), Arc::default(), |step| last = Some(step)));
    assert!(last.is_some_and(|p| p.finished() && p.full));
    assert!(result.full && result.done == 0 && result.bytes == 0 && asked(&server) == 1);
    assert!(!file(&paths.pictures(), SMALL).exists());
    let (gone, refused) = ("server://cdn/gone", "server://cdn/refused");
    let map = photos(gone, refused);
    let inspect = || block_on(everything(&map, paths.clone(), None));
    let result = block_on(inspect().run(PICTURES, registry, Arc::default(), |_| {}));
    assert_eq!((result.done, result.failed, result.bytes), (2, 2, 0));
    assert!(known_missing(&paths.pictures(), gone));
    let plan = inspect();
    let step = plan.progress(PICTURES);
    assert_eq!((step.cached, step.unavailable, plan.pictures()), (0, 1, 1));
    assert!(plan.groups[1].urls.iter().map(AsRef::as_ref).eq([refused]));
}

// Each of these tests holds both whole-body permits until it can observe both requests.
static HELD: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

type Request = (String, mpsc::Sender<()>);
struct Held(mpsc::Sender<Request>);

impl Source for Held {
    fn id(&self) -> SourceId {
        SourceId::new("server").unwrap()
    }
}

impl Downloads for Held {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let (release, wait) = mpsc::channel();
        self.0.send((url.to_owned(), release)).unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        Ok(vec![42; 10])
    }
}

fn held() -> (Arc<Registry>, mpsc::Receiver<Request>) {
    let (tx, requests) = mpsc::channel();
    let registry = Registry::default();
    registry.add(Capabilities { downloads: Some(Arc::new(Held(tx))), ..Capabilities::default() });
    (Arc::new(registry), requests)
}

fn three_previews() -> Map {
    let mut map = map();
    for url in [SMALL, FULL, "server://cdn/third"] {
        let mut place = pin(url);
        place.image = Some(Picture { preview: url.into(), full: url.into() });
        map.pins.push(place);
    }
    map
}

#[test]
fn raising_parallelism_wakes_a_stalled_queue_and_lowering_it_drains_active_requests() {
    let (paths, _, _) = served();
    let _exclusive = HELD.lock();
    let (registry, requests) = held();
    let plan = block_on(everything(&three_previews(), paths.clone(), None));
    let parallel = Arc::new(Parallelism::default());
    assert_eq!(parallel.get(), 6);
    parallel.set(0);
    assert_eq!(parallel.get(), 1);
    let wait = std::time::Duration::from_secs(5);
    let (done, saved) = mpsc::channel();
    let control = parallel.clone();
    let work = std::thread::spawn(move || {
        block_on(plan.run(PICTURES, registry, control, |p| {
            if p.done == 1 {
                done.send(()).unwrap();
            }
        }))
    });
    let (url, first) = requests.recv_timeout(wait).unwrap();
    assert_eq!(url, SMALL);
    parallel.set(u8::MAX);
    assert_eq!(parallel.get(), 16);
    let (url, second) = requests.recv_timeout(wait).unwrap();
    assert_eq!(url, FULL);
    parallel.set(1);
    first.send(()).unwrap();
    saved.recv_timeout(wait).unwrap();
    assert!(requests.try_recv().is_err());
    second.send(()).unwrap();
    let (url, third) = requests.recv_timeout(wait).unwrap();
    assert_eq!(url, "server://cdn/third");
    third.send(()).unwrap();
    let result = work.join().unwrap();
    assert_eq!((result.done, result.failed, result.bytes), (3, 0, 30));
}

#[test]
fn concurrent_writers_cannot_publish_against_the_same_free_bytes() {
    let (paths, _, _) = served();
    let _exclusive = HELD.lock();
    let (registry, requests) = held();
    let plan = block_on(everything(&three_previews(), paths.clone(), Some(15)));
    let work = std::thread::spawn(move || block_on(plan.run(PICTURES, registry, Arc::default(), |_| {})));
    let next = || requests.recv_timeout(std::time::Duration::from_secs(5)).unwrap().1;
    let (first, second) = (next(), next());
    first.send(()).unwrap();
    second.send(()).unwrap();
    // A slot can reopen before the second worker discovers the limit.
    for (_, release) in requests {
        release.send(()).unwrap();
    }
    let result = work.join().unwrap();
    assert!(result.full);
    assert_eq!((result.done, result.failed, result.bytes), (1, 0, 10));
    assert_eq!(fs::read_dir(paths.pictures()).unwrap().count(), 1);
}

#[test]
fn cancelling_in_flight_keeps_finished_files_and_never_starts_the_next_one() {
    let (paths, _, _) = served();
    let mut map = three_previews();
    map.pins[0].video = Some("server://cdn/clip".into());
    let _exclusive = HELD.lock();
    let (registry, requests) = held();
    let plan = block_on(everything(&map, paths.clone(), None));
    let mut work = Box::pin(plan.run(BOTH, registry, Arc::default(), |_| {}));
    let wait = std::time::Duration::from_secs(5);
    block_on(async {
        let started = unblock(move || {
            let next = || requests.recv_timeout(wait).unwrap().1;
            next().send(()).unwrap();
            let held = [next(), next()];
            (requests, held)
        });
        futures::select! {
            (requests, held) = started.fuse() => {
                drop(work);
                for release in held {
                    release.send(()).unwrap();
                }
                assert!(matches!(requests.recv_timeout(wait), Err(mpsc::RecvTimeoutError::Disconnected)));
            },
            _ = work.as_mut().fuse() => panic!("two requests should still be running"),
        }
    });
    assert_eq!(fs::read_dir(paths.pictures()).unwrap().count(), 1);
    let rest = block_on(everything(&map, paths.clone(), None));
    assert_eq!((rest.progress(BOTH).cached, rest.pictures(), rest.videos()), (1, 2, 1));
}
