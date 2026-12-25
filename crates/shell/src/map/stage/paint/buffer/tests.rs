use client::{
    map::state::{Layers, PinEdit},
    storage::Paths,
};
use image::{Frame as ImageFrame, RgbaImage};
use model::{Category, Group, Level};

use super::*;
use crate::map::stage::pins::pin;

fn image() -> Arc<RenderImage> {
    Arc::new(RenderImage::new([ImageFrame::new(RgbaImage::new(26, 38))]))
}

fn fixture(count: usize) -> (Map, Board) {
    let groups = (0..2).map(|i| Group { id: i.to_string(), name: String::new(), icon: None }).collect();
    let map = Map {
        categories: vec![Category { id: "a".into(), name: String::new(), color: 0, shown: true, groups }],
        pins: (0..count)
            .map(|i| {
                let mut p = pin(0.5, 0.5);
                p.id = i.to_string();
                p
            })
            .collect(),
        tile_sets: vec![],
        background: 0,
        regions: vec![],
        labels: vec![],
        frame: None,
        teleport: false,
        unfinished: false,
    };
    let mut board = Board::new(Paths::new(""), Default::default());
    board.layers = Rc::new(Layers::new(&map, &board.saved));
    (map, board)
}

fn refresh(batch: &mut Batch, map: &Map, board: &Board) {
    let listing = board.listing(map);
    let pins = pins::markers(&map.pins, |i| listing.shows(i), |i| board.saved.found(&map.pins[i].id), Grouping::Apart);
    batch.refresh(Some(&pins), Some(&listing.marks()));
}

fn snapshot(map: &Map, board: &Board) -> Batch {
    let mut batch = Batch::new(map, &board.marks(map), board, 1.).unwrap();
    refresh(&mut batch, map, board);
    batch
}

#[test]
fn movement_keeps_the_stream_and_resolves_only_newly_visible_styles() {
    let (mut map, mut board) = fixture(5000);
    map.pins[0].at.y = 0.9;
    map.pins[0].level = Some(Level::Above);
    map.pins[1].at.y = 0.49;
    map.pins[1].group.1 = 1;
    Rc::make_mut(&mut board.saved).toggle_found("2");
    let area = (600., 400.);
    let mut batch = snapshot(&map, &board);
    let stream = batch.buffer.instances().as_ptr();
    assert_eq!(batch.buffer.instances().len(), 5000);
    assert_eq!(batch.styles.len(), 3);
    let mut built = 0;
    for step in 0..20 {
        let camera = Camera::new(Point { x: 0.5, y: 0.5 }, 2000. + step as f64, step as f64 * 0.1);
        assert!(batch.fill(camera, area, 1., |_| {
            built += 1;
            Some((image(), false))
        }));
        assert_eq!(batch.band(camera, area), 0..4999);
    }
    assert_eq!(built, 2);
    let camera = Camera::new(map.pins[0].at, 2000., 0.4);
    assert!(batch.fill(camera, area, 1., |_| Some((image(), true))));
    assert_eq!(batch.band(camera, area), 4999..5000);
    assert_eq!(batch.pending.len(), 1);
    assert!(batch.fill(camera, area, 1., |_| unreachable!()));
    batch.pending[0].waiting = false;
    let ready = image();
    assert!(batch.fill(camera, area, 1., |_| Some((ready.clone(), false))));
    assert!(batch.pending.is_empty());
    assert_eq!(batch.buffer.images()[2].as_ref().unwrap().id, ready.id);
    assert_eq!(batch.buffer.instances().as_ptr(), stream);
}

#[test]
fn offscreen_styles_wait_and_a_bad_icon_leaves_only_its_own_cell_empty() {
    let (mut map, mut board) = fixture(256);
    map.pins[0].at.x = 0.9;
    map.pins[0].level = Some(Level::Below);
    Rc::make_mut(&mut board.saved).toggle_found("2");
    let mut batch = snapshot(&map, &board);
    let area = (600., 400.);
    let mut camera = Camera::new(Point { x: 0.5, y: 0.1 }, 2000., 0.);
    assert!(batch.fill(camera, area, 1., |_| unreachable!()));
    camera.center.y = 0.5;
    assert!(batch.fill(camera, area, 1., |(style, _)| {
        assert!(style.level.is_none());
        style.found.then(|| (image(), false))
    }));
    assert_eq!(batch.pending.len(), 1);
    assert_eq!(batch.pending[0].id, 0);
    assert!(batch.buffer.images()[1].is_none());
    assert!(batch.buffer.images()[2].is_some());
}

