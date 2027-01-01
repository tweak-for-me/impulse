//! Group by direction, not by screen distance: a camera turn must not reshuffle the groups.

use model::Projected;

use crate::map::Standing;

const CLOSE: f32 = 27.;
const NEAR: f32 = 62.;
const STEP: f32 = 46.;
const MAX_EXPANDED: usize = 8;

pub(super) struct ProjectedPin {
    pub pin: Standing,
    pub at: [f32; 3],
    pub projected: Projected,
    // Offscreen leaders must not take pins at the edge out of the picture.
    pub visible: bool,
}

pub(super) struct Aim {
    pub at: [f32; 2],
    pub column: bool,
    pub held: Option<usize>,
    pub stays: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub pin: usize,
    /// The pin whose place it takes.
    pub place: usize,
    /// Right and down, at full HD.
    pub shift: [f32; 2],
    pub count: usize,
    pub parted: bool,
}

impl Spot {
    pub fn alone(pin: usize) -> Self {
        Self { pin, place: pin, shift: [0.; 2], count: 1, parted: false }
    }
}

pub(super) fn arrange(pins: &[ProjectedPin], camera: [f32; 3], focal: f32, scale: f32, grouping: bool, aim: Option<Aim>) -> Vec<Spot> {
    let least = (CLOSE * scale / focal).atan().cos();
    let all = 0..pins.len();
    let mut spots = Vec::with_capacity(pins.len());
    // Expansion includes tracked and found pins even when ordinary grouping is off.
    let expanded = aim
        .map(|aim| {
            let groups = groups(pins, all.clone().filter(|&i| pins[i].visible), camera, least, false);
            let expanded = expand(pins, groups, &aim, scale);
            let slots = expanded.len().min(MAX_EXPANDED);
            spots.extend((0..slots).map(|slot| Spot {
                pin: expanded[slot],
                place: expanded[0],
                shift: shift(slot, slots, aim.column),
                count: if slot + 1 == slots { expanded.len() - slot } else { 1 },
                parted: true,
            }));
            expanded
        })
        .unwrap_or_default();
    let rest = all.filter(|i| !expanded.contains(i));
    if grouping {
        spots.extend(
            groups(pins, rest, camera, least, true)
                .into_iter()
                .map(|group| Spot { count: group.members.len(), ..Spot::alone(group.members[0]) }),
        );
    } else {
        spots.extend(rest.map(Spot::alone));
    }
    share_models(pins, &mut spots);
    spots
}

/// A catalog gives several pins one place: one 3D model stands there, the tracked pin's before others.
fn share_models(pins: &[ProjectedPin], spots: &mut [Spot]) {
    let alone = |spot: &Spot| !spot.parted && pins[spot.place].projected.body.is_some();
    let owners: Vec<_> = spots.iter().filter(|spot| alone(spot)).map(|spot| spot.place).collect();
    for spot in spots.iter_mut().filter(|spot| !spot.parted) {
        let same = owners.iter().copied().filter(|&owner| pins[owner].at == pins[spot.pin].at);
        spot.place = same.min_by_key(|&owner| !pins[owner].pin.tracked()).unwrap_or(spot.pin);
    }
}

fn shift(slot: usize, slots: usize, column: bool) -> [f32; 2] {
    if column { [0., slot as f32 * -STEP] } else { [(slot as f32 - (slots - 1) as f32 / 2.) * STEP, 0.] }
}

