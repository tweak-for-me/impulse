//! A device probe, independent of the browser and of the desktop board.

extern crate gpui as gpui_kit;

#[path = "../../../../crates/shell/src/map/stage/camera.rs"]
pub mod camera;
#[path = "../../fixture.rs"]
mod fixture;
#[path = "../../../../crates/shell/src/map/stage/label.rs"]
mod label;
#[allow(dead_code)] // No hover or picture pins on the touch fixture.
#[path = "../../../../crates/shell/src/map/markers/symbol.rs"]
mod markers;
mod marks;
#[path = "../../../../crates/shell/src/map/stage/pins.rs"]
mod pins;
mod tiles;

pub use markers::MarkerPalette;
pub use marks::Card;

use std::{future::Future, pin::Pin};

use gpui::{
    App, Bounds, Context, DispatchPhase, Font, Hsla, MouseButton, MouseMoveEvent, PinchEvent, Pixels, ScrollDelta, ScrollEvent,
    ScrollSource, TouchDragEvent, TouchPhase, Window, canvas, div, font, prelude::*, rgb,
};
use model::Point;
use serde::Serialize;

use camera::{Camera, Pixel};
pub use fixture::Tile;
use marks::Marks;
use tiles::Tiles;

pub type Load = fn(Tile) -> Pin<Box<dyn Future<Output = Option<Vec<u8>>>>>;

#[derive(Clone, Copy, Default, Serialize)]
pub struct Stats {
    frames: u32,
    span: f64,
    x: f64,
    y: f64,
    angle: f64,
    pinches: u32,
    pin: Option<Pixel>,
    cluster: Option<Pixel>,
    candidates: usize,
    markers: usize,
    pending: usize,
    loading: usize,
    failed: usize,
    errors: usize,
    retries: usize,
    cached: usize,
    decoded: usize,
    decode_ms: f64,
    pad_ms: f64,
    paint_ms: f64,
}

pub struct TilesSettled;
pub struct CardChanged;

impl gpui::EventEmitter<TilesSettled> for Stage {}
impl gpui::EventEmitter<CardChanged> for Stage {}

#[derive(Clone, Copy)]
pub enum Action {
    Found,
    Track,
    Close,
}

struct PaintLook {
    font: Font,
    shadow: Hsla,
    palette: MarkerPalette,
    count_size: Pixels,
}

struct Drag {
    last: Pixel,
    moved: bool,
}

impl Drag {
    fn new(last: Pixel) -> Self {
        Self { last, moved: false }
    }

    fn step(&mut self, at: Pixel) -> Option<Pixel> {
        let by = (at.0 - self.last.0, at.1 - self.last.1);
        self.moved |= by.0.hypot(by.1) >= 8.;
        if !self.moved || self.last == at {
            return None;
        }
        self.last = at;
        Some(by)
    }
}

pub struct Stage {
    camera: Camera,
    bounds: Bounds<Pixels>,
    bottom: f64,
    drag: Option<Drag>,
    map_touch: bool,
    pinch: Option<Pixel>,
    tiles: Tiles,
    jobs: Vec<gpui::Task<()>>,
    load: Load,
    marks: Marks,
    stats: Stats,
}

fn pixel(at: gpui::Point<Pixels>) -> Pixel {
    (f32::from(at.x).into(), f32::from(at.y).into())
}

fn area(bounds: Bounds<Pixels>) -> Pixel {
    (f32::from(bounds.size.width).into(), f32::from(bounds.size.height).into())
}

fn transform(camera: &mut Camera, size: Pixel, from: Pixel, to: Pixel, scale: f64, turn: f64) {
    let focus = camera.to_plane(from, size);
    camera.span = (camera.span * scale).clamp(512., 16384.);
    camera.set_angle(camera.angle() + turn);
    let at = camera.to_view(focus, size);
    camera.pan((to.0 - at.0, to.1 - at.1));
}

fn reveal(camera: &mut Camera, pin: Point, size: Pixel, drawer: f64) {
    let bottom = (size.1 - drawer - 32.).max(70.);
    let tip = camera.to_view(pin, size);
    camera.pan((0., tip.1.clamp(70., bottom) - tip.1));
    // A rotated edge can absorb one axis of the pan and move the pin sideways.
    let (x, y) = camera.to_view(pin, size);
    if x < 0. || x > size.0 || y < 50. || y > bottom + 1. {
        camera.center = pin;
        camera.pan((0., (bottom + 50. - size.1) / 2.));
    }
}

impl Stage {
    pub fn new(whole: bool, load: Load, palette: MarkerPalette, bottom: f32, cx: &App) -> Self {
        Self {
            camera: Camera::new(Point { x: 0.5, y: 0.5 }, 4608., 0.),
            bounds: Bounds::default(),
            bottom: bottom.into(),
            drag: None,
            map_touch: false,
            pinch: None,
            tiles: Tiles::new(whole),
            jobs: Vec::new(),
            load,
            marks: Marks::new(palette, cx),
            stats: Stats::default(),
        }
    }

