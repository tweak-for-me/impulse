//! Autofind: a pin is found once the player came up to it, over and under it too far away.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use model::{
    Map,
    visits::{MAX_BATCH, Observation, Verdict},
};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

use super::{
    Pinned, Place, plane,
    route::course,
    state::{Layers, Link, Saved, pack_of},
};

/// What the user may pick for `Settings::within`, in metres.
pub const WITHIN: [u8; 6] = [2, 3, 5, 10, 15, 25];

/// How long the player stays at a pin of no known height: a flight over it takes less.
pub const STAY: Duration = Duration::from_secs(2);

/// One for all games.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    /// Metres, one of `WITHIN`.
    pub within: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { on: false, within: 5 }
    }
}

/// A pin around the player.
pub struct Near<'a> {
    pub place: Place,
    metres: f64,
    /// The metres count the height too.
    exact: bool,
    original: Option<&'a str>,
    stamp: u64,
}

impl Near<'_> {
    fn preferred(&self, other: &Self, within: f64) -> bool {
        let exact = |pin: &Self| pin.metres <= within && pin.exact;
        if exact(self) != exact(other) { exact(self) } else { self.metres < other.metres }
    }

    fn observation(&self, map: &Map, saved: &Saved, layers: &Layers, within: u8, elapsed: Duration) -> Observation {
        let group = self.place.locate(map, saved, layers).and_then(|pin| pin.group);
        let id = |link: &Link| match link {
            Link::Map(id) => (!id.is_empty()).then(|| id.clone()),
            Link::Own(_) => None,
        };
        Observation {
            category: group.and_then(|(at, _)| id(&layers.categories[at].id)),
            group: group.and_then(|at| id(&layers.group(at).id)),
            metres: self.metres,
            exact: self.exact,
            within,
            elapsed_ms: elapsed.as_millis() as u64,
        }
    }
}

/// The pins twice `within` metres around the player. The user's own are left to them: they mark places to come back to.
pub fn around<'a>(map: &Map, saved: &'a Saved, player: [f64; 3], height: bool, within: u8) -> Vec<Near<'a>> {
    let Some(frame) = &map.frame else { return Vec::new() };
    let (here, reach) = (frame.to_map(player), 2. * f64::from(within));
    let near = |at, position| {
        if frame.apart_squared(here, frame.lies(at, position)) > reach * reach {
            return None;
        }
        let way = course(frame, player, height, at, position);
        let metres = way.distance.hypot(way.rise.unwrap_or(0.));
        (metres <= reach).then_some((metres, way.rise.is_some()))
    };
    let pins = map.pins.iter().enumerate().filter_map(|(at, pin)| {
        let (metres, exact) = near(pin.at, pin.position)?;
        Some(Near { place: Place::Map(at), metres, exact, original: None, stamp: 0 })
    });
    let marks = saved.pins().filter(|pin| pack_of(&pin.id).is_some() || pin.stands_for().is_some());
    pins.chain(marks.filter_map(|pin| {
        let (metres, exact) = near(plane(pin.at), pin.position_on(map))?;
        Some(Near { place: Place::Mine(pin.id.clone()), metres, exact, original: pin.stands_for(), stamp: pin.updated })
    }))
    .collect()
}

/// Source marks (including copies) and independent pack marks have separate id spaces.
#[derive(Default)]
pub struct Visits {
    source: FxHashMap<Rc<str>, Visit>,
    mine: FxHashMap<Rc<str>, Visit>,
}

struct Visit {
    best: Option<usize>,
    place: Place,
    stamp: u64,
    /// `None` holds a skip or a completed visit out to the edge of `around`.
    since: Option<Instant>,
    exact: bool,
    decision: Decision,
}

enum Decision {
    New,
    Asked { slot: usize, farthest: f64 },
    Native,
    Skip,
    When { within: f64, dwell: Duration, entered: Option<Instant> },
}