/// Expand only one group. Keep it open while the crosshair moves between its pins.
fn expand(pins: &[ProjectedPin], groups: Vec<Group>, aim: &Aim, scale: f32) -> Vec<usize> {
    let candidates = groups.into_iter().map(|group| group.members).filter(|group| group.len() > 1).filter_map(|mut group| {
        // Prefer the tracked model; then a body, then a stable order as the player steps around.
        let order = |i: usize| (!pins[i].pin.tracked(), pins[i].projected.body.is_none(), pins[i].at);
        group.sort_by(|&a, &b| order(a).partial_cmp(&order(b)).unwrap_or(std::cmp::Ordering::Equal));
        let Projected { pixel, body } = pins[group[0]].projected;
        let [x, y] = pixel?;
        let (head, half) = body.map_or((0., 0.), |body| (body.tall, body.half));
        let distance = |[along, down]: [f32; 2]| {
            let [aside, below] = [x + along * scale - aim.at[0], y + down * scale - aim.at[1]];
            (aside - aside.clamp(-half, half)).hypot(below - below.clamp(0., head))
        };
        let held = aim.held.is_some_and(|held| group.contains(&held));
        let mut near = distance([0.; 2]);
        if held {
            let slots = group.len().min(MAX_EXPANDED);
            for slot in 0..slots {
                near = near.min(distance(shift(slot, slots, aim.column)));
            }
        }
        (near < NEAR * scale || held && aim.stays).then_some((!held, near, group))
    });
    candidates.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|(.., group)| group).unwrap_or_default()
}

struct Group {
    direction: [f32; 3],
    found: bool,
    members: Vec<usize>,
}

