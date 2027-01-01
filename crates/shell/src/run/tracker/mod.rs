//! One display position per coordinate system. A trainer map can follow a calibrated camera without changing its leases.

use std::{
    rc::{Rc, Weak},
    sync::Arc,
    time::{Duration, Instant},
};

use client::{
    camera::plausible,
    map::heading::{Bearing, Heading, arc},
};
use futures::channel::oneshot;
use gpui_kit::{Context, EventEmitter, Task};
use model::{Camera, Frame, Session};

const GIVE_UP: u32 = 3;
const SLOWEST: Duration = Duration::from_secs(3);
const RETRY: Duration = Duration::from_millis(250);
// Radians: a camera that sways turns nobody.
const TURN: f64 = 0.01;

#[derive(Clone, Copy, PartialEq)]
pub struct Fix {
    pub position: [f64; 3],
    pub bearing: Option<Bearing>,
    /// The height was told; else it is 0.
    pub height: bool,
    /// A camera estimate is not a trainer coordinate for a teleport.
    pub camera: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample {
    at: [f64; 3],
    camera: bool,
}

impl Sample {
    fn trainer(at: [f64; 3]) -> Self {
        Self { at, camera: false }
    }

    fn camera(camera: Camera) -> Self {
        Self { at: camera.at.map(f64::from), camera: true }
    }

    fn on(self, frame: &Frame) -> Option<Fix> {
        let (position, height) = placed(frame, self.at)?;
        Some(Fix { position, height, bearing: None, camera: self.camera })
    }
}

enum Waiting {
    Pin(oneshot::Sender<Fix>, Frame),
    Position(oneshot::Sender<[f64; 3]>),
}

/// Only actual replies can teach the camera how the two worlds line up.
pub struct TrainerFix(pub [f64; 3]);

pub struct Turned;

pub enum Tracked {
    Fix,
    Lost,
}

pub struct Lease {
    _demand: Rc<Demand>,
}

struct Demand {
    every: Duration,
    frame: Option<Frame>,
    secondary: bool,
}

impl Demand {
    fn takes(&self, place: [f64; 3]) -> bool {
        self.frame.as_ref().is_none_or(|frame| placed(frame, place).is_some())
    }
}

pub struct Tracker {
    session: Option<Arc<dyn Session>>,
    camera: Option<Camera>,
    prefer_trainer: bool,
    detached: bool,
    frame: Option<Frame>,
    heading: Heading,
    look: Option<[f64; 3]>,
    last: Option<Sample>,
    leases: Vec<Weak<Demand>>,
    waiting: Vec<Waiting>,
    asking: bool,
    // While a trainer request is in flight, the camera can keep the display moving.
    camera_due: Option<Instant>,
    failures: u32,
    _asks: Task<()>,
}

impl EventEmitter<Tracked> for Tracker {}
impl EventEmitter<Turned> for Tracker {}
impl EventEmitter<TrainerFix> for Tracker {}

impl Tracker {
    pub fn new(session: Arc<dyn Session>) -> Self {
        Self { session: Some(session), ..Self::eye() }
    }

    pub fn eye() -> Self {
        Self {
            session: None,
            camera: None,
            prefer_trainer: false,
            detached: false,
            frame: None,
            heading: Heading::default(),
            look: None,
            last: None,
            leases: Vec::new(),
            waiting: Vec::new(),
            asking: false,
            camera_due: None,
            failures: 0,
            _asks: Task::ready(()),
        }
    }

    /// Another primary frame starts the heading over. A rate change applies after the wait under way.
    pub fn lease(&mut self, every: Duration, frame: Option<&Frame>, secondary: bool, cx: &mut Context<Self>) -> Lease {
        let demand = Rc::new(Demand { every, frame: frame.cloned(), secondary });
        self.leases.push(Rc::downgrade(&demand));
        self.choose_frame();
        if !self.asking {
            self.ask(cx);
        }
        Lease { _demand: demand }
    }

    pub fn wanted(&self) -> bool {
        self.asking
    }

    /// A map waits for the camera to lie in the game at all.
    pub fn awaited(&self) -> bool {
        self.leases.iter().filter_map(Weak::upgrade).any(|demand| demand.frame.is_none() && !demand.secondary)
    }

    pub fn lost(&self) -> bool {
        self.failures >= GIVE_UP
    }

    pub fn follows_camera(&self) -> Option<bool> {
        (self.asking && !self.lost()).then_some(self.last?.camera)
    }

