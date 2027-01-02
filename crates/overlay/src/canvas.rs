//! A `Canvas` made of the SDK's overlay.

use std::{
    cell::RefCell,
    collections::BTreeMap,
    mem,
    sync::{
        Arc, Weak,
        mpsc::{Sender, channel},
    },
    time::Instant,
};

use anyhow::{Context, Result, anyhow};
use futures::{
    FutureExt, StreamExt,
    channel::{
        mpsc::{UnboundedSender, unbounded},
        oneshot,
    },
    future::{self, BoxFuture},
};
use model::{
    Body, Camera, Canvas, CanvasEvent, Cursor, Failure, FailureKind, Layers, Projected, ProjectedBody, Projection, Rect, Scene, Sight,
    Surface, Texture, World, WorldAim, WorldDistance, WorldMark,
};
use overlay_sdk::{Aim, Distance, Dll, Error, Event, Fence, InputEvent, Layer, Mark, Overlay, Shape, Shared, Sprite, Start};
use parking_lot::Mutex;

use crate::models;

/// Blocking. `load` brings the DLL into the game, once the game is ours alone.
pub fn inside(pid: u32, dll: &str, shader: overlay_sdk::Shader, load: impl FnOnce() -> Result<()> + Send + 'static) -> Result<Canvas> {
    let (events, seen) = unbounded();
    let (answer, loaded) = channel();
    let open = Open::default();
    let load = {
        let answer = answer.clone();
        move || {
            let result = load();
            let done = result.is_ok();
            let _ = answer.send(result);
            done.then_some(()).ok_or("the DLL did not load")
        }
    };
    let overlay = Overlay::inside(pid, Dll::by(dll, load).shader(shader), teller(pid, events, answer, open.clone()))
        .context("start the overlay's thread")?;
    loaded.recv().context("the overlay's thread ended")??;
    Ok(Canvas { layers: Box::new(Shown { overlay, layers: RefCell::default(), open }), events: seen.boxed() })
}

#[derive(Default)]
struct PendingRequests {
    sights: Option<UnboundedSender<Sight>>,
    world: Weak<overlay_sdk::World>,
    // The SDK delivers Found on the same thread as picks, after switching to this world's scene.
    ready: bool,
    pick: Option<DepthPick>,
}

// SDK replies carry only the pixel. Drain the old reply before issuing the latest request, even at the same pixel.
struct DepthPick {
    active: [u32; 2],
    queued: Option<[u32; 2]>,
    reply: oneshot::Sender<Surface>,
}

impl PendingRequests {
    fn request(&mut self, at: [u32; 2], reply: oneshot::Sender<Surface>) -> bool {
        if !self.ready {
            return false;
        }
        if let Some(pick) = &mut self.pick {
            pick.queued = Some(at);
            pick.reply = reply;
            return false;
        }
        self.pick = Some(DepthPick { active: at, queued: None, reply });
        true
    }

    fn answer(&mut self, at: [u32; 2], surface: Surface) -> Option<[u32; 2]> {
        let mut pick = self.pick.take_if(|pick| pick.active == at)?;
        if pick.reply.is_canceled() {
            return None;
        }
        if let Some(next) = pick.queued.take() {
            pick.active = next;
            self.pick = Some(pick);
            return Some(next);
        }
        let _ = pick.reply.send(surface);
        None
    }
}

type Open = Arc<Mutex<PendingRequests>>;

/// The first GPU, which GPUI draws on.
const OURS: u64 = 0;

/// Of the GPU with this LUID, for the log.
fn name(luid: u64) -> String {
    // SAFETY: a plain query.
    let desc = overlay_gpu::adapter(luid).and_then(|gpu| Ok(unsafe { gpu.GetDesc() }?));
    desc.map_or_else(|_| "an unknown GPU".into(), |desc| String::from_utf16_lossy(&desc.Description).trim_end_matches('\0').to_owned())
}

