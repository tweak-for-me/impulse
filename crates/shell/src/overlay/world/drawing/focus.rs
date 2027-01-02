//! The cone is tighter on entry, and the current pin seems nearer than it is: small changes of aim keep it.

/// Degrees: so near the aim a pin is taken, and so far from it let go.
const TAKEN: f32 = 1.65;
const LEFT: f32 = 2.6;

/// What of a pin is easy to point at, in pixels.
#[derive(Clone, Copy)]
pub(super) struct Target {
    pub at: [f32; 2],
    /// Up from there, or down when less than 0, and to each side.
    pub head: f32,
    pub half: f32,
    /// It was picked before.
    pub held: bool,
}

/// Of pins nearest first.
pub(super) fn closest(targets: impl Iterator<Item = (usize, Target)>, aim: [u32; 2], height: u32, focal: f32) -> Option<usize> {
    if !focal.is_finite() || focal <= 0. {
        return None;
    }
    let [x, y] = aim.map(|v| v as f32);
    let center = height as f32 / 2.;
    let pitch = (center - y).atan2(focal);
    let (sin, cos) = pitch.sin_cos();
    let mut best = None;
    let [taken, left] = [TAKEN, LEFT].map(|angle| angle.to_radians().tan());
    let mut least = taken;
    for (index, Target { at: [px, py], head, half, held }) in targets {
        let vertical = center - py + (py - y).clamp(head.min(0.), head.max(0.));
        let depth = focal * cos + vertical * sin;
        if depth <= 0. {
            continue;
        }
        // `max` would take NaN for a hit.
        let aside = ((px - x).abs() - half).clamp(0., f32::INFINITY);
        let tangent = aside.hypot(vertical * cos - focal * sin) / depth * if held { taken / left } else { 1. };
        if tangent < least {
            best = Some(index);
            least = tangent;
        }
    }
    best
}

#[test]
fn raised_aim_and_sticky_neighbours_follow_the_lens() {
    let flat = |x, y, held| Target { at: [x, y], head: 20., half: 0., held };
    let pick = |x, held, y| closest([(0, flat(x, 310., held)), (1, flat(501., 300., false))].into_iter(), [500, y], 1000, 1000.);
    assert_eq!(pick(522., false, 300), Some(1));
    assert_eq!(pick(500., true, 300), Some(0));
    assert_eq!(pick(540., true, 300), Some(1), "one right under the aim");
    assert_eq!(pick(550., true, 300), Some(1));
    assert_eq!(pick(510., true, 500), None);
    assert_eq!(pick(f32::NAN, true, 300), Some(1));
    let zoom = |f| closest([(0, flat(550., 500., false))].into_iter(), [500, 500], 1000, f);
    assert_eq!((zoom(1000.), zoom(2000.)), (None, Some(0)));
}

#[test]
fn a_mark_that_hangs_under_its_place_is_taken_there() {
    let under = Target { at: [500., 400.], head: -60., half: 0., held: false };
    let picks = [[500, 450], [500, 400], [500, 340]].map(|aim| closest([(0, under)].into_iter(), aim, 1000, 1000.));
    assert_eq!(picks, [Some(0), Some(0), None]);
}

#[test]
fn a_large_body_is_taken_anywhere_on_it() {
    let body = Target { at: [500., 800.], head: 400., half: 100., held: false };
    let picks = [[500, 500], [590, 420], [640, 500], [500, 380], [500, 350]].map(|aim| closest([(0, body)].into_iter(), aim, 1000, 1000.));
    assert_eq!(picks, [Some(0), Some(0), None, Some(0), None]);
}
