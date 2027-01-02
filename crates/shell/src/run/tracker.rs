//! Where the player is and which way they head, asked of the live trainer or of the game's camera one question at a time,
//! only while a lease is held or a fix is waited for. The heading is the way the camera looks, once it is found; else the
//! way the player went, which lasts the run, so a map opened later shows the last one.

use std::{
    rc::{Rc, Weak},
    sync::Arc,
    time::{Duration, Instant},
};

use client::map::heading::{Bearing, Heading, arc};
use futures::channel::oneshot;
use gpui_kit::{Context, EventEmitter, Task};
use model::{Camera, Failure, FailureKind, Frame, Session};

// Failed answers in a row before the player counts as lost (a menu, a loading screen); asking goes on,
// slower each time, but soon enough for the minimap to come back with the player.
const GIVE_UP: u32 = 3;
const SLOWEST: Duration = Duration::from_secs(3);
// A fix asked for once comes as soon as the trainer answers; after a failed answer it is asked again this soon.
const AT_ONCE: Duration = Duration::from_millis(50);
const RETRY: Duration = Duration::from_millis(250);
// Radians: a camera that sways turns nobody.
const TURN: f64 = 0.01;

/// The player's position in the game's own coordinates, and which way they head.
#[derive(Clone, Copy, PartialEq)]
pub struct Fix {
    pub position: [f64; 3],
    pub bearing: Option<Bearing>,
    /// The height was told; else it is 0.
    pub height: bool,
}

/// The player looks another way, from the place of the last fix.
pub struct Turned;

pub enum Tracked {
    /// Read it with `on`.
    Fix,
    Lost,
}

/// Wants a fix this often while held.
pub struct Lease {
    _demand: Rc<Demand>,
}

struct Demand {
    every: Duration,
    /// `None`: any place will do.
    frame: Option<Frame>,
    secondary: bool,
}

impl Demand {
    fn takes(&self, place: [f64; 3]) -> bool {
        self.frame.as_ref().is_none_or(|frame| placed(frame, place).is_some())
    }
}

/// One per live trainer that can tell where the player is, and one for the game's camera.
pub struct Tracker {
    // `None`: the camera is what tells, by `saw`.
    session: Option<Arc<dyn Session>>,
    camera: Option<Camera>,
    // The plane the heading is worked out on.
    frame: Option<Frame>,
    heading: Heading,
    // Which way the camera looks, in the coordinates of the places.
    look: Option<[f64; 3]>,
    // As it was told.
    last: Option<[f64; 3]>,
    leases: Vec<Weak<Demand>>,
    // Each waits for the next answer, placed on its own map: the heading's stays as it is.
    waiting: Vec<(oneshot::Sender<Fix>, Frame)>,
    asking: bool,
    // Between two questions: a fix waited for cuts the pause short.
    sleeping: bool,
    failures: u32,
    _asks: Task<()>,
}

impl EventEmitter<Tracked> for Tracker {}
impl EventEmitter<Turned> for Tracker {}

impl Tracker {
    pub fn new(session: Arc<dyn Session>) -> Self {
        Self { session: Some(session), ..Self::eye() }
    }

    /// The camera's.
    pub fn eye() -> Self {
        Self {
            session: None,
            camera: None,
            frame: None,
            heading: Heading::default(),
            look: None,
            last: None,
            leases: Vec::new(),
            waiting: Vec::new(),
            asking: false,
            sleeping: false,
            failures: 0,
            _asks: Task::ready(()),
        }
    }

    /// `frame`: the leaseholder's map; another one starts the heading over. A rate change applies after the
    /// wait under way.
    pub fn lease(&mut self, every: Duration, frame: Option<&Frame>, secondary: bool, cx: &mut Context<Self>) -> Lease {
        let demand = Rc::new(Demand { every, frame: frame.cloned(), secondary });
        self.leases.push(Rc::downgrade(&demand));
        self.choose_frame();
        if !self.asking {
            self.ask(cx);
        }
        Lease { _demand: demand }
    }

    /// Someone goes by the places: whoever observes this hears when that changes.
    pub fn wanted(&self) -> bool {
        self.asking
    }

    /// A map waits for the camera to lie in the game at all.
    pub fn awaited(&self) -> bool {
        self.leases.iter().filter_map(Weak::upgrade).any(|demand| demand.frame.is_none() && !demand.secondary)
    }

    /// Answers came without the player: a menu, a loading screen.
    pub fn lost(&self) -> bool {
        self.failures >= GIVE_UP
    }