    pub fn stats(&self) -> Stats {
        Stats { pin: self.marks.sample(false), cluster: self.marks.sample(true), ..self.stats }
    }

    pub fn card(&self) -> Option<Card> {
        self.marks.card()
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) -> bool {
        if self.marks.selected.take().is_none() {
            return false;
        }
        cx.emit(CardChanged);
        cx.notify();
        true
    }

    pub fn act(&mut self, id: &str, action: Action, cx: &mut Context<Self>) {
        let Some(pin) = self.marks.selected.filter(|&slot| self.marks.id(slot) == id) else { return };
        match action {
            Action::Found => self.marks.toggle_found(pin),
            Action::Track => self.marks.tracked = (self.marks.tracked != Some(pin)).then_some(pin),
            Action::Close => {
                self.dismiss(cx);
                return;
            }
        }
        cx.emit(CardChanged);
        cx.notify();
    }

    fn tap(&mut self, at: Pixel, cx: &mut Context<Self>) {
        let size = area(self.bounds);
        let Some(marker) = self.marks.hit(at) else {
            self.dismiss(cx);
            return;
        };
        if marker.count > 1 {
            self.dismiss(cx);
            let tip = self.camera.to_view(marker.at, size);
            transform(&mut self.camera, size, tip, (size.0 / 2., size.1 / 2.), 2., 0.);
        } else {
            self.marks.selected = Some(marker.pin);
            reveal(&mut self.camera, marker.at, size, self.bottom);
            cx.emit(CardChanged);
        }
        cx.notify();
    }