impl Visit {
    fn update(&mut self, near: &Near) {
        if self.place != near.place || self.stamp != near.stamp || self.exact != near.exact && !matches!(self.decision, Decision::Native) {
            self.decision = Decision::New;
        }
        (self.place, self.stamp, self.exact) = (near.place.clone(), near.stamp, near.exact);
        match &mut self.decision {
            Decision::Asked { farthest, .. } => *farthest = farthest.max(near.metres),
            Decision::When { within, entered, .. } if near.metres > *within => *entered = None,
            _ => {}
        }
    }

    fn deadline(&self) -> Option<Instant> {
        let since = self.since?;
        match self.decision {
            Decision::Native => Some(if self.exact { since } else { since + STAY }),
            Decision::When { dwell, entered: Some(at), .. } => Some(at + dwell),
            _ => None,
        }
    }
}

impl Visits {
    /// Of the unfound pins `near`, those found now.
    pub fn come(&mut self, map: &Map, near: &[Near], within: u8, now: Instant) -> Vec<Pinned> {
        self.advance(map, near, within, now, None).0
    }

    /// New arrivals during a call coalesce here until the current batch finishes.
    pub fn observe(
        &mut self,
        map: &Map,
        saved: &Saved,
        layers: &Layers,
        near: &[Near],
        within: u8,
        now: Instant,
    ) -> (Vec<Pinned>, Vec<Observation>) {
        self.advance(map, near, within, now, Some((saved, layers)))
    }

    fn advance(
        &mut self,
        map: &Map,
        near: &[Near],
        within: u8,
        now: Instant,
        rule: Option<(&Saved, &Layers)>,
    ) -> (Vec<Pinned>, Vec<Observation>) {
        self.align(map, near, within, Some(now));
        let busy = rule.is_some() && self.asking();
        let (mut found, mut batch) = (Vec::new(), Vec::new());
        // Keep scan order for notifications and the bounded batch, not hash order.
        for pin in near.iter().filter(|pin| pin.metres <= f64::from(within)) {
            let (table, id) = self.table(map, pin);
            let Some(visit) = table.get_mut(id).filter(|visit| visit.place == pin.place) else { continue };
            let Some(since) = visit.since else { continue };
            if rule.is_none() || matches!(visit.decision, Decision::New) {
                if busy {
                    continue;
                }
                if let Some((saved, layers)) = rule
                    && batch.len() < MAX_BATCH
                {
                    visit.decision = Decision::Asked { slot: batch.len(), farthest: pin.metres };
                    batch.push(pin.observation(map, saved, layers, within, now - since));
                    continue;
                }
                visit.decision = Decision::Native;
            }
            if let Decision::When { within, entered, .. } = &mut visit.decision
                && pin.metres <= *within
            {
                entered.get_or_insert(now);
            }
            if visit.deadline().is_some_and(|at| now >= at) {
                visit.since = None;
                found.push(pin.place.pinned(map));
            }
        }
        (found, batch)
    }

    /// Only still-open slots can take an answer. An unavailable rule cedes the entire visit.
    pub fn answer(&mut self, verdicts: &[Verdict], within: u8) {
        for visit in self.source.values_mut().chain(self.mine.values_mut()) {
            let Decision::Asked { slot, farthest } = visit.decision else { continue };
            visit.decision = match verdicts.get(slot).copied().unwrap_or(Verdict::Native) {
                Verdict::Skip => Decision::Skip,
                Verdict::Find => Decision::When { within: within.into(), dwell: Duration::ZERO, entered: visit.since },
                Verdict::When { within: radius, dwell_ms } if radius > 0. && radius <= within.into() => Decision::When {
                    within: radius,
                    dwell: Duration::from_millis(dwell_ms.into()),
                    entered: visit.since.filter(|_| farthest <= radius),
                },
                _ => Decision::Native,
            };
        }
    }

    pub fn asking(&self) -> bool {
        self.source.values().chain(self.mine.values()).any(|visit| matches!(visit.decision, Decision::Asked { .. }))
    }

    /// A different rule or radius leaves the visit clock and manual skips alone.
    pub fn reconsider(&mut self) {
        for visit in self.source.values_mut().chain(self.mine.values_mut()) {
            visit.decision = Decision::New;
        }
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.source.values().chain(self.mine.values()).filter_map(Visit::deadline).min()
    }