    /// Where the player is, as it was told: an axis nobody tells is no number.
    pub fn place(&self) -> Option<[f64; 3]> {
        self.last.filter(|_| !self.lost())
    }

    /// A teleport needs all three axes and cannot use the display's grace period after a missed fix.
    pub fn current_position(&self) -> Option<[f64; 3]> {
        self.last.filter(|position| self.asking && self.failures == 0 && position.iter().all(|axis| axis.is_finite()))
    }

    /// Where the player is on `frame`'s map; the bearing is as of now, it goes stale while no map asks.
    pub fn on(&self, frame: &Frame) -> Option<Fix> {
        let (position, height) = placed(frame, self.place()?)?;
        Some(Fix { position, height, bearing: self.bearing(frame) })
    }

    /// A second frame may have a different up axis and cannot reuse the primary heading.
    pub fn bearing(&self, frame: &Frame) -> Option<Bearing> {
        let looks = self.look.and_then(|way| frame.bearing(way)).map(|angle| Bearing { angle, fresh: true });
        looks.or_else(|| self.heading.bearing(Instant::now()).filter(|_| self.uses(frame)))
    }

    /// The camera as it is now; `None`: it is looked for.
    pub fn saw(&mut self, camera: Option<Camera>, cx: &mut Context<Self>) {
        let found = self.camera.is_none() && camera.is_some();
        self.look(camera.map(|camera| camera.forward.map(f64::from)), cx);
        self.camera = camera;
        // Not after the long pause of a camera lost.
        if found && self.sleeping {
            self.ask(cx);
        }
    }

    pub fn camera(&self) -> Option<Camera> {
        self.camera
    }

    /// Which way the camera looks now, in the coordinates of the places; `None`: nobody knows any more. One that looks
    /// steeply down heads nowhere, as over a strategy game: what was known stays.
    pub fn look(&mut self, way: Option<[f64; 3]>, cx: &mut Context<Self>) {
        let Some(frame) = &self.frame else { return };
        let angle = |way: Option<[f64; 3]>| way.and_then(|way| frame.bearing(way));
        let turned = match (angle(self.look), angle(way)) {
            (Some(before), Some(now)) => arc(before, now).abs() > TURN,
            (None, now) => now.is_some(),
            (Some(_), None) => way.is_none(),
        };
        if turned {
            self.look = way;
            cx.emit(Turned);
        }
    }

    pub fn uses(&self, frame: &Frame) -> bool {
        self.frame.as_ref() == Some(frame)
    }

    // An additional screen must not change the axes under an active desktop tracker.
    fn choose_frame(&mut self) {
        let demand = self.leases.iter().rev().filter_map(Weak::upgrade).filter(|d| d.frame.is_some()).min_by_key(|d| d.secondary);
        if let Some(demand) = demand
            && self.frame != demand.frame
        {
            (self.frame, self.heading, self.last) = (demand.frame.clone(), Heading::default(), None);
        }
    }

    /// The next fix on `frame`'s map, asked for now; none when it is off that map or the player counts as lost.
    pub fn next_fix(&mut self, frame: &Frame, cx: &mut Context<Self>) -> oneshot::Receiver<Fix> {
        let (sender, fix) = oneshot::channel();
        self.waiting.push((sender, frame.clone()));
        // A pause (up to `SLOWEST` while the player is lost) ends; a question under way is answered first.
        if !self.asking || self.sleeping {
            self.ask(cx);
        }
        fix
    }

    /// On the first leaseholder's map.
    pub fn last(&self) -> Option<Fix> {
        self.on(self.frame.as_ref()?)
    }

    /// The shortest wait a held lease wants; at once while a fix is waited for.
    fn every(&mut self) -> Option<Duration> {
        self.sleeping = false;
        self.waiting.retain(|(sender, _)| !sender.is_canceled());
        self.leases.retain(|lease| lease.strong_count() > 0);
        let waited = (!self.waiting.is_empty()).then_some(AT_ONCE);
        self.choose_frame();
        self.leases.iter().filter_map(Weak::upgrade).map(|d| d.every).chain(waited).min()
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        if !self.asking {
            self.last = None;
        }
        (self.asking, self.sleeping) = (true, false);
        cx.notify();
        let session = self.session.clone();
        self._asks = cx.spawn(async move |tracker, cx| {
            while let Ok(Some(every)) = tracker.update(cx, |tracker, _| tracker.every()) {
                let answer = match &session {
                    Some(session) => session.position().await,
                    None => tracker.read_with(cx, |tracker, _| tracker.seen()).unwrap_or_else(|_| Err(Failure::new(FailureKind::NotFound))),
                };
                let Ok(wait) = tracker.update(cx, |tracker, cx| tracker.answered(answer, every, cx)) else { return };
                cx.background_executor().timer(wait).await;
            }
            let rest = |tracker: &mut Self, cx: &mut Context<Self>| {
                tracker.asking = false;
                cx.notify();
            };
            tracker.update(cx, rest).ok();
        });
    }

