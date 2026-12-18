use crate::{MARKER_STRIDE, MAX_PINS, MAX_TILES, Scene, TILE_STRIDE};

/// 10,000 pins: dense blobs, a grid, overlapping copies and some found.
fn pins() -> Vec<f64> {
    let mut triples = Vec::new();
    for index in 0..10_000u32 {
        let (x, y) = match index % 4 {
            0 => (0.3 + f64::from(index % 97) * 1e-5, 0.3 + f64::from(index % 89) * 1e-5),
            1 => (f64::from(index % 100) / 100., f64::from(index / 100 % 100) / 100.),
            2 => (0.5, 0.5),
            _ => {
                (f64::from(index.wrapping_mul(2_654_435_761) % 10_000) / 10_000., f64::from(index.wrapping_mul(40_503) % 10_000) / 10_000.)
            }
        };
        triples.extend([x, y, f64::from(index % 3 == 0)]);
    }
    triples
}

fn scene() -> Scene {
    let mut scene = Scene::default();
    scene.set_pins(&pins()).unwrap();
    scene
}

fn frame(scene: &mut Scene, x: f64, y: f64, span: f64, angle: f64) {
    scene.frame(x, y, span, angle, 800., 600., 2., false);
}

/// Each marker as (first pin, count) and its pixel.
fn markers(scene: &Scene) -> Vec<(usize, usize, f64, f64)> {
    scene.markers().as_chunks::<MARKER_STRIDE>().0.iter().map(|m| (m[0] as usize, m[3] as usize, m[1], m[2])).collect()
}

#[test]
fn ten_thousand_pins_group_and_stay_bounded() {
    let mut scene = scene();
    frame(&mut scene, 0.5, 0.5, 1024., 0.);
    let far = markers(&scene);
    assert_eq!(far.len(), 294);
    assert_eq!(far.iter().map(|m| m.1).sum::<usize>(), 7742);
    assert_eq!(scene.tiles().len() / TILE_STRIDE, 16);
    scene.frame(0.5, 0.5, 1e7, 0., 800., 600., 2., true);
    assert!(scene.markers().len() / MARKER_STRIDE <= 10_000);
}

#[test]
fn a_pan_keeps_the_groups_it_shows() {
    let mut scene = scene();
    frame(&mut scene, 0.5, 0.5, 4096., 0.);
    let before = markers(&scene);
    // Pan by 37 px: markers still on the view keep their pin and count.
    frame(&mut scene, 0.5 + 37. / 4096., 0.5, 4096., 0.);
    let after = markers(&scene);
    let held = after.iter().filter(|m| before.iter().any(|b| b.0 == m.0 && b.1 == m.1)).count();
    assert!(held > 0);
    for (pin, count, ..) in &after {
        if let Some(b) = before.iter().find(|b| b.0 == *pin) {
            assert_eq!(b.1, *count, "pin {pin} regrouped on a pan");
        }
    }
    // A zoom within the same half-level step does not regroup either.
    frame(&mut scene, 0.5, 0.5, 4096. * 1.05, 0.);
    assert!(markers(&scene).iter().all(|m| before.iter().all(|b| b.0 != m.0 || b.1 == m.1)));
}

#[test]
fn a_hit_finds_the_pin_that_was_drawn() {
    let mut scene = scene();
    scene.frame(0.5, 0.5, 1e7, 0.4, 800., 600., 2., true);
    let drawn = markers(&scene);
    assert!(!drawn.is_empty());
    for &(pin, count, x, y) in drawn.iter().take(50) {
        assert_eq!(count, 1);
        // The head, 19.5 px above the tip: the topmost marker there is `pin` or one drawn over it, never none.
        assert!(scene.hit(x, y - 19.5).is_some(), "pin {pin}");
    }
    assert_eq!(scene.hit(-500., -500.), None);
}

#[test]
fn project_and_unproject_are_inverse_when_turned() {
    let mut scene = Scene::default();
    scene.frame(0.3, 0.6, 5000., 1.1, 800., 600., 2., false);
    let at = scene.unproject(123., 456.);
    let back = scene.project(at[0], at[1]);
    assert!((back[0] - 123.).abs() < 1e-6 && (back[1] - 456.).abs() < 1e-6);
    let middle = scene.unproject(400., 300.);
    assert!((middle[0] - 0.3).abs() < 1e-12 && (middle[1] - 0.6).abs() < 1e-12);
}

#[test]
fn high_zoom_keeps_precision() {
    let mut scene = Scene::default();
    let span = 2f64.powi(32);
    scene.frame(0.123_456_789_012, 0.5, span, 0., 800., 600., 2., false);
    let at = scene.unproject(401.5, 300.);
    let back = scene.project(at[0], at[1]);
    assert!((back[0] - 401.5).abs() < 1e-3, "{back:?}");
}

#[test]
fn tiles_meet_without_seams_and_cover_the_view() {
    let mut scene = Scene::default();
    scene.frame(0.5, 0.5, 1024., 0., 800., 600., 2., false);
    let tiles: Vec<_> = scene.tiles().as_chunks::<TILE_STRIDE>().0.to_vec();
    assert_eq!(tiles.len(), 16);
    for tile in &tiles {
        for other in &tiles {
            if tile[0] + 1. == other[0] && tile[1] == other[1] {
                assert_eq!(tile[4], other[2], "a column seam");
            }
            if tile[1] + 1. == other[1] && tile[0] == other[0] {
                assert_eq!(tile[5], other[3], "a row seam");
            }
        }
    }
    // A turned view lists fewer than its box.
    scene.frame(0.5, 0.5, 4096., std::f64::consts::FRAC_PI_4, 800., 600., 4., false);
    let turned = scene.tiles().len() / TILE_STRIDE;
    scene.frame(0.5, 0.5, 4096., 0., 800., 600., 4., false);
    assert!(turned > 0 && turned < 16 * 16);
}

#[test]
fn work_is_bounded_whatever_the_host_asks() {
    let mut scene = scene();
    scene.frame(0.5, 0.5, 1e12, 0., 1e9, 1e9, 24., false);
    assert!(scene.tiles().len() / TILE_STRIDE <= MAX_TILES);
    scene.frame(f64::NAN, f64::INFINITY, f64::NAN, f64::NAN, f64::NAN, -5., f64::NAN, false);
    assert!(scene.markers().iter().all(|n| n.is_finite()));
    assert_eq!(scene.set_pins(&vec![0.; (MAX_PINS + 1) * 3]), Err(MAX_PINS + 1));
    assert_eq!(scene.input(usize::MAX).len(), MAX_PINS * 3);
}

#[test]
fn a_bad_pin_is_kept_by_index_but_never_shown() {
    let mut scene = Scene::default();
    scene.set_pins(&[f64::NAN, 0.5, 0., 0.5, 0.5, 1.]).unwrap();
    scene.frame(0.5, 0.5, 4096., 0., 800., 600., 0., false);
    let shown = markers(&scene);
    assert_eq!(shown.iter().map(|m| m.0).collect::<Vec<_>>(), [1]);
    assert_eq!(scene.markers()[4], 1., "found");
}
