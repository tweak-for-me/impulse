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

use std::{cell::Cell, future::Future, pin::Pin, rc::Rc};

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
    load: Load,
    marks: Marks,
    stats: Rc<Cell<Stats>>,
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
    pub fn new(whole: bool, load: Load, stats: Rc<Cell<Stats>>, cx: &App) -> Self {
        Self {
            camera: Camera::new(Point { x: 0.5, y: 0.5 }, 4608., 0.),
            bounds: Bounds::default(),
            drag: None,
            pinch: None,
            tiles: Tiles::new(whole),
            load,
            marks: Marks::new(cx),
            stats,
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
                let mut stats = self.stats.get();
                stats.pinches += 1;
                self.stats.set(stats);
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
        self.bounds = bounds;
        let mut stats = self.stats.get();
        stats.frames += 1;
        stats.x = self.camera.center.x;
        stats.y = self.camera.center.y;
        stats.span = self.camera.span;
        stats.angle = self.camera.angle();
        let load = self.load;
        self.tiles.paint(self.camera, bounds, &mut stats, window, |key| {
            cx.spawn(async move |stage, cx| {
                let bytes = load(key).await;
                let retry = stage.update(cx, |stage, cx| {
                    let mut stats = stage.stats.get();
                    let retry = stage.tiles.complete(key, bytes, &mut stats);
                    stage.stats.set(stats);
                    cx.notify();
                    retry
                });
                if let Ok(Some(delay)) = retry {
                    cx.background_executor().timer(delay).await;
                    let _ = stage.update(cx, |stage, cx| {
                        if stage.tiles.wake(key, stage.stats.get().frames) {
                            cx.notify();
                        }
                    });
                }
            })
            .detach();
        });
        self.marks.paint(self.camera, bounds, &mut stats, window, cx);
        self.stats.set(stats);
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
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        stage.update(cx, |stage, cx| stage.paint(bounds, window, cx));
                        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                            if phase == DispatchPhase::Bubble {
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
