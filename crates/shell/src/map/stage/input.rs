use std::{f64::consts::PI, rc::Rc, time::Duration};

use client::map::{geometry::inside, note::plain, state::pack_of};
use gpui_kit::{
    App, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollEvent, Stateful, Task, Window, prelude::*,
    px,
};
use model::{Map, Point};

use super::{
    Stage,
    camera::{Camera, Pixel},
    markers::Look,
    overlays::Menu,
    paint::{drawn_at, visible_regions},
    pins,
    tie::Taken,
};
use crate::{
    Load,
    map::{
        board::Place,
        keys::{
            Follow, MarkFound, North, PanDown, PanLeft, PanRight, PanUp, TeleportSelected, TrackSelected, TurnLeft, TurnRight, ZoomIn,
            ZoomOut,
        },
    },
};

// Zoom levels per wheel line.
const WHEEL: f64 = 0.12;
// A press that moves less than this is a click.
const CLICK_SLACK: f32 = 4.;
// How much closer a click on a group of pins, a double click or a key brings the view.
const GROUP_ZOOM: f64 = 2.5;
pub(super) const KEY_ZOOM: f64 = 2.;
// View pixels an arrow key moves the map.
const KEY_PAN: f64 = 120.;
// A key's turn, and a Ctrl drag's across the whole view.
const KEY_TURN: f64 = PI / 12.;
const DRAG_TURN: f64 = PI;
// A turn left this close to north settles on it.
const NORTH_SNAP: f64 = 7. * PI / 180.;
const CHIP_DELAY: Duration = Duration::from_millis(500);

pub(super) struct Drag {
    pub button: MouseButton,
    pub last: gpui_kit::Point<Pixels>,
    pub moved: bool,
    pub grip: Grip,
}

/// What a press drags: the map, its turn (Ctrl or the middle button) or one of the user's pins (Alt on it).
pub(super) enum Grip {
    Pan,
    Turn,
    Pin(Moving),
    /// Where the user says they stand, under the cursor.
    Told(Taken),
}

/// A pin of the user's on its way: its tip keeps its offset from the cursor on the view, under a moving camera too.
pub(super) struct Moving {
    pub id: Rc<str>,
    // On the window: the stage may move under it.
    pub cursor: gpui_kit::Point<Pixels>,
    pub grab: Pixel,
}

/// A press that went `by` is no click.
fn is_drag(by: gpui_kit::Point<Pixels>) -> bool {
    by.x.abs().max(by.y.abs()) > px(CLICK_SLACK)
}

impl Stage {
    pub(super) fn key_zoom(&mut self, factor: f64, cx: &mut Context<Self>) {
        let (width, height) = self.size();
        self.zoom(factor, (width / 2., height / 2.), cx);
    }

    fn key_pan(&mut self, by: Pixel, cx: &mut Context<Self>) {
        self.hand_pan(by);
        // The pins move away from a resting cursor; its next move finds the one under it.
        self.hover(None, cx);
    }

    /// The player is no longer followed, nor a pin brought.
    fn hand_pan(&mut self, by: Pixel) {
        self.follow = false;
        self.shown.hovered_region = None;
        self.end_bring(None);
        if let Some(camera) = &mut self.camera {
            camera.pan(by);
        }
    }