/// Its own end ends `events`; one before the DLL loaded is the `answer`.
fn teller(pid: u32, events: UnboundedSender<CanvasEvent>, answer: Sender<Result<()>>, open: Open) -> impl FnMut(Event) + Send + 'static {
    let (started, mut ready, mut gpu) = (Instant::now(), false, 0);
    move |event| {
        let tell = |event| drop(events.unbounded_send(event));
        match event {
            Event::Frame { size: (width, height), adapter } => {
                if mem::replace(&mut gpu, adapter) != adapter {
                    let ours = overlay_gpu::adapter(OURS).and_then(|gpu| overlay_gpu::id_of(&gpu));
                    if ours.is_ok_and(|ours| ours != adapter) {
                        log::warn!("overlay: the game in process {pid} draws on {}, Impulse on {}", name(adapter), name(OURS));
                        return tell(CanvasEvent::OtherGpu);
                    }
                    log::info!("overlay: the game in process {pid} draws on {}, as Impulse does", name(adapter));
                }
                if !mem::replace(&mut ready, true) {
                    log::debug!("overlay: ours in process {pid} is ready in {} ms", started.elapsed().as_millis());
                    tell(CanvasEvent::Ready);
                }
                tell(CanvasEvent::Resized { width, height });
            }
            Event::Input { layer, event: InputEvent { message, wparam, lparam }, .. } => {
                tell(CanvasEvent::Input { layer: layer as u32, message, wparam: wparam as usize, lparam: lparam as isize });
            }
            Event::Closed(Err(error)) => {
                log::warn!("overlay: ours in process {pid} ended: {error}");
                let kind = if error == Error::Gone { FailureKind::GameExited } else { FailureKind::Refused };
                let _ = answer.send(Err(anyhow!(error).context(Failure::new(kind))));
            }
            Event::Sight(sight) => {
                let mut requests = open.lock();
                requests.ready |= matches!(sight, overlay_sdk::Sight::Found);
                if let Some(sights) = &requests.sights {
                    let _ = sights.unbounded_send(seen(sight));
                }
            }
            Event::Picked { at, pick } => {
                let mut requests = open.lock();
                if let Some(next) = requests.answer(at, picked(pick))
                    && let Some(world) = requests.world.upgrade()
                {
                    world.pick(next);
                }
            }
            Event::Interactive(_) | Event::Closed(Ok(())) => {}
        }
    }
}

struct Shown {
    overlay: Overlay,
    /// A higher one lies in front.
    layers: RefCell<BTreeMap<u32, Layer>>,
    open: Open,
}

impl Shown {
    fn with(&self, layer: u32, act: impl FnOnce(&Layer)) {
        act(self.layers.borrow_mut().entry(layer).or_insert_with(|| {
            let layer = self.overlay.layer(layer as i32);
            layer.input(false);
            layer
        }));
    }
}

impl Layers for Shown {
    fn show(&self, layer: u32, Rect { x, y, .. }: Rect, Texture { handle, width, height, ready, .. }: Texture) {
        let ready = ready.map(|model::Fence { handle, value }| Fence { handle, value });
        let texture = overlay_sdk::Texture { shared: Shared { handle, width, height }, ready };
        self.with(layer, |layer| layer.show([x, y], texture));
    }

    fn hide(&self, layer: u32) {
        if let Some(layer) = self.layers.borrow().get(&layer) {
            layer.hide();
        }
    }

    fn interact(&self, layer: u32, on: bool) {
        self.with(layer, |layer| layer.input(on));
    }

    fn block(&self, on: bool) {
        self.overlay.interactive(on);
    }

    fn hide_button(&self, button: u8) {
        self.overlay.hide_button(button);
    }

    fn cursor(&self, layer: u32, cursor: Cursor) {
        self.with(layer, |layer| layer.cursor(shape(cursor)));
    }

    fn world(&self, known: &[String], now: bool) -> Result<World, Failure> {
        let (tell, sights) = unbounded();
        let mut requests = self.open.lock();
        let world = Arc::new(opened(&self.overlay, known, now).map_err(Failure::from)?);
        *requests = PendingRequests { sights: Some(tell), world: Arc::downgrade(&world), ..Default::default() };
        Ok(World { scene: Box::new(SdkScene { world, over: None, open: Some(self.open.clone()) }), sights: sights.boxed() })
    }
}

fn opened(overlay: &Overlay, known: &[String], now: bool) -> Result<overlay_sdk::World> {
    // A way another build wrote may read as none.
    let known = known.iter().filter_map(|path| path.parse().ok()).collect();
    overlay.world(known, if now { Start::Now } else { Start::InPlay }).context("open the game's world")
}

/// `sights` end with the window.
pub fn over(pid: u32, known: &[String], now: bool) -> Result<World> {
    let (tell, sights) = unbounded();
    let heard = move |event| match event {
        Event::Sight(sight) => drop(tell.unbounded_send(seen(sight))),
        Event::Closed(Err(error)) => log::warn!("overlay: ours over process {pid} ended: {error}"),
        _ => {}
    };
    let overlay = Overlay::over(pid, heard).context("start the overlay's thread")?;
    let world = Arc::new(opened(&overlay, known, now)?);
    Ok(World { scene: Box::new(SdkScene { world, over: Some(overlay), open: None }), sights: sights.boxed() })
}