    fn seen(&self) -> Result<[f64; 3], Failure> {
        Ok(self.camera.ok_or(Failure::new(FailureKind::NotFound))?.at.map(f64::from))
    }

    /// How long to wait before asking again.
    fn answered(&mut self, answer: Result<[f64; 3], Failure>, every: Duration, cx: &mut Context<Self>) -> Duration {
        self.sleeping = true;
        let position = answer.inspect_err(|e| log::debug!("player position: {e}")).ok();
        if let Some(position) = position {
            for (sender, frame) in self.waiting.drain(..) {
                if let Some((position, height)) = placed(&frame, position) {
                    let _ = sender.send(Fix { position, bearing: None, height });
                }
            }
        }
        let mut leases = self.leases.iter().filter_map(Weak::upgrade).peekable();
        // Asked only for fixes waited for: what the maps follow stays as it was.
        if leases.peek().is_none() {
            return if position.is_some() { every } else { RETRY };
        }
        // An axis missing on one map's plane can be just height on another one.
        if let Some(raw) = position.filter(|raw| leases.any(|demand| demand.takes(*raw))) {
            let at = self.frame.as_ref().and_then(|frame| Some(frame.to_map(placed(frame, raw)?.0)));
            match at {
                Some(at) => self.heading.track(at, Instant::now()),
                None => self.heading = Heading::default(),
            }
            (self.last, self.failures) = (Some(raw), 0);
            cx.emit(Tracked::Fix);
            return every;
        }
        self.failures += 1;
        if self.failures == GIVE_UP {
            log::warn!("nobody tells where the player is");
            self.heading = Heading::default();
            self.waiting.clear();
            cx.emit(Tracked::Lost);
        }
        (every * 2u32.saturating_pow(self.failures)).min(SLOWEST)
    }
}

/// The plane's two axes must be numbers; a height the trainer does not tell is 0 (many trainers send none). With
/// whether it was told.
fn placed(frame: &Frame, mut position: [f64; 3]) -> Option<([f64; 3], bool)> {
    let up = frame.axes[2];
    let told = position[up].is_finite();
    if !told {
        position[up] = 0.;
    }
    let at = frame.to_map(position);
    let on = at.x.is_finite() && at.y.is_finite();
    if !on {
        log::debug!("player position off the map's axes");
    }
    on.then_some((position, told))
}

#[cfg(test)]
mod tests {
    use model::{Frame, Point};

    use super::{Tracker, placed};

    #[test]
    fn a_live_landing_requires_a_complete_latest_fix_even_while_the_map_keeps_drawing() {
        let mut tracker = Tracker::eye();
        tracker.last = Some([1., 2., 3.]);
        assert_eq!(tracker.current_position(), None);
        tracker.asking = true;
        assert_eq!(tracker.current_position(), tracker.last);
        tracker.failures = 1;
        assert_eq!(tracker.place(), tracker.last);
        assert_eq!(tracker.current_position(), None);
        tracker.failures = 0;
        tracker.last = Some([1., f64::NAN, 3.]);
        assert_eq!(tracker.current_position(), None);
    }

    #[test]
    fn a_missing_axis_can_be_height_only_on_the_second_plane() {
        let primary = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1., -1.));
        let secondary = Frame { axes: [0, 2, 1], ..primary.clone() };
        let raw = [1., f64::NAN, 2.];
        assert_eq!(placed(&primary, raw), None);
        assert_eq!(placed(&secondary, raw), Some(([1., 0., 2.], false)));
    }

    #[test]
    fn a_missing_height_is_zero_and_a_missing_plane_axis_no_fix() {
        let frame = Frame::straight([0, 2, 1], Point { x: 0.5, y: 0.5 }, (1e-4, -1e-4));
        assert_eq!(placed(&frame, [1., f64::NAN, 2.]), Some(([1., 0., 2.], false)));
        assert_eq!(placed(&frame, [1., 5., 2.]), Some(([1., 5., 2.], true)));
        assert_eq!(placed(&frame, [1., 3., f64::NAN]), None);
    }
}