    pub(super) fn bind_keys(&self, stage: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        stage
            .on_action(cx.listener(|stage, _: &ZoomIn, _, cx| stage.key_zoom(KEY_ZOOM, cx)))
            .on_action(cx.listener(|stage, _: &ZoomOut, _, cx| stage.key_zoom(1. / KEY_ZOOM, cx)))
            .on_action(cx.listener(|stage, _: &PanLeft, _, cx| stage.key_pan((KEY_PAN, 0.), cx)))
            .on_action(cx.listener(|stage, _: &PanRight, _, cx| stage.key_pan((-KEY_PAN, 0.), cx)))
            .on_action(cx.listener(|stage, _: &PanUp, _, cx| stage.key_pan((0., KEY_PAN), cx)))
            .on_action(cx.listener(|stage, _: &PanDown, _, cx| stage.key_pan((0., -KEY_PAN), cx)))
            .on_action(cx.listener(|stage, _: &TurnLeft, _, cx| stage.turn_by(-KEY_TURN, cx)))
            .on_action(cx.listener(|stage, _: &TurnRight, _, cx| stage.turn_by(KEY_TURN, cx)))
            .on_action(cx.listener(|stage, _: &North, _, cx| stage.turn_to(0., cx)))
            .on_action(cx.listener(|stage, _: &Follow, _, cx| stage.toggle_follow(cx)))
            .on_action(cx.listener(|stage, _: &MarkFound, _, cx| stage.board.update(cx, |board, cx| board.toggle_selected_found(cx))))
            .on_action(cx.listener(|stage, _: &TeleportSelected, _, cx| stage.board.update(cx, |board, cx| board.teleport_to_selected(cx))))
            .on_action(cx.listener(|stage, _: &TrackSelected, _, cx| stage.board.update(cx, |board, cx| board.track_selected(cx))))
            .on_scroll(cx.listener(|stage, event, _, cx| stage.wheel(event, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::pressed))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::pressed_right))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::pressed_middle))
    }

    fn wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        self.zoom(2f64.powf(lines(event) * WHEEL), self.pixel(event.position), cx);
    }

    /// The minimap keeps its zoom with the live map, for both its views.
    pub(super) fn mini_wheel(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(live) = &self.live {
            live.update(cx, |live, cx| live.zoom_by(lines(event) * WHEEL, cx));
        }
    }

    fn pressed(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.shown.target = None;
        self.set_menu(Menu::Closed, cx);
        if self.taken().is_some() {
            // On its way by a click: it is put as this press ends.
            return;
        }
        let pixel = self.pixel(event.position);
        // Even right after a click on it: Alt on a user's pin moves it.
        let moving = self.camera.filter(|_| event.modifiers.alt).and_then(|camera| {
            let (id, tip) = self.hit_mark_at(&camera, pixel, cx).filter(|(id, _)| pack_of(id).is_none())?;
            Some(Moving { id, cursor: event.position, grab: (tip.0 - pixel.0, tip.1 - pixel.1) })
        });
        let told = self.camera.and_then(|camera| self.hit_told(&camera, pixel, cx));
        let grip = match moving {
            Some(moving) => Grip::Pin(moving),
            None if let Some(taken) = told => Grip::Told(taken),
            None if event.modifiers.control => Grip::Turn,
            None => Grip::Pan,
        };
        if event.click_count == 2 && matches!(grip, Grip::Pan) {
            self.zoom(GROUP_ZOOM, pixel, cx);
            return;
        }
        self.drag = Some(Drag { button: MouseButton::Left, last: event.position, moved: false, grip });
        cx.notify();
    }

    /// The middle button turns the map as Ctrl with the left does.
    fn pressed_middle(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.shown.target = None;
        self.set_menu(Menu::Closed, cx);
        self.drag = Some(Drag { button: MouseButton::Middle, last: event.position, moved: false, grip: Grip::Turn });
        cx.notify();
    }

    /// On a pin: found or not. On the user's own: its card. Elsewhere: a menu.
    fn pressed_right(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let (Some(camera), Some(map)) = (self.camera, self.map(cx)) else { return };
        if self.taken().is_some() {
            self.drag = None;
            return cx.notify();
        }
        let pixel = self.pixel(event.position);
        if let Some(mark) = self.hit_mark(&camera, pixel, cx) {
            return self.board.update(cx, |board, cx| board.select_mark(mark, false, cx));
        }
        match self.hit(&map, &camera, pixel, cx) {
            Some(marker) if marker.count == 1 => self.board.update(cx, |board, cx| board.toggle_found(&Place::Map(marker.pin), cx)),
            Some(_) => {}
            None => {
                self.set_menu(Menu::Closed, cx);
                let at = camera.to_plane(pixel, self.size());
                let region = self
                    .region_at(&map, camera, at, cx)
                    .map(|i| &map.regions[i])
                    .filter(|region| !region.name.is_empty())
                    .map(|region| Rc::from(region.id.as_str()));
                self.shown.target = Some(super::spot::Target { at, region });
            }
        }
    }

    /// `over`: the cursor is on the map itself, not on something over it.
    pub(super) fn moved(&mut self, event: &MouseMoveEvent, over: bool, cx: &mut Context<Self>) {
        let (Some(camera), Some(map)) = (self.camera, self.map(cx)) else { return };
        if self.drag.is_some() {
            return self.dragged(event, cx);
        }
        let pixel = self.pixel(event.position);
        let told = over && self.hit_told(&camera, pixel, cx).is_some();
        if std::mem::replace(&mut self.shown.hovers_told, told) != told {
            cx.notify();
        }
        let over = over && !told;
        let mark = if over { self.hit_mark(&camera, pixel, cx) } else { None };
        let hit = if over && mark.is_none() { self.hit(&map, &camera, pixel, cx) } else { None };
        let hovered = hit.filter(|marker| marker.count == 1).map(|marker| marker.pin);
        if self.shown.hovered_mark != mark {
            self.shown.hovered_mark = mark.clone();
            cx.notify();
        }
        let region = if over && hit.is_none() && mark.is_none() {
            self.region_at(&map, camera, camera.to_plane(pixel, self.size()), cx)
        } else {
            None
        };
        if self.shown.hovered != hovered {
            self.hover(hovered, cx);
        }
        if self.shown.hovered_region != region {
            self.shown.hovered_region = region;
            cx.notify();
        }
    }

    fn dragged(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let held = |drag: &&mut Drag| event.pressed_button == Some(drag.button) || matches!(drag.grip, Grip::Told(..));
        let Some(drag) = self.drag.as_mut().filter(held) else {
            // Released outside the window: the up never came.
            self.drag = None;
            return cx.notify();
        };
        let by = event.position - drag.last;
        drag.moved |= is_drag(by);
        if !drag.moved {
            return;
        }
        drag.last = event.position;
        match &mut drag.grip {
            Grip::Pin(moving) => moving.cursor = event.position,
            Grip::Told(_) => {}
            Grip::Turn => return self.hand_turn(self.across(by.x), cx),
            Grip::Pan => self.hand_pan((by.x.into(), by.y.into())),
        }
        cx.notify();
    }

    /// The chip shows once the cursor rests on a pin, so passing over pins does not flash it.
    pub(super) fn hover(&mut self, pin: Option<usize>, cx: &mut Context<Self>) {
        (self.shown.hovered, self.shown.chip, self.shown.hovered_region) = (pin, None, None);
        self._chip = match pin {
            Some(pin) => cx.spawn(async move |stage, cx| {
                cx.background_executor().timer(CHIP_DELAY).await;
                stage
                    .update(cx, |stage, cx| {
                        if stage.shown.hovered == Some(pin) {
                            stage.shown.chip = stage.map(cx).map(|map| (pin, plain(&map.pins[pin].description).into()));
                        }
                        cx.notify();
                    })
                    .ok();
            }),
            None => Task::ready(()),
        };
        cx.notify();
    }

    /// `over` as `moved` has it.
    pub(super) fn released(&mut self, event: &MouseUpEvent, over: bool, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take_if(|drag| drag.button == event.button) else { return };
        let (Some(camera), Some(map)) = (self.camera, self.map(cx)) else { return };
        let by = event.position - drag.last;
        // The last move may come short of the release.
        let moved = drag.moved || is_drag(by);
        if let Grip::Told(taken) = drag.grip {
            if !moved {
                // A click takes it too: the next one puts it.
                self.drag = Some(Drag { moved: true, ..drag });
            } else if over {
                self.put(taken, camera.to_plane(self.pixel(event.position), self.size()), cx);
            }
            return cx.notify();
        }
        if moved {
            return self.dropped(drag.grip, event.position, by.x, &camera, cx);
        }
        // A middle click is no click.
        if drag.button == MouseButton::Left {
            self.clicked(drag.grip, self.pixel(event.position), &camera, &map, cx);
        }
    }

    /// Ends a drag at `cursor`, `by` further across the view than its last move.
    fn dropped(&mut self, grip: Grip, cursor: gpui_kit::Point<Pixels>, by: Pixels, camera: &Camera, cx: &mut Context<Self>) {
        match grip {
            Grip::Pin(mut moving) => {
                moving.cursor = cursor;
                let at = camera.to_plane(self.tip(&moving), self.size());
                self.board.update(cx, |board, cx| board.move_mark(&moving.id, at, cx));
            }
            Grip::Turn => {
                self.hand_turn(self.across(by), cx);
                if self.camera.is_some_and(|camera| camera.angle().abs() < NORTH_SNAP) {
                    self.turn_to(0., cx);
                }
            }
            Grip::Pan | Grip::Told(..) => {}
        }
    }

    fn clicked(&mut self, grip: Grip, pixel: Pixel, camera: &Camera, map: &Map, cx: &mut Context<Self>) {
        // An Alt press that did not move is a click on its pin, wherever the camera went since.
        let pressed_pin = match grip {
            Grip::Pin(moving) => Some(moving.id),
            _ => None,
        };
        if let Some(mark) = pressed_pin.or_else(|| self.hit_mark(camera, pixel, cx)) {
            return self.board.update(cx, |board, cx| match board.selected_mark() == Some(&mark) {
                // The open one again: closed.
                true => _ = board.deselect(cx),
                false => board.select_mark(mark, false, cx),
            });
        }
        let open = self.board.read(cx).selected();
        match self.hit(map, camera, pixel, cx) {
            Some(marker) if marker.count > 1 => self.zoom(GROUP_ZOOM, pixel, cx),
            Some(marker) if open != Some(marker.pin) => self.board.update(cx, |board, cx| board.select(marker.pin, false, cx)),
            // The open pin again, or beside the pins: closed.
            _ => self.board.update(cx, |board, cx| _ = board.deselect(cx)),
        }
    }

    /// A Ctrl drag's turn for `by` across the view.
    fn across(&self, by: Pixels) -> f64 {
        f64::from(by / self.bounds.size.width.max(px(1.))) * DRAG_TURN
    }

    fn region_at(&self, map: &Map, camera: Camera, at: Point, cx: &App) -> Option<usize> {
        let view = self.board.read(cx).saved.view();
        visible_regions(&map.regions, view, camera.zoom(self.tile)).find_map(|(index, region)| {
            let bounds = self.shown.regions.get(index)?;
            region.outlines.iter().zip(bounds).any(|(ring, &bounds)| inside(at, ring, bounds)).then_some(index)
        })
    }

    fn hit(&mut self, map: &Map, camera: &Camera, pixel: Pixel, cx: &App) -> Option<pins::Marker> {
        let markers = self.markers(map, camera, None, cx);
        let lifted = pins::lifted(&map.pins, &markers, self.board.read(cx).selected(), self.shown.hovered);
        let heads = lifted.into_iter().flatten().map(|pin| (pin, map.pins[pin].at, Look::of(pin, lifted[0], lifted[1]).scale()));
        pins::hit(&markers, heads, camera, self.size(), pixel)
    }

    fn hit_mark(&self, camera: &Camera, pixel: Pixel, cx: &App) -> Option<Rc<str>> {
        self.hit_mark_at(camera, pixel, cx).map(|(id, _)| id)
    }

    /// The topmost user's pin under `pixel` as drawn, and its tip on the view.
    fn hit_mark_at(&self, camera: &Camera, pixel: Pixel, cx: &App) -> Option<(Rc<str>, Pixel)> {
        let (board, size, moving) = (self.board.read(cx), self.size(), self.moving(camera));
        let Load::Ready(map) = &board.map else { return None };
        let open = board.selected_mark().map(|id| &**id);
        board.marks(map).order(map, open).rev().find_map(|mark| {
            let tip = camera.to_view(drawn_at(map, mark, moving.as_ref()), size);
            let look = Look::of(mark.id.as_ref(), open, self.shown.hovered_mark.as_deref());
            pins::on_head(tip, look.scale(), pixel).then(|| (mark.id.clone(), tip))
        })
    }
}

fn lines(event: &ScrollEvent) -> f64 {
    (event.delta.pixel_delta(px(20.)).y / px(20.)).into()
}
