//! The WASM exports: numbers and offsets into the module's memory, for a host that reads them in place.
//!
//! Each instance has its own scene. After any call that may grow the memory, a host makes its views again.
//! Pointers are to arrays of `f64` the host reads (or, for `pins_buffer`, fills) and must not keep past the next call.

use std::cell::RefCell;

use crate::{
    camera::Camera,
    scene::{MAX_LEVEL, MAX_PINS, Scene},
};
use model::Point;

thread_local! {
    static SCENE: RefCell<Scene> = RefCell::new(Scene::default());
    static CAMERA: RefCell<[f64; 10]> = const { RefCell::new([0.; 10]) };
}

fn scene<T>(then: impl FnOnce(&mut Scene) -> T) -> T {
    SCENE.with(|scene| then(&mut scene.borrow_mut()))
}

/// Offset of a buffer in the module's memory.
fn offset(numbers: &[f64]) -> u32 {
    numbers.as_ptr() as usize as u32
}

fn numbers(values: &[f64]) -> u32 {
    CAMERA.with_borrow_mut(|out| {
        out[..values.len()].copy_from_slice(values);
        offset(out)
    })
}

/// The available spans and the initial view. A missing bound differs from a bounded full plane.
#[unsafe(no_mangle)]
pub extern "C" fn layout(
    width: f64,
    height: f64,
    tile: f64,
    min: u8,
    max: u8,
    bounded: u32,
    x: f64,
    y: f64,
    right: f64,
    bottom: f64,
) -> u32 {
    let size = (width, height);
    let bounds = [Point { x, y }, Point { x: right, y: bottom }];
    let max = max.min(MAX_LEVEL);
    let spans = Camera::spans(tile, min.min(max)..=max, (bounded != 0).then_some(bounds), size);
    let fit = Camera::fit(bounds[0], bounds[1], size, &spans);
    numbers(&[*spans.start(), *spans.end(), fit.center.x, fit.center.y, fit.span])
}

/// The attainable center and tile level, without changing the last painted frame.
#[unsafe(no_mangle)]
pub extern "C" fn constrain(
    cx: f64,
    cy: f64,
    span: f64,
    angle: f64,
    width: f64,
    height: f64,
    tile: f64,
    min: u8,
    max: u8,
    x: f64,
    y: f64,
    right: f64,
    bottom: f64,
) -> u32 {
    let mut camera = Camera::new(Point { x: cx, y: cy }, span, angle);
    camera.keep_in([Point { x, y }, Point { x: right, y: bottom }], (width, height));
    let max = max.min(MAX_LEVEL);
    numbers(&[camera.center.x, camera.center.y, f64::from(camera.level(tile, &(min.min(max)..=max)))])
}

/// Forward and inverse basis vectors relative to the center, then the turned viewport's half extents.
#[unsafe(no_mangle)]
pub extern "C" fn basis(span: f64, angle: f64, width: f64, height: f64) -> u32 {
    let camera = Camera::new(Point { x: 0., y: 0. }, span, angle);
    let origin = (0., 0.);
    let (a, b) = camera.to_view(Point { x: 1., y: 0. }, origin);
    let (c, d) = camera.to_view(Point { x: 0., y: 1. }, origin);
    let u = camera.to_plane((1., 0.), origin);
    let v = camera.to_plane((0., 1.), origin);
    let (x, y) = camera.reach((width, height));
    numbers(&[a, b, c, d, u.x, u.y, v.x, v.y, x, y])
}

/// The most pins `set_pins` takes.
#[unsafe(no_mangle)]
pub extern "C" fn max_pins() -> u32 {
    MAX_PINS as u32
}

/// Room for `pins` `x, y, found` triples (at most `max_pins`); the offset to fill.
#[unsafe(no_mangle)]
pub extern "C" fn pins_buffer(pins: u32) -> u32 {
    scene(|scene| offset(scene.input(pins as usize)))
}

/// Takes the first `pins` triples of `pins_buffer`.
#[unsafe(no_mangle)]
pub extern "C" fn set_pins(pins: u32) {
    scene(|scene| scene.load_input(pins as usize));
}

/// Sets the camera; returns the visible markers' count. Their numbers are at `markers_at`, the tiles' at `tiles_at`.
#[unsafe(no_mangle)]
pub extern "C" fn frame(x: f64, y: f64, span: f64, angle: f64, width: f64, height: f64, level: f64, apart: u32) -> u32 {
    scene(|scene| {
        scene.frame(x, y, span, angle, width, height, level, apart != 0);
        (scene.markers().len() / crate::scene::MARKER_STRIDE) as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tile_count() -> u32 {
    scene(|scene| (scene.tiles().len() / crate::scene::TILE_STRIDE) as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn markers_at() -> u32 {
    scene(|scene| offset(scene.markers()))
}

#[unsafe(no_mangle)]
pub extern "C" fn tiles_at() -> u32 {
    scene(|scene| offset(scene.tiles()))
}

/// The pin under a pixel, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn hit(x: f64, y: f64) -> i32 {
    scene(|scene| scene.hit(x, y).map_or(-1, |pin| pin as i32))
}

/// Offset of two `f64`: the view pixel of a plane point.
#[unsafe(no_mangle)]
pub extern "C" fn project(x: f64, y: f64) -> u32 {
    scene(|scene| {
        scene.project(x, y);
        offset(scene.pair())
    })
}

/// Offset of two `f64`: the plane point under a view pixel.
#[unsafe(no_mangle)]
pub extern "C" fn unproject(x: f64, y: f64) -> u32 {
    scene(|scene| {
        scene.unproject(x, y);
        offset(scene.pair())
    })
}
