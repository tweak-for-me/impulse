use std::io::Cursor;

use client::map::state::Saved;
use futures::executor::block_on;
use image::{ImageFormat, RgbaImage};
use model::Point;

use super::*;

fn map() -> Rc<Map> {
    Rc::new(Map {
        tile_sets: Vec::new(),
        background: 0,
        categories: Vec::new(),
        pins: Vec::new(),
        regions: Vec::new(),
        labels: Vec::new(),
        frame: None,
        teleport: false,
        unfinished: false,
    })
}

fn offer() -> model::MapOffer {
    model::MapOffer { id: model::Ref::parse("test:bay").unwrap(), name: "Bay".into(), revision: None, thumbnail: None }
}

fn content(map: &Rc<Map>, saved: &Saved) -> Content {
    Content::new(map.clone(), Rc::new(saved.clone()), Rc::default())
}

fn make(id: u32, content: Content, previous: Option<Rc<Scene>>) -> Published {
    let (_, registration) = AbortHandle::new_pair();
    block_on(Published::prepare(id, content, offer(), false, previous, registration, |_| String::new())).unwrap()
}

impl Published {
    pub(in crate::remote) fn for_screen(saved: Saved) -> Self {
        let mut source = map();
        for id in ["day", "night"] {
            Rc::get_mut(&mut source).unwrap().tile_sets.push(model::TileSet {
                id: id.into(),
                name: model::Text::Plain(id.into()),
                tiles: model::Tiles { template: String::new(), flipped: false, size: 256, min_zoom: 0, max_zoom: 0, bounds: None },
            });
        }
        make(1, content(&source, &saved), None)
    }
}

#[test]
fn found_reuses_the_scene_but_a_pin_edit_replaces_it_and_a_new_copy_resets_the_base() {
    let mut feed = Sharing::default();
    let base = map();
    let mut saved = Saved::default();
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Camp".into(), None);
    let first = make(1, content(&base, &saved), None);
    let scene = first.scene.clone();
    let progress = first.found.clone();
    let ready =
        |base, scene, progress, found: &str| Some(MapStatus::Ready { base, scene, progress, found: found.into(), notes: 0, files: 0 });
    let failed = || MapStatus::Failed { why: "Unavailable".into() };
    assert_eq!(feed.install(Some(first), 1, failed), ready(1, 1, 1, "AA=="));
    saved.toggle_found_mine(&pin);
    let marked = make(2, content(&base, &saved), Some(scene.clone()));
    assert_ne!(progress, marked.found);
    assert!(Arc::ptr_eq(&scene.bytes, &marked.scene.bytes));
    assert_eq!(feed.install(Some(marked), 2, failed), ready(1, 1, 2, "AQ=="));
    saved.delete_pin(&pin);
    assert_eq!(feed.install(Some(make(3, content(&base, &saved), None)), 3, failed), ready(1, 3, 3, ""));
    assert_eq!(feed.install(Some(make(4, content(&map(), &saved), None)), 4, failed), ready(4, 4, 4, ""));
    assert_eq!(feed.install(None, 5, failed), Some(failed()));
    assert!(feed.current.is_none());
}

#[test]
fn superseded_progress_is_neither_announced_nor_served_under_an_older_revision() {
    let base = map();
    let mut saved = Saved::default();
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Camp".into(), None);
    let first = make(1, content(&base, &saved), None);
    let scene = first.scene.clone();
    saved.toggle_found_mine(&pin);
    let mut feed = Sharing { stale: true, ..Sharing::default() };
    let failed = || panic!("the scene is usable");
    assert_eq!(feed.install(Some(first), 1, failed), None);
    assert!(Rc::ptr_eq(&scene, &feed.current.as_ref().unwrap().scene));
    assert_eq!(feed.progress, None, "a candidate is not listed");
    feed.stale = false;
    let marked = make(2, content(&base, &saved), Some(scene.clone()));
    let published = marked.found.clone();
    assert_eq!(
        feed.install(Some(marked), 2, failed),
        Some(MapStatus::Ready { base: 1, scene: 1, progress: 2, found: published.clone(), notes: 0, files: 0 })
    );
    saved.toggle_found_mine(&pin);
    let undone = make(3, content(&base, &saved), Some(scene));
    assert_ne!(undone.found, published);
    feed.stale = true;
    assert_eq!(feed.install(Some(undone), 3, failed), None);
    assert_eq!(published, feed.current.unwrap().found);
}

