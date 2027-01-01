use client::bindings::Global;
use gpui_kit::App;
use overlay_window::place;

use super::Hints;
use crate::overlay::{
    Layer, Playing,
    wheel_layout::{self, SIDE},
};

pub(in crate::overlay) struct Wheel {
    pub pick: Option<Global>,
    scale: f32,
}

impl Wheel {
    pub(super) fn open(layer: &mut Layer, aim: Option<[u32; 2]>, cx: &App) -> Option<Self> {
        let Playing::Front(window) = layer.playing else { return None };
        let scale = place::monitor(window)?.scale;
        if !layer.take_mouse(true, cx) {
            return None;
        }
        // The hidden cursor may be stuck at an edge. The window and frame can differ in size.
        if let Some((width, height)) = layer.in_game.read(cx).scene().and_then(|scene| scene.frame())
            && let Some([x, y]) = aim
            && let Some(area) = place::area(window)
        {
            let middle = [x * area.width / width.max(1), y * area.height / height.max(1)];
            foreground::move_cursor(window, middle.map(|v| v as i32));
        }
        Some(Self { pick: None, scale })
    }

    pub(super) fn turn(&mut self, point: [i16; 2], hints: &Hints) -> bool {
        let offset = point.map(|v| f32::from(v) / self.scale - SIDE / 2.);
        let pick = wheel_layout::pick(offset, hints.can.len()).map(|i| hints.can[i].0);
        std::mem::replace(&mut self.pick, pick) != pick
    }
}