    fn scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.pinch.is_some() || (event.source == ScrollSource::Touch && !self.map_touch) {
            return;
        }
        let (x, y) = match event.delta {
            ScrollDelta::Pixels(by) => pixel(by),
            ScrollDelta::Lines(by) => (f64::from(by.x) * 40., f64::from(by.y) * 40.),
        };
        if event.source == ScrollSource::Touch {
            self.camera.pan((x, y));
        } else {
            let at = pixel(event.position - self.bounds.origin);
            transform(&mut self.camera, area(self.bounds), at, at, 2f64.powf((y / 400.).clamp(-2., 2.)), 0.);
        }
        cx.notify();
    }

    fn pinch(&mut self, event: &PinchEvent, _: &mut Window, cx: &mut Context<Self>) {
        let at = pixel(event.position - self.bounds.origin);
        match event.phase {
            TouchPhase::Started => {
                self.drag = None;
                self.pinch = Some(at);
            }
            TouchPhase::Moved => {
                let Some(from) = self.pinch else { return };
                self.pinch = Some(at);
                #[cfg(target_arch = "wasm32")]
                let turn = f64::from(event.rotation);
                #[cfg(not(target_arch = "wasm32"))]
                let turn = 0.;
                transform(&mut self.camera, area(self.bounds), from, at, 1. + f64::from(event.delta), turn);
                self.stats.pinches += 1;
                cx.notify();
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.pinch = None,
        }
    }

    fn drag(&mut self, at: gpui::Point<Pixels>, phase: TouchPhase, turn: bool, cx: &mut Context<Self>) {
        let at = pixel(at - self.bounds.origin);
        match phase {
            TouchPhase::Started => self.drag = Some(Drag::new(at)),
            TouchPhase::Cancelled => self.drag = None,
            TouchPhase::Moved | TouchPhase::Ended => {
                let Some(mut drag) = self.drag.take() else { return };
                if let Some(by) = drag.step(at) {
                    if turn {
                        self.camera.set_angle(self.camera.angle() + by.0 / 160.);
                    } else {
                        self.camera.pan(by);
                    }
                    cx.notify();
                }
                if phase == TouchPhase::Moved {
                    self.drag = Some(drag);
                } else if !drag.moved {
                    self.tap(at, cx);
                }
            }
        }
    }

    fn listen(stage: gpui::Entity<Self>, hit: gpui::Hitbox, window: &mut Window) {
        let touch = stage.clone();
        let canvas = hit.clone();
        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && event.phase == TouchPhase::Started {
                // A second contact cancels the drag before offering the pinch.
                let owned = canvas.is_hovered_at(event.start_position, window);
                touch.update(cx, |stage, _| stage.map_touch = owned);
            } else if phase == DispatchPhase::Bubble && touch.read(cx).map_touch {
                if event.phase == TouchPhase::Started {
                    // A normal touch scroll locks to the dominant axis.
                    window.prevent_default();
                }
                touch.update(cx, |stage, cx| stage.drag(event.position, event.phase, false, cx));
            }
        });
        let pinch = stage.clone();
        window.on_mouse_event(move |event: &PinchEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            pinch.update(cx, |stage, cx| {
                if event.phase == TouchPhase::Started && (!stage.map_touch || !hit.is_hovered_at(event.position, window)) {
                    stage.map_touch = false;
                    return;
                }
                stage.pinch(event, window, cx);
            });
        });
        let moving = stage.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && !window.last_input_was_touch() && moving.read(cx).drag.is_some() {
                let step = if event.pressed_button == Some(MouseButton::Left) { TouchPhase::Moved } else { TouchPhase::Cancelled };
                moving.update(cx, |stage, cx| stage.drag(event.position, step, event.modifiers.control, cx));
            }
        });
        window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left && !window.last_input_was_touch() {
                stage.update(cx, |stage, cx| stage.drag(event.position, TouchPhase::Ended, event.modifiers.control, cx));
            }
        });
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let jobs = &mut self.jobs;
        self.bounds = bounds;
        let stats = &mut self.stats;
        let failed = stats.failed > 0;
        let loading = stats.pending + stats.loading > 0;
        stats.frames += 1;
        stats.x = self.camera.center.x;
        stats.y = self.camera.center.y;
        stats.span = self.camera.span;
        stats.angle = self.camera.angle();
        let load = self.load;
        self.tiles.paint(self.camera, bounds, stats, window, |key| {
            jobs.retain(|job| !job.is_ready());
            jobs.push(cx.spawn(async move |stage, cx| {
                let bytes = load(key).await;
                let retry = stage.update(cx, |stage, cx| {
                    cx.notify();
                    stage.tiles.complete(key, bytes, &mut stage.stats)
                });
                if let Ok(Some(delay)) = retry {
                    cx.background_executor().timer(delay).await;
                    let _ = stage.update(cx, |stage, cx| {
                        if stage.tiles.wake(key, stage.stats.frames) {
                            cx.notify();
                        }
                    });
                }
            }));
        });
        self.marks.paint(self.camera, bounds, stats, window, cx);
        let recovered = (failed || loading) && stats.failed + stats.pending + stats.loading == 0;
        if (!failed && stats.failed > 0) || recovered {
            cx.emit(TilesSettled);
        }
    }
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stage = cx.entity();
        div()
            .size_full()
            .bg(rgb(0x11282e))
            .on_scroll(cx.listener(Self::scroll))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|stage, event: &gpui::MouseDownEvent, window, cx| {
                    if !window.last_input_was_touch() {
                        stage.drag(event.position, TouchPhase::Started, false, cx);
                    }
                }),
            )
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        stage.update(cx, |stage, cx| stage.paint(bounds, window, cx));
                        Self::listen(stage, hitbox, window);
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_tap_before_redraw_picks_the_last_painted_pin(cx: &mut gpui::TestAppContext) {
        let palette = MarkerPalette { accent: 0xffaa33, dark: 0x071d23, light: 0xffffff };
        let (view, cx) = cx.add_window_view(|_, cx| Stage::new(false, |_| Box::pin(async { None }), palette, 218., cx));
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            view.update(cx, |stage, cx| {
                let at = stage.stats().pin.unwrap();
                let expected = stage.marks.hit(at).unwrap().pin;
                stage.camera.span *= 2.;
                stage.tap(at, cx);
                assert_eq!(stage.marks.selected, Some(expected));
                stage.act("stale", Action::Close, cx);
                assert_eq!(stage.marks.selected, Some(expected));
            });
        });
    }

    #[test]
    fn a_rotated_edge_does_not_hide_the_selected_pin_behind_the_drawer() {
        let mut camera = Camera::new(Point { x: 1., y: 0.2286024 }, 16384., std::f64::consts::FRAC_PI_4);
        let size = (844., 390.);
        let pin = camera.to_plane((232., 350.), size);
        reveal(&mut camera, pin, size, 218.);
        let (x, y) = camera.to_view(pin, size);
        assert!(x > 20. && x < 824. && (50. ..162.).contains(&y), "tip ({x}, {y})");
    }

    #[test]
    fn moving_centroid_owns_the_same_world_point_through_rotation_and_zoom_limits() {
        let mut camera = Camera::new(Point { x: 0.5, y: 0.5 }, 4608., -0.3);
        let size = (390., 844.);
        let from = (120., 418.);
        let to = (251., 311.);
        let focus = camera.to_plane(from, size);
        transform(&mut camera, size, from, to, 10., 1.2);
        let actual = camera.to_view(focus, size);
        assert!((actual.0 - to.0).hypot(actual.1 - to.1) < 1e-8);
        assert_eq!(camera.span, 16384.);
    }
}