    /// No grace period after a missed fix, and never use the camera's height.
    pub fn current_position(&self) -> Option<[f64; 3]> {
        let last = self.last.filter(|last| self.asking && !last.camera && self.failures == 0)?;
        self.checked(Some(last.at)).filter(|at| at.iter().all(|v| v.is_finite()))
    }

    pub fn on(&self, frame: &Frame) -> Option<Fix> {
        let fix = self.last.filter(|_| !self.lost())?.on(frame)?;
        Some(Fix { bearing: self.bearing(frame), ..fix })
    }

    pub fn bearing(&self, frame: &Frame) -> Option<Bearing> {
        let looks = self.look.and_then(|way| frame.bearing(way)).map(|angle| Bearing { angle, fresh: true });
        looks.or_else(|| self.heading.bearing(Instant::now()).filter(|_| self.uses(frame)))
    }

    /// The position and heading here are already in this tracker's coordinates.
    pub fn saw(&mut self, camera: Option<Camera>, prefer_trainer: bool, cx: &mut Context<Self>) {
        let camera = camera.filter(|camera| camera.at.into_iter().all(f32::is_finite));
        let prefer_trainer = prefer_trainer && self.session.is_some();
        let changed = self.camera.is_some() != camera.is_some() || self.prefer_trainer != prefer_trainer;
        self.look(camera.map(|camera| camera.forward.map(f64::from)), cx);
        self.prefer_trainer = prefer_trainer;
        self.observe_camera(camera);
        if camera.is_none() && self.last.is_some_and(|last| last.camera) {
            self.last = None;
            cx.emit(Tracked::Lost);
            cx.notify();
        }
        if let Some(due) = &mut self.camera_due {
            if self.camera.is_some() && Instant::now() >= *due {
                *due = Instant::now() + RETRY;
                self.display(None, RETRY, cx);
            }
        } else if changed && self.asking {
            self.ask(cx);
        }
    }

    pub fn camera(&self) -> Option<Camera> {
        self.camera
    }