/// Nearest first: each group follows its first member's direction.
fn groups(pins: &[ProjectedPin], indices: impl Iterator<Item = usize>, camera: [f32; 3], least: f32, by_kind: bool) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for i in indices {
        let pin = &pins[i];
        let found = pin.pin.marker.found;
        let direction = if by_kind && (pin.pin.tracked() || !pin.visible) {
            [0.; 3]
        } else {
            let delta = [0, 1, 2].map(|axis| pin.at[axis] - camera[axis]);
            let length = dot(delta, delta).sqrt();
            delta.map(|v| v / length)
        };
        let near = |group: &&mut Group| (!by_kind || group.found == found) && dot(group.direction, direction) > least;
        match groups.iter_mut().find(near) {
            Some(group) => group.members.push(i),
            None => groups.push(Group { direction, found, members: vec![i] }),
        }
    }
    groups
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::markers::{Look, Marker};
    use client::map::Place;
    use model::ProjectedBody;

    const CAMERA: [f32; 3] = [100., 0., 5.];

    fn pin(x: f32, y: f32, found: bool) -> ProjectedPin {
        let pin = Standing {
            place: Place::Map(0),
            name: "".into(),
            at: [0.; 3],
            distance: 0.,
            marker: Marker { fill: 0, look: Look::Plain, found, level: None },
            face: None,
        };
        let pixel = (y > 0.).then(|| [500. + 1000. * x / y, 300.]);
        ProjectedPin { pin, at: [100. + x, y, 5.], projected: Projected { pixel, body: None }, visible: pixel.is_some() }
    }

    fn aim(x: f32, held: Option<usize>) -> Aim {
        Aim { at: [x, 300.], column: false, held, stays: false }
    }

    fn layout(pins: &[ProjectedPin], grouping: bool, aim: Option<Aim>) -> Vec<Spot> {
        arrange(pins, CAMERA, 1000., 1., grouping, aim)
    }

    fn positions(spots: &[Spot]) -> Vec<(usize, f32, usize)> {
        spots.iter().map(|spot| (spot.pin, spot.shift[0], spot.count)).collect()
    }

    #[test]
    fn the_nearest_stands_for_its_own_kind_one_way() {
        let mut pins = [
            pin(0., 10., false),
            pin(0.1, 40., false),
            pin(0.2, 50., true),
            pin(0., 60., false),
            pin(3., 60., false),
            pin(0., -20., false),
            pin(0.5, 70., false),
        ];
        pins[3].pin.marker.look = Look::Selected;
        let spots = layout(&pins, true, None);
        assert_eq!(positions(&spots), [(0, 0., 3), (2, 0., 1), (3, 0., 1), (4, 0., 1), (5, 0., 1)]);
        assert_eq!(layout(&pins, false, None).len(), 7);
        pins[1].projected.pixel = Some([900., 200.]);
        assert_eq!(layout(&pins, true, None), spots, "a turn regroups nothing");
    }

    #[test]
    fn pins_part_at_the_crosshair_even_with_grouping_off() {
        let pins = [pin(0., 10., false), pin(0., 10., true), pin(0., 10., false), pin(3., 10., false)];
        for grouping in [false, true] {
            let spots = |x, held| positions(&layout(&pins, grouping, Some(aim(x, held))));
            assert_eq!(spots(540., None), [(0, -46., 1), (1, 0., 1), (2, 46., 1), (3, 0., 1)]);
            assert!(spots(565., None).iter().all(|(_, shift, _)| *shift == 0.));
            assert_eq!(spots(605., Some(2))[2], (2, 46., 1));
        }
    }

    #[test]
    fn those_with_a_body_part_anywhere_on_it() {
        let parts = |(tall, half), at| {
            let mut pins = [(); 2].map(|()| pin(0., 10., false));
            pins[0].projected.body = Some(ProjectedBody { head: [500., 300. - tall], tall, half });
            layout(&pins, false, Some(Aim { at, ..aim(500., None) }))[0].parted
        };
        assert_eq!([[500., 239.], [500., 237.]].map(|at| parts((0., 0.), at)), [true, false]);
        let body = [[500., 100.], [500., 39.], [500., 37.], [600., 100.], [641., 100.], [643., 100.]].map(|at| parts((200., 80.), at));
        assert_eq!(body, [true, true, false, true, true, false]);
    }

    #[test]
    fn those_that_part_take_the_place_of_the_tracked_one_or_of_one_with_a_body() {
        let mut pins = [(); 3].map(|()| pin(0., 10., false));
        let place = |pins: &[ProjectedPin]| layout(pins, true, Some(aim(500., None)))[0].place;
        assert_eq!(place(&pins), 0);
        pins[2].projected.body = Some(ProjectedBody { head: [500., 250.], tall: 50., half: 10. });
        assert_eq!(place(&pins), 2);
        pins[1].projected.body = pins[2].projected.body;
        pins[2].pin.marker.look = Look::Selected;
        assert_eq!(place(&pins), 2);
    }

    #[test]
    fn pins_of_one_place_share_a_model_though_none_is_aimed_at() {
        let mut pins = [pin(0., 10., false), pin(0., 10., true), pin(3., 10., false)];
        let places = |pins: &[ProjectedPin]| {
            [false, true].map(|grouping| layout(pins, grouping, None).iter().map(|spot| spot.place).collect::<Vec<_>>())
        };
        assert_eq!(places(&pins), [vec![0, 1, 2], vec![0, 1, 2]], "no model");
        for pin in &mut pins {
            pin.projected.body = Some(ProjectedBody { head: [500., 250.], tall: 50., half: 10. });
        }
        assert_eq!(places(&pins), [vec![0, 0, 2], vec![0, 0, 2]]);
        pins[1].pin.marker.look = Look::Selected;
        assert_eq!(places(&pins), [vec![1, 1, 2], vec![1, 1, 2]]);
        pins[1].projected.body = None;
        assert_eq!(places(&pins), [vec![0, 0, 2], vec![0, 0, 2]]);
    }

    #[test]
    fn the_last_that_parts_stands_for_the_rest_and_a_column_goes_up() {
        let pins = [(); 11].map(|()| pin(0., 10., false));
        let spots = layout(&pins, false, Some(Aim { column: true, ..aim(500., None) }));
        assert_eq!((spots.len(), spots[7].count, spots[7].shift), (8, 4, [0., -322.]));
        assert!(spots.iter().all(|spot| spot.parted && spot.place == 0));
    }

    #[test]
    fn one_way_parts_at_a_time_the_one_aimed_at_before() {
        let pins = [pin(0., 10., false), pin(0., 10., false), pin(0.4, 10., false), pin(0.4, 10., false)];
        let parted = |aim| layout(&pins, false, Some(aim)).iter().filter(|spot| spot.parted).map(|spot| spot.pin).collect::<Vec<_>>();
        assert_eq!((parted(aim(515., None)), parted(aim(525., None))), (vec![0, 1], vec![2, 3]));
        assert_eq!(parted(aim(525., Some(1))), [0, 1]);
        let away = Aim { stays: true, ..aim(900., Some(1)) };
        assert_eq!(parted(away), [0, 1], "the wheel holds its pin");
    }
}
