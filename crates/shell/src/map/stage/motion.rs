//! What moves between frames: a zoom or a pin gliding to its end, the map turning, the player walking.

use std::{ops::RangeInclusive, time::Instant};

use client::map::heading::{Bearing, JUMP, arc};
use gpui_kit::{Context, Window};
use map_scene::camera::{Camera, Glide, Pixel};
use model::Point;

use super::Stage;
use crate::map::{CARD_WIDTH, CONTROLS, MARGIN, markers::Look};

// The view's right the card takes.
const CARD: f64 = (CARD_WIDTH + MARGIN) as f64;
// Seconds the player takes to cover about two thirds of the way to a new fix: there in about 300 ms.
const WALK: f64 = 0.1;
// Seconds a turn takes to cover about two thirds of what is left.
const TURN: f64 = 0.06;
// Closer than this (a fraction of a pixel at any zoom) or this turn is there.
const NEAR: f64 = 1e-7;
const TILT: f64 = 1e-3;

/// The player as drawn: where on the plane, and which way they head.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Walk {
    pub at: Point,
    pub bearing: Option<Bearing>,
}

impl Stage {
    /// Zooms by `factor` about `pixel`; a zoom on its way goes on from where it would end.
    pub(super) fn zoom(&mut self, factor: f64, pixel: Pixel, cx: &mut Context<Self>) {
        let (Some(map), Some(camera)) = (self.map(cx), self.camera) else { return };
        let spans = self.spans(&self.board.read(cx).saved.view().tile_set_of(&map).1.tiles);
        // A bring's span is not the user's: a zoom out from it would zoom in.
        let from = self.glide.filter(|glide| glide.to.is_none()).map_or(camera.span, |glide| glide.span);
        self.glide = Some(Glide::zoom((from * factor).clamp(*spans.start(), *spans.end()), pixel, self.size()));
        self.hover(None, cx);
    }

    /// Turns the map `by` more than where a turn on its way ends.
    pub(super) fn turn_by(&mut self, by: f64, cx: &mut Context<Self>) {
        if let Some(camera) = self.camera {
            self.turn_to(self.turn.unwrap_or(camera.angle()) + by, cx);
        }
    }

    /// Eases the map's turn to `angle`.
    pub(super) fn turn_to(&mut self, angle: f64, cx: &mut Context<Self>) {
        (self.turn, self.shown.hovered_region) = (Some(arc(0., angle)), None);
        self.hover(None, cx);
    }

    /// A drag turns the map at once, `by` more.
    pub(super) fn hand_turn(&mut self, by: f64, cx: &mut Context<Self>) {
        if let Some(camera) = &mut self.camera {
            (self.turn, self.shown.hovered_region) = (None, None);
            camera.set_angle(arc(0., camera.angle() + by));
            self.hover(None, cx);
        }
    }

    /// The minimap turns with the player's heading when `heading_up`, else keeps north up.
    pub(super) fn face(&mut self, heading_up: bool) {
        let bearing = self.player.and_then(|walk| walk.bearing).map(|bearing| bearing.angle);
        if let Some(camera) = &mut self.camera {
            match (heading_up, bearing) {
                (true, Some(angle)) => camera.set_angle(-angle),
                (true, None) => {}
                (false, _) => camera.set_angle(0.),
            }
        }
    }

    /// Glides `to` to the middle of what the card leaves of the view; `close` also zooms in near enough to tell pins
    /// apart.
    pub(super) fn bring(&mut self, to: Point, close: bool, tiles: &model::Tiles) {
        // The first paint makes the camera, then brings it.
        let Some(camera) = self.camera else {
            self.brought = Some((to, close));
            return;
        };
        let mut span = self.glide.map_or(camera.span, |glide| glide.span);
        if close {
            // Not deeper: many maps declare levels their CDN does not have, which shows as blur.
            span = span.max(self.tile * 2f64.powi(i32::from(tiles.max_zoom.saturating_sub(3).max(tiles.min_zoom))));
        }
        // The minimap has no card.
        let beside = if self.live.is_some() { 0. } else { CARD };
        (self.glide, self.follow) = (Some(Glide::bring(to, beside, (0., 0.), span)), false);
    }