    pub fn waits(&self) -> bool {
        self.deadline().is_some()
    }

    /// A changed filter or mark also retires visits that just became ineligible.
    pub fn skip(&mut self, map: &Map, near: &[Near], within: u8) {
        self.align(map, near, within, None);
    }

    fn table<'a>(&mut self, map: &'a Map, pin: &'a Near) -> (&mut FxHashMap<Rc<str>, Visit>, &'a str) {
        match &pin.place {
            Place::Map(i) => (&mut self.source, &map.pins[*i].id),
            Place::Mine(id) => match pin.original {
                Some(original) => (&mut self.source, original),
                None => (&mut self.mine, id),
            },
        }
    }

    fn align(&mut self, map: &Map, near: &[Near], within: u8, since: Option<Instant>) {
        let within = f64::from(within);
        for (at, pin) in near.iter().enumerate() {
            let (table, id) = self.table(map, pin);
            if let Some(visit) = table.get_mut(id) {
                if visit.best.is_none_or(|best| pin.preferred(&near[best], within)) {
                    visit.best = Some(at);
                }
            } else if pin.metres <= within {
                let id = match (&pin.place, pin.original) {
                    (Place::Mine(id), None) => id.clone(),
                    _ => id.into(),
                };
                table.insert(
                    id,
                    Visit { best: Some(at), place: pin.place.clone(), stamp: pin.stamp, since, exact: pin.exact, decision: Decision::New },
                );
            }
        }
        // A passing copy must not invalidate a question about the final winner.
        for table in [&mut self.source, &mut self.mine] {
            table.retain(|_, visit| {
                let Some(at) = visit.best.take() else { return false };
                let pin = &near[at];
                if pin.metres > within && visit.since.is_some() {
                    return false;
                }
                visit.update(pin);
                true
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use model::{Frame, Point};

    use super::*;
    use crate::map::state::tests::{map, pin};

    const WITHIN: u8 = 5;

    /// A metre is a thousandth of the picture; the third axis is up.
    fn field(pins: &[(&str, [f64; 3], bool)]) -> Map {
        let frame = Frame { metre: 1., ..Frame::straight([0, 1, 2], Point { x: 0., y: 0. }, (1e-3, 1e-3)) };
        let pins = pins.iter().map(|&(id, at, tells)| {
            let mut pin = pin(id);
            (pin.at, pin.position) = (frame.to_map(at), tells.then_some(at));
            pin
        });
        Map { pins: pins.collect(), frame: Some(frame), ..map() }
    }

    fn names(found: Vec<Pinned>) -> Vec<String> {
        let name = |(Pinned::Map(id) | Pinned::Mine(id)): Pinned| id.to_string();
        found.into_iter().map(name).collect()
    }

    #[test]
    fn an_inner_radius_starts_a_new_stay_when_crossed_and_does_not_mark_twice() {
        let map = field(&[("chest", [100., 0., 0.], true)]);
        let saved = Saved::default();
        let layers = Layers::new(&map, &saved);
        let start = Instant::now();
        let mut visits = Visits::default();
        let step = |visits: &mut Visits, x, ms| {
            let near = around(&map, &saved, [x, 0., 0.], true, WITHIN);
            visits.observe(&map, &saved, &layers, &near, WITHIN, start + Duration::from_millis(ms))
        };
        assert!(step(&mut visits, 92., 0).1.is_empty());
        assert_eq!(step(&mut visits, 96., 10).1.len(), 1);
        visits.answer(&[Verdict::When { within: 2., dwell_ms: 500 }], WITHIN);
        for (x, ms) in [(99., 30), (96., 400), (99., 500), (100., 999)] {
            assert!(step(&mut visits, x, ms).0.is_empty());
        }
        assert_eq!(names(step(&mut visits, 100., 1000).0), ["chest"]);
        assert!(step(&mut visits, 100., 1100).0.is_empty());
    }

    #[test]
    fn a_departed_visit_ignores_a_late_verdict_and_a_disabled_rule_preserves_dwell() {
        let map = field(&[("chest", [100., 0., 0.], false)]);
        let saved = Saved::default();
        let layers = Layers::new(&map, &saved);
        let now = Instant::now();
        let mut visits = Visits::default();
        let near = around(&map, &saved, [99., 0., 0.], true, WITHIN);
        let observe = |visits: &mut Visits, pins: &[Near]| visits.observe(&map, &saved, &layers, pins, WITHIN, now);
        assert_eq!(observe(&mut visits, &near).1.len(), 1);
        observe(&mut visits, &[]);
        visits.answer(&[Verdict::Find], WITHIN);
        assert_eq!(observe(&mut visits, &near).1.len(), 1);
        visits.reconsider();
        assert_eq!(names(visits.come(&map, &near, WITHIN, now + STAY)), ["chest"]);
        visits.skip(&map, &near, WITHIN);
        assert!(observe(&mut visits, &near).1.is_empty());
    }

    #[test]
    fn from_eight_metres_to_four_starts_a_stay_and_leaving_restarts_it() {
        let map = field(&[("chest", [100., 0., 0.], false)]);
        let saved = Saved::default();
        let (mut visits, start) = (Visits::default(), Instant::now());
        let mut step = |x, seconds| {
            let near = around(&map, &saved, [x, 0., 0.], true, WITHIN);
            assert_eq!(near.len(), 1);
            let found = visits.come(&map, &near, WITHIN, start + Duration::from_secs(seconds));
            (names(found), visits.deadline())
        };
        assert_eq!(step(92., 0), (vec![], None));
        assert_eq!(step(96., 2), (vec![], Some(start + Duration::from_secs(2) + STAY)));
        assert_eq!(step(92., 3), (vec![], None));
        let due = start + Duration::from_secs(4) + STAY;
        assert_eq!(step(96., 4), (vec![], Some(due)));
        assert_eq!(step(97., 5), (vec![], Some(due)));
        assert_eq!(step(97., 6), (vec!["chest".into()], None));
    }

    fn observe_copies(visits: &mut Visits, map: &Map, saved: &Saved, now: Instant) -> (Vec<Pinned>, Vec<Observation>) {
        let layers = Layers::new(map, saved);
        let mut near = around(map, saved, [100., 0., 0.], true, WITHIN);
        near.retain(|pin| !matches!(pin.place, Place::Map(i) if layers.hides(i)));
        visits.observe(map, saved, &layers, &near, WITHIN, now)
    }

    #[test]
    fn moving_a_copy_retires_its_slot_but_not_the_other_answer() {
        let map = field(&[("chest", [100., 0., 0.], true), ("key", [102., 0., 0.], true)]);
        let mut saved = Saved::default();
        let copy = saved.clone_pin(&map, &map.pins[0]);
        let (mut visits, now) = (Visits::default(), Instant::now());
        let step = |visits: &mut Visits, saved: &Saved| observe_copies(visits, &map, saved, now);
        assert_eq!(step(&mut visits, &saved).1.len(), 2);
        saved.place_pin(&copy, [101., 0., 0.], &map);
        assert!(step(&mut visits, &saved).1.is_empty());
        visits.answer(&[Verdict::Find, Verdict::Skip], WITHIN);
        let (found, batch) = step(&mut visits, &saved);
        assert_eq!(names(found), ["key"]);
        assert_eq!(batch.len(), 1);
        visits.answer(&[Verdict::Find], WITHIN);
        assert_eq!(step(&mut visits, &saved).0, [Pinned::Mine(copy)]);
    }

    #[test]
    fn two_copies_keep_one_question_for_the_exact_place_in_reach() {
        let map = field(&[("chest", [100., 0., 0.], false)]);
        let mut saved = Saved::default();
        saved.clone_pin(&map, &map.pins[0]);
        let exact = saved.clone_pin(&map, &map.pins[0]);
        saved.place_pin(&exact, [104., 0., 0.], &map);
        let (mut visits, now) = (Visits::default(), Instant::now());
        let step = |visits: &mut Visits| observe_copies(visits, &map, &saved, now);
        let (_, batch) = step(&mut visits);
        assert_eq!(batch.len(), 1);
        assert!(batch[0].exact);
        assert!(step(&mut visits).1.is_empty());
        visits.answer(&[Verdict::Find], WITHIN);
        assert_eq!(step(&mut visits).0, [Pinned::Mine(exact)]);
    }

    #[test]
    fn a_dense_arrival_keeps_scan_order_and_only_asks_for_one_batch() {
        let mut map = field(&[]);
        map.pins = (0..4_000).map(|i| model::Pin { position: Some([0.; 3]), ..pin(&i.to_string()) }).collect();
        let saved = Saved::default();
        let layers = Layers::new(&map, &saved);
        let near = around(&map, &saved, [0.; 3], true, WITHIN);
        let (mut native, now) = (Visits::default(), Instant::now());
        assert_eq!(native.come(&map, &near, WITHIN, now).len(), map.pins.len());
        assert!(native.come(&map, &near, WITHIN, now).is_empty());
        let mut visits = Visits::default();
        let step = |visits: &mut Visits| visits.observe(&map, &saved, &layers, &near, WITHIN, now);
        let (found, batch) = step(&mut visits);
        assert_eq!(batch.len(), MAX_BATCH);
        assert_eq!(found.len(), map.pins.len() - MAX_BATCH);
        assert!(found[0].is(&map, &Place::Map(MAX_BATCH)));
        assert_eq!(step(&mut visits), (vec![], vec![]));
        visits.answer(&[], WITHIN);
        assert_eq!(step(&mut visits).0.len(), MAX_BATCH);
        assert_eq!(step(&mut visits), (vec![], vec![]));
    }

    #[test]
    fn a_pin_is_found_from_its_side_and_not_from_above() {
        let map = field(&[("chest", [100., 0., 10.], true), ("far", [200., 0., 10.], true)]);
        let (mut visits, now) = (Visits::default(), Instant::now());
        let mut come = |player| names(visits.come(&map, &around(&map, &Saved::default(), player, true, WITHIN), WITHIN, now));
        assert!(come([100., 0., 40.]).is_empty());
        assert!(come([92., 0., 10.]).is_empty());
        assert_eq!(come([97., 0., 12.]), ["chest"]);
    }

    #[test]
    fn a_pin_of_no_known_height_is_found_only_by_who_stays() {
        let map = field(&[("chest", [100., 0., 0.], false)]);
        let (mut visits, start) = (Visits::default(), Instant::now());
        let saved = Saved::default();
        let mut come = |x: f64, seconds: f64| {
            let near = around(&map, &saved, [x, 0., 40.], true, WITHIN);
            !visits.come(&map, &near, WITHIN, start + Duration::from_secs_f64(seconds)).is_empty()
        };
        // Over it and gone, then back.
        assert_eq!([come(97., 0.), come(103., 0.5), come(107., 2.5)], [false; 3]);
        assert_eq!([come(101., 3.), come(100., 4.)], [false; 2]);
        assert!(come(100., 5.), "the player stood still");
    }

    #[test]
    fn a_pin_made_unfound_on_the_spot_stays_so_until_the_player_comes_again() {
        let map = field(&[("chest", [100., 0., 0.], true)]);
        let (mut visits, now) = (Visits::default(), Instant::now());
        let saved = Saved::default();
        let near = |x| around(&map, &saved, [x, 0., 0.], true, WITHIN);
        assert_eq!(names(visits.come(&map, &near(100.), WITHIN, now)), ["chest"]);
        // Found, it is not among the unfound any more.
        assert!(visits.come(&map, &[], WITHIN, now).is_empty());
        visits.skip(&map, &near(100.), WITHIN);
        assert!([100., 108., 100.].into_iter().all(|x| visits.come(&map, &near(x), WITHIN, now).is_empty()));
        assert!(visits.come(&map, &near(120.), WITHIN, now).is_empty());
        assert_eq!(names(visits.come(&map, &near(100.), WITHIN, now)), ["chest"]);
    }
}