    fn look(&mut self, way: Option<[f64; 3]>, cx: &mut Context<Self>) {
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

    /// On a trainer tracker, an explicit request always asks the trainer, even during camera tracking.
    pub fn next_fix(&mut self, frame: &Frame, cx: &mut Context<Self>) -> impl Future<Output = Option<Fix>> + use<> {
        let (sender, fix) = oneshot::channel();
        self.waiting.push(Waiting::Pin(sender, frame.clone()));
        self.request(fix, cx)
    }

    /// Teleports wait for all three trainer axes, even when the camera already has a fix.
    pub fn next_position(&mut self, cx: &mut Context<Self>) -> impl Future<Output = Option<[f64; 3]>> + use<> {
        let (sender, fix) = oneshot::channel();
        self.waiting.push(Waiting::Position(sender));
        self.request(fix, cx)
    }

    fn request<T>(&mut self, fix: oneshot::Receiver<T>, cx: &mut Context<Self>) -> impl Future<Output = Option<T>> + use<T> {
        if self.camera_due.is_none() {
            self.ask(cx);
        }
        let timeout = cx.background_executor().timer(Duration::from_secs(3));
        async move {
            match futures::future::select(fix, timeout).await {
                futures::future::Either::Left((Ok(fix), _)) => Some(fix),
                _ => None,
            }
        }
    }

    pub fn last(&self) -> Option<Fix> {
        self.on(self.frame.as_ref()?)
    }

    fn next(&mut self) -> Option<(Duration, bool)> {
        self.leases.retain(|lease| lease.strong_count() > 0);
        self.waiting.retain(|wait| match wait {
            Waiting::Pin(sender, _) => !sender.is_canceled(),
            Waiting::Position(sender) => !sender.is_canceled(),
        });
        self.choose_frame();
        let waited = (!self.waiting.is_empty()).then_some(RETRY);
        let every = self.leases.iter().filter_map(Weak::upgrade).map(|lease| lease.every).chain(waited).min()?;
        let ask = self.session.is_some() && self.needs_trainer();
        self.camera_due = ask.then(|| Instant::now() + RETRY);
        Some((every, ask))
    }

    fn needs_trainer(&self) -> bool {
        self.camera.is_none() || self.prefer_trainer || !self.waiting.is_empty()
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        if !self.asking {
            self.last = None;
            cx.notify();
        }
        self.asking = true;
        let session = self.session.clone();
        self._asks = cx.spawn(async move |tracker, cx| {
            while let Ok(Some((every, need))) = tracker.update(cx, |tracker, _| tracker.next()) {
                let reply = match session.as_ref().filter(|_| need) {
                    Some(session) => session.position().await.inspect_err(|e| log::debug!("player position: {e}")).ok(),
                    None => None,
                };
                let Ok(wait) = tracker.update(cx, |tracker, cx| tracker.answered(reply, every, cx)) else { return };
                cx.background_executor().timer(wait).await;
            }
            tracker
                .update(cx, |tracker, cx| {
                    tracker.asking = false;
                    cx.notify();
                })
                .ok();
        });
    }

    fn observe_camera(&mut self, camera: Option<Camera>) {
        // Only a cut in the camera itself can make a continuous trainer track more credible.
        self.detached = self.prefer_trainer
            && self.camera.zip(camera).is_some_and(|(old, new)| {
                (self.detached || !plausible(old.at.map(f64::from), Some(new)))
                    && self.last.is_some_and(|last| !last.camera && !plausible(last.at, Some(new)))
            });
        self.camera = camera;
    }

    fn checked(&self, reply: Option<[f64; 3]>) -> Option<[f64; 3]> {
        reply.filter(|&at| {
            if plausible(at, self.camera) {
                return true;
            }
            let Some((camera, last)) = self.camera.zip(self.last).filter(|(_, last)| self.detached && !last.camera) else { return false };
            plausible(at, Some(Camera { at: last.at.map(|x| x as f32), ..camera }))
        })
    }

    fn select(&self, trainer: Option<[f64; 3]>) -> Option<Sample> {
        let camera = self.camera.map(Sample::camera);
        let trainer = trainer.map(Sample::trainer);
        if self.prefer_trainer { trainer.or(camera) } else { camera.or(trainer) }
    }

    fn deliver(&mut self, trainer: Option<[f64; 3]>) {
        let complete = trainer.filter(|at| at.iter().all(|v| v.is_finite()));
        let ready = |wait: &mut Waiting| match wait {
            Waiting::Pin(_, _) => trainer.is_some() || self.camera.is_some(),
            Waiting::Position(_) => complete.is_some(),
        };
        for wait in self.waiting.extract_if(.., ready) {
            match wait {
                Waiting::Pin(sender, frame) => {
                    if let Some(fix) = requested(&frame, trainer, self.camera) {
                        let _ = sender.send(fix);
                    }
                }
                Waiting::Position(sender) => {
                    let _ = sender.send(complete.unwrap());
                }
            }
        }
    }

    fn answered(&mut self, reply: Option<[f64; 3]>, every: Duration, cx: &mut Context<Self>) -> Duration {
        self.camera_due = None;
        let trainer = self.checked(reply);
        if let Some(place) = trainer {
            cx.emit(TrainerFix(place));
        }
        self.deliver(trainer);
        self.display(trainer, every, cx)
    }

    fn display(&mut self, trainer: Option<[f64; 3]>, every: Duration, cx: &mut Context<Self>) -> Duration {
        let mut leases = self.leases.iter().filter_map(Weak::upgrade).peekable();
        if leases.peek().is_none() {
            return if self.waiting.is_empty() { every } else { RETRY };
        }
        let was = self.follows_camera();
        let trainer = trainer.filter(|&at| leases.any(|demand| demand.takes(at)));
        if let Some(sample) = self.select(trainer) {
            let at = self.frame.as_ref().and_then(|frame| Some(frame.to_map(sample.on(frame)?.position)));
            match at {
                Some(at) => self.heading.track(at, Instant::now()),
                None => self.heading = Heading::default(),
            }
            (self.last, self.failures) = (Some(sample), 0);
            if was != Some(sample.camera) {
                cx.notify();
            }
            cx.emit(Tracked::Fix);
            return if sample.camera && !self.prefer_trainer { every.min(RETRY) } else { every };
        }
        self.failures += 1;
        if self.failures == GIVE_UP {
            log::warn!("nobody tells where the player is");
            self.heading = Heading::default();
            cx.emit(Tracked::Lost);
            cx.notify();
        }
        (every * 2u32.saturating_pow(self.failures)).min(SLOWEST)
    }
}

// PIN HERE can still keep a plane point when the trainer is unavailable.
fn requested(frame: &Frame, trainer: Option<[f64; 3]>, camera: Option<Camera>) -> Option<Fix> {
    trainer.and_then(|at| Sample::trainer(at).on(frame)).or_else(|| Sample::camera(camera?).on(frame))
}

/// Only the height may be missing.
fn placed(frame: &Frame, mut position: [f64; 3]) -> Option<([f64; 3], bool)> {
    let up = frame.axes[2];
    let told = position[up].is_finite();
    if !told {
        position[up] = 0.;
    }
    let at = frame.to_map(position);
    (at.x.is_finite() && at.y.is_finite()).then_some((position, told))
}

#[cfg(test)]
mod tests;