struct SdkScene {
    world: Arc<overlay_sdk::World>,
    // Its window lasts as long.
    over: Option<Overlay>,
    // `None` over the game, where nobody has its depth.
    open: Option<Open>,
}

impl Drop for SdkScene {
    fn drop(&mut self) {
        let Some(open) = &self.open else { return };
        let mut requests = open.lock();
        // Opening a replacement can precede the old scene's drop.
        if requests.world.as_ptr() == Arc::as_ptr(&self.world) {
            *requests = PendingRequests::default();
        }
    }
}

impl Scene for SdkScene {
    fn atlas(&self, size: (u32, u32), bgra: Vec<u8>) {
        self.world.atlas(size, bgra);
    }

    fn show(&self, marks: Vec<WorldMark>, body: Option<Body>) {
        let parts =
            |WorldMark { at, sprite, slack, stand }| models::parts(stand).map(move |stand| Mark { at, sprite: cut(sprite), slack, stand });
        let shape = body.map_or_else(Shape::default, |body| {
            let mut shape = models::model(body, self.frame().unwrap_or_default().1).0;
            if body.custom.is_some() {
                models::limit(&mut shape, marks.iter().filter(|m| matches!(m.stand, model::Stand::Body { .. })).count());
            }
            shape
        });
        self.world.stand(marks.into_iter().flat_map(parts).collect::<Vec<_>>(), shape);
    }

    fn dim(&self, share: f32) {
        self.world.dim(share);
    }

    fn bodies(&self) -> bool {
        self.world.draws_bodies()
    }

    fn aim(&self, aimed: Option<WorldAim>) {
        let told = |WorldDistance { ends, digits, from, scale }| Distance { ends: ends.map(cut), digits: digits.map(cut), from, scale };
        let aim = |WorldAim { at, edge, line, middle, distance, reach }| Aim {
            at,
            edge: cut(edge),
            line: cut(line),
            middle: cut(middle),
            distance: distance.map(told),
            reach,
        };
        self.world.aim(aimed.map(aim));
    }

    fn camera(&self) -> Option<Camera> {
        self.world.view().map(camera)
    }

    fn project(&self, points: &[[f32; 3]], body: Option<Body>) -> Option<Projection> {
        let view = self.world.view()?;
        let model = body.map(|b| models::model(b, self.frame().unwrap_or_default().1));
        let stands = |at, [_, low]: [f32; 2]| {
            let (shape, reach) = model.as_ref()?;
            let [_, head] = view.body(at, shape)?;
            let head = view.pixel(head)?;
            let tall = (low - head[1]).max(0.);
            Some(ProjectedBody { head, tall, half: tall * reach / shape.top })
        };
        let point = |&at| {
            let pixel = view.pixel(at);
            Projected { pixel, body: pixel.and_then(|pixel| stands(at, pixel)) }
        };
        Some(Projection { camera: camera(view), focal: view.focal(), points: points.iter().map(point).collect() })
    }

    fn frame(&self) -> Option<(u32, u32)> {
        self.world.frame()
    }

    fn pick(&self, at: [u32; 2]) -> BoxFuture<'static, Surface> {
        let Some(open) = &self.open else { return future::ready(Surface::Unsupported).boxed() };
        let (tell, told) = oneshot::channel();
        let mut requests = open.lock();
        if requests.world.as_ptr() != Arc::as_ptr(&self.world) {
            return future::ready(Surface::Nothing).boxed();
        }
        if requests.request(at, tell) {
            self.world.pick(at);
        }
        told.map(|told| told.unwrap_or(Surface::Nothing)).boxed()
    }

    fn hide_from_capture(&self, on: bool) {
        if let Some(over) = &self.over {
            over.hide_from_capture(on);
        }
    }
}

fn camera(overlay_sdk::View { at, forward, right, up, near, .. }: overlay_sdk::View) -> Camera {
    Camera { at, forward, right, up, near }
}

fn cut(model::Sprite { corner, size, anchor }: model::Sprite) -> Sprite {
    Sprite { corner, size, anchor }
}

fn seen(sight: overlay_sdk::Sight) -> Sight {
    use overlay_sdk::Sight as Told;
    match sight {
        Told::Turn => Sight::Turn,
        Told::Found => Sight::Found,
        Told::Paths(paths) => Sight::Paths(paths.iter().map(ToString::to_string).collect()),
        Told::Lost => Sight::Lost,
        Told::Unfound => Sight::Unfound,
    }
}

fn picked(pick: overlay_sdk::Pick) -> Surface {
    use overlay_sdk::Pick as Told;
    match pick {
        Told::Point(at) => Surface::Point(at),
        Told::Sky => Surface::Nothing,
        Told::Missed(why) => {
            log::debug!("overlay: no point under the pixel: {why}");
            Surface::Nothing
        }
        Told::Unsupported => Surface::Unsupported,
    }
}