    /// A selected pin under the card glides left of it, at its height on the view; a bring to another pin ends.
    pub(super) fn clear_card(&mut self, at: Point, tiles: &model::Tiles) {
        self.end_bring(Some(at));
        let Some(camera) = self.camera.filter(|_| self.live.is_none()) else { return };
        let size = self.size();
        let end = self.rest(camera, None, tiles);
        let (x, y) = end.to_view(at, size);
        // Below the card at its tallest is clear.
        if x > size.0 - CARD - f64::from(MARGIN) && y < size.1 - f64::from(MARGIN * 2. + CONTROLS) {
            (self.glide, self.follow) = (Some(Glide::bring(at, CARD, (0., y - size.1 / 2.), end.span)), false);
        }
    }

    /// Where the camera comes to rest: the glide's end, or `at` (a followed player's last fix), within the map's bounds.
    pub(super) fn rest(&self, camera: Camera, at: Option<Point>, tiles: &model::Tiles) -> Camera {
        let size = self.size();
        let mut end = self.glide.map_or(camera, |glide| glide.end(camera, size, &self.spans(tiles)));
        if let Some(at) = at {
            end.center = at;
        }
        if let Some(within) = tiles.bounds {
            end.keep_in(within, size);
        }
        end
    }

    /// Ends a bring on its way unless it brings `kept`: it would pull back a pan by hand or carry off another pin.
    pub(super) fn end_bring(&mut self, kept: Option<Point>) {
        if self.glide.is_some_and(|glide| glide.to.is_some() && glide.to != kept) {
            self.glide = None;
        }
    }

    /// Advances what moves by the time since the last frame; asks for the next frame while anything does.
    pub(super) fn animate(&mut self, spans: &RangeInclusive<f64>, player: Option<Walk>, window: &mut Window) {
        let now = Instant::now();
        // Long gaps (the first frame, a stall) do not jump.
        let seconds = self.clock.map_or(0., |last| (now - last).as_secs_f64().min(0.1));
        let size = self.size();
        if let (Some(glide), Some(camera)) = (&mut self.glide, &mut self.camera)
            && glide.step(camera, seconds, size, spans)
        {
            self.glide = None;
        }
        if let (Some(to), Some(camera)) = (self.turn, &mut self.camera) {
            let left = arc(camera.angle(), to);
            if left.abs() < TILT {
                camera.set_angle(to);
                self.turn = None;
            } else {
                camera.set_angle(camera.angle() + left * (1. - (-seconds / TURN).exp()));
            }
        }
        let walked = self.walk(player, seconds);
        if self.follow {
            self.center_on_player();
        }
        self.clock = (self.glide.is_some() || self.turn.is_some() || !walked).then_some(now);
        if self.clock.is_some() {
            window.request_animation_frame();
        }
    }

    /// Eases the drawn player toward `target`; true once there. A teleport is not eased.
    fn walk(&mut self, target: Option<Walk>, seconds: f64) -> bool {
        let (Some(target), Some(shown)) = (target, &mut self.player) else {
            self.player = target;
            return true;
        };
        let part = 1. - (-seconds / WALK).exp();
        let (dx, dy) = (target.at.x - shown.at.x, target.at.y - shown.at.y);
        let length = dx.hypot(dy);
        shown.at = if !(NEAR..JUMP).contains(&length) { target.at } else { Point { x: shown.at.x + dx * part, y: shown.at.y + dy * part } };
        shown.bearing = match (shown.bearing, target.bearing) {
            (Some(from), Some(to)) if arc(from.angle, to.angle).abs() >= TILT => {
                Some(Bearing { angle: from.angle + arc(from.angle, to.angle) * part, ..to })
            }
            (_, to) => to,
        };
        *shown == target
    }

    pub(super) fn look(&self, pin: usize, selected: Option<usize>) -> Look {
        match Some(pin) {
            pin if pin == selected => Look::Selected,
            pin if pin == self.shown.hovered => Look::Hovered,
            _ => Look::Plain,
        }
    }
}