#[test]
fn a_note_keeps_the_scene_and_found_revision_but_refreshes_the_card() {
    let base = map();
    let mut saved = Saved::default();
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Camp".into(), None);
    let first = make(1, content(&base, &saved), None);
    let bytes = first.scene.bytes.clone();
    let mut feed = Sharing::default();
    feed.install(Some(first), 1, || panic!());
    saved.edit_pin(&pin, client::map::state::PinEdit::Description("South".into()));
    feed.pending_notes.push(pin.clone());
    feed.refresh_notes(&content(&base, &saved), false).unwrap();
    assert!(matches!(feed.ready(), Some(MapStatus::Ready { scene: 1, progress: 1, notes: 1, .. })));
    let published = feed.current.unwrap();
    assert!(Arc::ptr_eq(&bytes, &published.scene.bytes));
    let index = &published.scene.index;
    let card = index.card(&published.content, 0).unwrap()();
    assert!(serde_json::to_string(&card).unwrap().contains("South"));
    saved.toggle_found_mine(&pin);
    assert_eq!(block_on(index.progress(&content(&base, &saved))).as_deref(), Some("AQ=="));
}

#[test]
fn notes_during_a_found_pass_reuse_the_scene_and_publish_only_the_matched_revision() {
    use client::map::state::PinEdit;
    let base = map();
    let mut saved = Saved::default();
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Camp".into(), None);
    let mut feed = Sharing::default();
    let first = make(1, content(&base, &saved), None);
    let bytes = first.scene.bytes.clone();
    let prior = first.scene.clone();
    feed.install(Some(first), 1, || panic!());
    saved.toggle_found_mine(&pin);
    let counting = make(2, content(&base, &saved), Some(prior));
    saved.edit_pin(&pin, PinEdit::Description("West".into()));
    feed.pending_notes.push(pin);
    feed.stale = true;
    assert!(feed.install(Some(counting), 2, || panic!()).is_none());
    let recount = std::mem::take(&mut feed.stale);
    feed.refresh_notes(&content(&base, &saved), recount).unwrap();
    assert!(feed.ready().is_none());
    let scene = feed.current.as_ref().unwrap().scene.clone();
    let updated = make(3, content(&base, &saved), Some(scene));
    assert!(Arc::ptr_eq(&bytes, &updated.scene.bytes));
    assert_eq!(updated.found, "AQ==");
    let status = feed.install(Some(updated), 3, || panic!());
    assert!(matches!(status, Some(MapStatus::Ready { scene: 1, progress: 3, notes: 1, .. })));
}

#[test]
fn an_outdated_projection_can_be_canceled_between_batches() {
    use futures::FutureExt;
    let mut saved = Saved::default();
    for _ in 0..2500 {
        saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Camp".into(), None);
    }
    let (cancel, registration) = AbortHandle::new_pair();
    let content = content(&map(), &saved);
    let mut building = Box::pin(Published::prepare(1, content, offer(), false, None, registration, |_| String::new()));
    assert!(building.as_mut().now_or_never().is_none());
    cancel.abort();
    assert!(block_on(building).is_none());
}

#[test]
fn oversized_and_non_raster_tiles_are_rejected_before_delivery() {
    let png = |width| {
        let mut bytes = Cursor::new(Vec::new());
        RgbaImage::new(width, 1).write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    };
    assert!(media::panel::raster(&png(4096)).is_some());
    assert!(media::panel::raster(&png(8192)).is_none());
    assert!(media::panel::raster(b"<svg/>").is_none());
    assert!(media::panel::raster(&png(1)[..8]).is_none());
}
