//! A device probe, independent of the browser and of the desktop board.

extern crate gpui as gpui_kit;

#[path = "../../../../crates/shell/src/map/stage/camera.rs"]
pub mod camera;
#[path = "../../fixture.rs"]
mod fixture;
#[path = "../../../../crates/shell/src/map/stage/label.rs"]
mod label;
mod marks;
mod tiles;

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

impl gpui::EventEmitter<TilesSettled> for Stage {}

struct PaintLook {
    font: Font,
    shadow: Hsla,
}

pub struct Stage {
    camera: Camera,
    bounds: Bounds<Pixels>,
    drag: Option<Pixel>,
    pinch: Option<Pixel>,
    tiles: Tiles,
    jobs: Option<Vec<gpui::Task<()>>>,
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

impl Stage {
    pub fn new(whole: bool, load: Load, cx: &App) -> Self {
        Self {
            camera: Camera::new(Point { x: 0.5, y: 0.5 }, 4608., 0.),
            bounds: Bounds::default(),
            drag: None,
            pinch: None,
            tiles: Tiles::new(whole),
            jobs: Some(Vec::new()),
            load,
            marks: Marks::new(cx),
            stats: Stats::default(),
        }
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// The previous frame still holds the stage when its host changes screens.
    pub fn leave(&mut self, window: &mut Window) {
        self.jobs = None;
        for image in self.tiles.images().chain(self.marks.images()) {
            let _ = window.drop_image(image.clone());
        }
    }

    fn scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.pinch.is_some() {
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
        if self.jobs.is_none() {
            return;
        }
        let at = pixel(event.position - self.bounds.origin);
        match event.phase {
            TouchPhase::Started => {
                self.drag = None;
                self.pinch = Some(at);
            }
            TouchPhase::Moved => {
                let from = self.pinch.replace(at).unwrap_or(at);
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

    fn touch(&mut self, event: &TouchDragEvent, window: &mut Window, cx: &mut Context<Self>) {
        let at = pixel(event.position);
        match event.phase {
            TouchPhase::Started => {
                // A normal touch scroll locks to the dominant axis.
                window.prevent_default();
                self.drag = Some(at);
            }
            TouchPhase::Moved | TouchPhase::Ended => {
                if let Some(from) = self.drag.take()
                    && from != at
                {
                    self.camera.pan((at.0 - from.0, at.1 - from.1));
                    cx.notify();
                }
                self.drag = (event.phase == TouchPhase::Moved).then_some(at);
            }
            TouchPhase::Cancelled => self.drag = None,
        }
    }

    fn moving(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.pressed_button != Some(MouseButton::Left) {
            self.drag = None;
            return;
        }
        let to = pixel(event.position);
        if let Some(from) = self.drag.replace(to) {
            if event.modifiers.control {
                self.camera.set_angle(self.camera.angle() + (to.0 - from.0) / 160.);
            } else {
                self.camera.pan((to.0 - from.0, to.1 - from.1));
            }
            cx.notify();
        }
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(jobs) = &mut self.jobs else { return };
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
                    stage.jobs.as_ref()?;
                    cx.notify();
                    stage.tiles.complete(key, bytes, &mut stage.stats)
                });
                if let Ok(Some(delay)) = retry {
                    cx.background_executor().timer(delay).await;
                    let _ = stage.update(cx, |stage, cx| {
                        if stage.jobs.is_some() && stage.tiles.wake(key, stage.stats.frames) {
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
            .on_pinch(cx.listener(Self::pinch))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|stage, event: &gpui::MouseDownEvent, _, _| stage.drag = Some(pixel(event.position))),
            )
            .on_mouse_move(cx.listener(Self::moving))
            .on_mouse_up(MouseButton::Left, cx.listener(|stage, _, _, _| stage.drag = None))
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        stage.update(cx, |stage, cx| stage.paint(bounds, window, cx));
                        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                            if phase == DispatchPhase::Bubble
                                && (event.phase != TouchPhase::Started || hitbox.is_hovered_at(event.start_position, window))
                            {
                                stage.update(cx, |stage, cx| stage.touch(event, window, cx));
                            }
                        });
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
    fn leaving_evicts_tiles_and_sprites_even_while_the_stage_is_retained(cx: &mut gpui::TestAppContext) {
        fn load(_: Tile) -> Pin<Box<dyn Future<Output = Option<Vec<u8>>>>> {
            Box::pin(async {
                let side = fixture::TILE;
                let mut bytes = Vec::new();
                image::codecs::jpeg::JpegEncoder::new(&mut bytes)
                    .encode(&vec![0; side * side * 3], side as u32, side as u32, image::ExtendedColorType::Rgb8)
                    .unwrap();
                Some(bytes)
            })
        }
        let (view, cx) = cx.add_window_view(|_, cx| Stage::new(false, load, cx));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let images = cx.update(|window, cx| {
            let stage = view.read(cx);
            assert!(stage.tiles.images().any(|image| window.has_image_atlas_entry(image)));
            assert!(stage.marks.images().any(|image| window.has_image_atlas_entry(image)));
            stage.tiles.images().chain(stage.marks.images()).cloned().collect::<Vec<_>>()
        });
        cx.update(|window, cx| {
            view.update(cx, |stage, _| stage.leave(window));
            window.draw(cx).clear(cx);
            assert!(images.iter().all(|image| !window.has_image_atlas_entry(image)));
        });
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
