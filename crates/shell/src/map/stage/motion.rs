//! What moves between frames: a zoom or a pin gliding to its end, the map turning, the player walking.

use std::{
    ops::RangeInclusive,
    time::{Duration, Instant},
};

use client::map::heading::{Bearing, JUMP, arc};
use gpui_kit::{Context, Task, Window};
use model::Point;

use super::{
    Stage,
    camera::{Camera, Glide, Pixel},
    paint::CONE,
};
use crate::map::{CARD_WIDTH, CONTROLS, MARGIN};

// The view's right the card takes.
const CARD: f64 = (CARD_WIDTH + MARGIN) as f64;
// Seconds the player takes to cover about two thirds of the way to a new fix: there in about 300 ms.
const WALK: f64 = 0.1;
// Seconds a turn takes to cover about two thirds of what is left.
const TURN: f64 = 0.06;
// A turn closer than this is there.
const TILT: f64 = 1e-3;
// Device pixels the walk covers between two frames: tiles, pins and the marker sit on whole ones, so less does not show.
const STEP: f64 = 0.5;
// A step due sooner comes with the next frame; a timer would be late for it.
const FRAME: Duration = Duration::from_millis(16);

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
        self.turn = Some(arc(0., angle));
        self.hover(None, cx);
    }

    /// A drag turns the map at once, `by` more.
    pub(super) fn hand_turn(&mut self, by: f64, cx: &mut Context<Self>) {
        if let Some(camera) = &mut self.camera {
            self.turn = None;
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

    /// Turns the camera on toward the angle asked for.
    fn ease_turn(&mut self, seconds: f64, window: &mut Window) {
        let (Some(to), Some(camera)) = (self.turn, &mut self.camera) else { return };
        let left = arc(camera.angle(), to);
        if left.abs() < TILT {
            camera.set_angle(to);
            self.turn = None;
            // The north button goes with the next frame.
            window.request_animation_frame();
        } else {
            camera.set_angle(camera.angle() + left * (1. - (-seconds / TURN).exp()));
        }
    }

    /// Advances what moves by the time since the last frame; asks for the next one while anything does, and for the walk's
    /// only once it shows. `turns`: the map turns with the player.
    pub(super) fn animate(
        &mut self,
        spans: &RangeInclusive<f64>,
        player: Option<Walk>,
        turns: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = Instant::now();
        // Long gaps (the first frame, a stall) do not jump.
        let seconds = self.clock.map_or(0., |last| (now - last).as_secs_f64().min(0.1));
        let size = self.size();
        if let (Some(glide), Some(camera)) = (&mut self.glide, &mut self.camera)
            && glide.step(camera, seconds, size, spans)
        {
            self.glide = None;
        }
        self.ease_turn(seconds, window);
        // What a turn by one radian and a move across the plane cover on the view, in device pixels.
        let scale = f64::from(window.scale_factor());
        let reach = if turns { size.0.hypot(size.1) / 2. } else { f64::from(CONE) } * scale;
        let span = self.camera.map_or(0., |camera| camera.span) * scale;
        // The wait was for the fix before: the way to a new one starts now.
        let walked = if self.goal == player { seconds } else { seconds.min(FRAME.as_secs_f64()) };
        self.goal = player;
        let next = walk(&mut self.player, player, walked, |length, turn| length * span + turn * reach);
        if self.follow {
            self.center_on_player();
        }
        let gliding = self.glide.is_some() || self.turn.is_some();
        self.clock = (gliding || next.is_some()).then_some(now);
        self._step = Task::ready(());
        match next {
            Some(wait) if !gliding && wait > FRAME => {
                self._step = cx.spawn(async move |stage, cx| {
                    cx.background_executor().timer(wait).await;
                    _ = stage.update(cx, |_, cx| cx.notify());
                });
            }
            _ if self.clock.is_some() => window.request_animation_frame(),
            _ => {}
        }
    }
}

/// Eases `drawn` toward `target`; when its next step shows, none once there. A jump is not eased, the turn with it is.
/// `pixels`: how much of the view a move and a turn cover.
fn walk(drawn: &mut Option<Walk>, target: Option<Walk>, seconds: f64, pixels: impl Fn(f64, f64) -> f64) -> Option<Duration> {
    let (Some(target), Some(shown)) = (target, &mut *drawn) else {
        *drawn = target;
        return None;
    };
    let part = 1. - (-seconds / WALK).exp();
    let (dx, dy) = (target.at.x - shown.at.x, target.at.y - shown.at.y);
    let length = Some(dx.hypot(dy)).filter(|length| *length < JUMP);
    let turn = shown.bearing.zip(target.bearing).map_or(0., |(from, to)| arc(from.angle, to.angle));
    let next = step(pixels(length.unwrap_or(0.), turn.abs()) * (1. - part));
    if next.is_none() {
        *shown = target;
        return None;
    }
    shown.at = if length.is_some() { Point { x: shown.at.x + dx * part, y: shown.at.y + dy * part } } else { target.at };
    shown.bearing = target.bearing.map(|to| Bearing { angle: to.angle - turn * (1. - part), ..to });
    next
}

/// How long the walk takes over the next `STEP` with `left` device pixels to go; none when what is left does not show.
/// The end of the way is slow: a wait there is cut short.
fn step(left: f64) -> Option<Duration> {
    (left > STEP).then(|| Duration::from_secs_f64((-WALK * (1. - STEP / left).ln()).min(WALK)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The frames a fix `pixels` away takes on a display that draws every `frame`, and how far off the last one is.
    fn frames(pixels: f64, frame: Duration) -> (usize, f64) {
        let (mut left, mut count) = (pixels, 0);
        while let Some(wait) = step(left) {
            left *= (-if wait > FRAME { wait } else { frame }.as_secs_f64() / WALK).exp();
            count += 1;
        }
        (count, left)
    }

    #[test]
    fn a_short_walk_takes_a_frame_per_step_that_shows() {
        let display = Duration::from_secs_f64(1. / 144.);
        // A fix of a slow walk moves a pixel or two on the view.
        for (pixels, most) in [(0.4, 0), (1., 2), (2., 4), (10., 24)] {
            let (count, off) = frames(pixels, display);
            assert!(count <= most && off <= STEP, "{pixels} px took {count} frames, {off} px off");
        }
        // However far, no more than the easing lasts.
        assert!(frames(5000., display).0 <= 144);
    }

    #[test]
    fn a_jump_is_there_at_once_and_its_turn_is_eased() {
        let at = |x, angle| Walk { at: Point { x, y: 0. }, bearing: Some(Bearing { angle, fresh: true }) };
        let mut drawn = Some(at(0., 0.));
        let next = walk(&mut drawn, Some(at(JUMP * 2., 1.)), 0.01, |length, turn| (length + turn) * 100.);
        let shown = drawn.unwrap();
        assert!(next.is_some() && shown.at.x == JUMP * 2.);
        assert!((0.01..0.5).contains(&shown.bearing.unwrap().angle));
    }
}