#[test]
fn filters_only_change_visibility_even_for_initially_hidden_pins() {
    let (mut map, mut board) = fixture(5000);
    map.pins[32].name = "Camp".into();
    map.pins[32].level = Some(Level::Above);
    board.search("camp");
    let mut batch = snapshot(&map, &board);
    let held = batch.buffer.instances().as_ptr();
    assert_eq!(batch.buffer.visibility_words().len(), 157);
    assert_eq!((0..5000).filter(|&i| batch.buffer.is_visible(i)).count(), 1);
    assert!(batch.buffer.is_visible(32));
    let camera = Camera::new(Point { x: 0.5, y: 0.5 }, 2000., 0.);
    assert!(batch.fill(camera, (600., 400.), 1., |(style, _)| {
        assert_eq!(style.level, Some(Level::Above));
        Some((image(), false))
    }));
    assert!(batch.pending.is_empty());
    assert_eq!(batch.inactive.len(), 1);
    assert!(batch.fill(camera, (600., 400.), 1., |_| unreachable!()));
    board.search("");
    refresh(&mut batch, &map, &board);
    assert!((0..5000).all(|i| batch.buffer.is_visible(i)));
    Rc::make_mut(&mut board.saved).toggle_found("32");
    refresh(&mut batch, &map, &board);
    assert!(!batch.buffer.is_visible(32));
    assert!(batch.buffer.is_visible(31));
    assert_eq!(batch.buffer.instances().as_ptr(), held);
}

#[test]
fn personal_edits_mask_old_copies_until_the_next_snapshot() {
    let (map, mut board) = fixture(256);
    let saved = Rc::make_mut(&mut board.saved);
    let ids: Vec<_> = (0..4).map(|i| saved.add_pin(Point { x: 0.5, y: 0.7 - 0.1 * i as f64 }, None, i.to_string(), None)).collect();
    saved.view_mut().toggle_pins();
    let mut batch = snapshot(&map, &board);
    let stream = batch.buffer.instances().as_ptr();
    assert_eq!(batch.marks.range, 256..260);
    assert!((256..260).all(|i| !batch.buffer.is_visible(i)));
    Rc::make_mut(&mut board.saved).view_mut().toggle_pins();
    refresh(&mut batch, &map, &board);
    assert!((256..260).all(|i| batch.buffer.is_visible(i)));
    let saved = Rc::make_mut(&mut board.saved);
    saved.move_pin(&ids[0], Point { x: 0.1, y: 0.2 }, None);
    saved.edit_pin(&ids[1], PinEdit::Color(0xabcdef));
    saved.delete_pin(&ids[2]);
    saved.add_pin(Point { x: 0.1, y: 0.5 }, None, "New".into(), None);
    refresh(&mut batch, &map, &board);
    assert_eq!(batch.buffer.instances().as_ptr(), stream);
    assert!((256..259).all(|i| !batch.buffer.is_visible(i)));
    assert!(batch.buffer.is_visible(259));
    let reopened = snapshot(&map, &board);
    assert!((256..260).all(|i| reopened.buffer.is_visible(i)));
    assert_eq!(reopened.buffer.instances()[256].position, [0.1, 0.2]);
    let order = board.marks(&map).order(None).map(|pin| Place::Mine(pin.id.clone())).collect::<Vec<_>>();
    let (drawn, draws) = collect(&batch.marks, &batch.buffer, [Some(259), Some(259)]);
    assert_eq!(drawn, order);
    assert_eq!(draws, 3);
}

fn collect(layer: &Layer, buffer: &SpriteBuffer, transient: [Option<usize>; 2]) -> (Vec<Place>, usize) {
    let mut order = Vec::new();
    let mut draws = 0;
    layer.runs(layer.range.clone(), transient, |span, edits| {
        order.extend(span.filter(|&i| buffer.is_visible(i)).map(|i| layer.places[i - layer.range.start].clone()));
        order.extend_from_slice(edits);
        draws += usize::from(!edits.is_empty());
    });
    (order, draws)
}