fn shape(cursor: Cursor) -> overlay_sdk::Cursor {
    use overlay_sdk::Cursor as Shape;
    match cursor {
        Cursor::Arrow => Shape::Arrow,
        Cursor::Text => Shape::Text,
        Cursor::Cross => Shape::Cross,
        Cursor::Hand => Shape::Hand,
        Cursor::ResizeLeftRight => Shape::ResizeLeftRight,
        Cursor::ResizeUpDown => Shape::ResizeUpDown,
        Cursor::ResizeFalling => Shape::ResizeFalling,
        Cursor::ResizeRising => Shape::ResizeRising,
        Cursor::NotAllowed => Shape::NotAllowed,
    }
}

#[cfg(test)]
#[test]
fn a_game_on_another_gpu_never_gets_ready() {
    let ours = overlay_gpu::adapter(OURS).and_then(|gpu| overlay_gpu::id_of(&gpu)).expect("a GPU");
    let heard = |adapter| {
        let ((events, seen), (answer, _loaded)) = (unbounded(), channel());
        let mut tell = teller(1, events, answer, Open::default());
        tell(Event::Frame { size: (8, 4), adapter });
        drop(tell);
        futures::executor::block_on(seen.collect::<Vec<_>>())
    };
    assert_eq!(heard(ours ^ 1), [CanvasEvent::OtherGpu]);
    assert_eq!(heard(ours), [CanvasEvent::Ready, CanvasEvent::Resized { width: 8, height: 4 }]);
}

#[test]
fn a_delayed_probe_cannot_place_a_pin_at_the_same_pixel() {
    let mut requests = PendingRequests { ready: true, ..Default::default() };
    let at = [50, 80];
    let (probe, mut first) = oneshot::channel();
    let (place, mut last) = oneshot::channel();
    assert!(requests.request(at, probe));
    assert!(!requests.request(at, place));
    assert!(first.try_recv().is_err());
    assert_eq!(requests.answer(at, Surface::Point([1.; 3])), Some(at));
    assert_eq!(last.try_recv(), Ok(None));
    assert_eq!(requests.answer(at, Surface::Point([2.; 3])), None);
    assert_eq!(last.try_recv(), Ok(Some(Surface::Point([2.; 3]))));
}

#[test]
fn a_reopened_scene_ignores_depth_until_its_camera_is_found() {
    let open = Open::default();
    let mut tell = teller(1, unbounded().0, channel().0, open.clone());
    let at = [4, 2];
    tell(Event::Sight(overlay_sdk::Sight::Found));
    let (old, mut cancelled) = oneshot::channel();
    assert!(open.lock().request(at, old));
    *open.lock() = PendingRequests::default();
    assert!(cancelled.try_recv().is_err());
    assert!(!open.lock().request(at, oneshot::channel().0));
    tell(Event::Picked { at, pick: overlay_sdk::Pick::Point([1.; 3]) });
    tell(Event::Sight(overlay_sdk::Sight::Found));
    let (next, mut answer) = oneshot::channel();
    assert!(open.lock().request(at, next));
    tell(Event::Picked { at, pick: overlay_sdk::Pick::Point([2.; 3]) });
    assert_eq!(answer.try_recv(), Ok(Some(Surface::Point([2.; 3]))));
}

#[test]
fn a_timeout_drops_the_queued_pick_but_not_the_next_one() {
    let mut requests = PendingRequests { ready: true, ..Default::default() };
    assert!(requests.request([1, 2], oneshot::channel().0));
    assert!(!requests.request([3, 4], oneshot::channel().0));
    assert_eq!(requests.answer([1, 2], Surface::Nothing), None);
    assert!(requests.request([3, 4], oneshot::channel().0));
}

#[cfg(test)]
#[test]
fn an_answer_goes_to_the_question_about_its_pixel() {
    let ((events, _seen), (answer, _loaded)) = (unbounded(), channel());
    let (asked, mut told) = oneshot::channel();
    let open = Open::default();
    let mut tell = teller(1, events, answer, open.clone());
    tell(Event::Sight(overlay_sdk::Sight::Found));
    assert!(open.lock().request([4, 2], asked));
    tell(Event::Picked { at: [0, 0], pick: overlay_sdk::Pick::Sky });
    assert_eq!(told.try_recv(), Ok(None));
    tell(Event::Picked { at: [4, 2], pick: overlay_sdk::Pick::Point([1., 2., 3.]) });
    assert_eq!(told.try_recv(), Ok(Some(Surface::Point([1., 2., 3.]))));
}