#[test]
fn grouping_does_not_hide_personal_pins_or_resolve_clustered_art() {
    let (map, mut board) = fixture(5000);
    let saved = Rc::make_mut(&mut board.saved);
    let at = Point { x: 0.5, y: 0.5 };
    let open = saved.add_pin(at, None, "Selected".into(), None);
    let other = saved.add_pin(at, None, "Visible".into(), None);
    let mut batch = snapshot(&map, &board);
    let held = batch.buffer.instances().as_ptr();
    board.search("visible");
    let marks = board.marks(&map);
    batch.refresh(None, Some(&marks));
    let (mut drawn, _) = collect(&batch.marks, &batch.buffer, [None; 2]);
    assert_eq!(drawn, [Place::Mine(other)]);
    drawn.push(Place::Mine(open.clone()));
    assert!(marks.order(Some(&open)).rev().map(|pin| Place::Mine(pin.id.clone())).eq(drawn.into_iter().rev()));
    let camera = Camera::new(at, 2000., 0.);
    let mut built = 0;
    assert!(batch.fill(camera, (600., 400.), 1., |_| {
        built += 1;
        Some((image(), false))
    }));
    assert_eq!(built, 1);
    board.search("");
    refresh(&mut batch, &map, &board);
    assert_eq!(batch.buffer.instances().as_ptr(), held);
    assert!((0..5002).all(|i| batch.buffer.is_visible(i)));
}

#[test]
fn inserted_reordered_and_dragged_pins_keep_their_overlap_order() {
    let (map, board) = fixture(256);
    let mut batch = snapshot(&map, &board);
    let id = |name: &str| Place::Mine(name.into());
    let mut layer = Layer::new(31, ["a", "b", "c", "d", "e", "f"].into_iter().map(id));
    let current: Vec<_> = ["new", "b", "a", "d", "changed", "e", "f"].into_iter().map(id).collect();
    layer.reconcile(&mut batch.buffer, current.iter().cloned().map(|place| (place, ())), |(), _| true);
    for transient in [[Some(35), Some(32)], [Some(34), Some(34)], [None, None]] {
        let (drawn, _) = collect(&layer, &batch.buffer, transient);
        assert_eq!(drawn, current);
    }
    assert!(batch.buffer.is_visible(30) && batch.buffer.is_visible(37));
    layer.reconcile(&mut batch.buffer, std::iter::empty(), |(), _| true);
    assert!(collect(&layer, &batch.buffer, [None; 2]).0.is_empty());
}

#[test]
fn contiguous_edits_batch_and_fragmented_edits_fall_back_until_restored() {
    let (map, board) = fixture(5000);
    let mut batch = snapshot(&map, &board);
    for step in [1, 2, 5001] {
        let current = (0..5000).map(|i| (Place::Map(i), (i + 1) % step != 0));
        batch.pins.reconcile(&mut batch.buffer, current, |same, _| same);
        assert_eq!(batch.retains_pins(), step != 2);
        if step == 1 {
            for band in [300..300, 374..383, 4999..5000] {
                let mut visible = Vec::new();
                batch.pins.runs(band.clone(), [None; 2], |_, edits| visible.extend_from_slice(edits));
                assert!(visible.into_iter().eq(band.map(Place::Map)));
            }
        }
        let (drawn, draws) = collect(&batch.pins, &batch.buffer, [None; 2]);
        assert!(drawn.into_iter().eq((0..5000).map(Place::Map)));
        assert_eq!(
            draws,
            match step {
                1 => 1,
                2 => 2500,
                _ => 0,
            }
        );
    }
}

#[test]
fn a_declined_snapshot_retries_only_on_raster_changes() {
    let (mut map, mut board) = fixture(256);
    map.pins[39].at.y = 0.1;
    board.search("");
    let marks = board.marks(&map);
    let get = |held, palette, device| Snapshot::get(held, &map, &marks, &board, palette, device);
    let palette = MarkerPalette { dark: 0, light: 1, accent: 2 };
    let mut held = get(None, palette, 1.);
    let singles = held.singles(&map, &board).unwrap();
    assert_eq!((singles[0].pin, singles[1].pin), (39, 0));
    held.decline();
    held.invalidate();
    let same = get(Some(held), palette, 1.);
    assert!(same.batch.is_none());
    let mut scaled = get(Some(same), palette, 1.5);
    assert_eq!(scaled.batch.as_ref().unwrap().buffer.cell_size().width.0, 39);
    scaled.decline();
    assert!(get(Some(scaled), MarkerPalette { accent: 3, ..palette }, 1.5).batch.is_some());
}
