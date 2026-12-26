//! Docks: panels floating over the overlay, each moved by its header (some by their content too) and, if it may be, sized by its
//! corner, shown and hidden from a toolbar; a dock may have settings of its own (`tweaks`). One layout for all games, kept in
//! `docks.json`.

mod frame;
mod tweaks;

use std::collections::HashMap;

use client::storage::{Paths, Stored};
use gpui_kit::{Bounds, Context, MouseButton, MouseMoveEvent, Pixels, Point, Size, point, px, size};
use i18n::Key;
use serde::{Deserialize, Serialize};

use crate::ui::assets::Icon;
use frame::HEADER;
pub(super) use frame::{Docked, bar_button, bar_slot, below_header, frame, input, tall, toggles};
pub(super) use tweaks::{Tweaks, WIDTH as TWEAKS_WIDTH, key_row, list, pref, stops_row, switch_row};

pub(super) struct Spec {
    pub id: &'static str,
    pub title: Key,
    pub icon: Icon,
    /// Where it opens first, on a screen this size.
    pub first: fn(Size<Pixels>) -> Bounds<Pixels>,
    /// `None`: it is only moved, and keeps its first size.
    pub smallest: Option<Size<Pixels>>,
    /// Where it goes at full screen; `None`: it cannot.
    pub full: Option<fn(Size<Pixels>) -> Bounds<Pixels>>,
    /// Until the user toggles it.
    pub shown: bool,
    /// Its content moves it too, so its header may leave the screen's top and the content reach the corner.
    pub body_moves: bool,
    /// As tall as its content, at most its size: the rest of its place is left clear.
    pub fits: bool,
    /// Flush with the screen's left or right edge, whichever half it is dropped in.
    pub edge: bool,
}

#[derive(Serialize, Deserialize)]
struct Placed {
    id: String,
    shown: bool,
    /// x, y, width, height in logical pixels; missing until moved or sized.
    #[serde(default)]
    bounds: Option<[f32; 4]>,
    /// An `edge` dock on the screen's left edge.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    left: bool,
}

#[derive(Clone, Copy)]
struct Grab {
    spec: &'static Spec,
    resize: bool,
    from: Point<Pixels>,
    start: Bounds<Pixels>,
    /// Where the drag has it and whether on the left: saved on release.
    now: Option<(Bounds<Pixels>, bool)>,
}

pub(super) struct Docks {
    specs: &'static [&'static Spec],
    /// Back to front; a dock without an entry is as its spec says, behind the placed ones.
    placed: Stored<Vec<Placed>>,
    grab: Option<Grab>,
    /// The dock whose settings are open; not kept.
    tweaking: Option<&'static str>,
    /// The dock at full screen, over its kept place; not kept.
    full: Option<&'static str>,
    /// Where each dock's toggle was drawn last.
    toggles: HashMap<&'static str, Bounds<Pixels>>,
}

impl Docks {
    pub fn load(paths: &Paths, specs: &'static [&'static Spec]) -> Self {
        Self { placed: Stored::load(paths.docks()), specs, grab: None, tweaking: None, full: None, toggles: HashMap::new() }
    }

    pub fn is_full(&self, spec: &Spec) -> bool {
        self.full == Some(spec.id)
    }

    /// Full screen and in front, or back to its place.
    pub fn toggle_full(&mut self, spec: &'static Spec, cx: &mut Context<Self>) {
        self.full = match self.is_full(spec) {
            true => None,
            false => Some(spec.id),
        };
        self.raise(spec, cx);
        cx.notify();
    }

    pub fn is_shown(&self, spec: &Spec) -> bool {
        self.find(spec.id).map_or(spec.shown, |placed| placed.shown)
    }

    /// Whether `spec`'s settings are open: its content may show what they change.
    pub fn tweaking(&self, spec: &Spec) -> bool {
        self.tweaking == Some(spec.id)
    }

    /// Opens `spec`'s settings, the only ones open, or closes them.
    pub fn set_tweaking(&mut self, spec: &'static Spec, open: bool, cx: &mut Context<Self>) {
        let now = match open {
            true => Some(spec.id),
            false if self.tweaking(spec) => None,
            false => return,
        };
        if self.tweaking != now {
            self.tweaking = now;
            cx.notify();
        }
    }

    /// Settings open go: the overlay left, or what they are for.
    pub fn close_tweaks(&mut self, cx: &mut Context<Self>) {
        if self.tweaking.take().is_some() {
            cx.notify();
        }
    }

    /// All the docks, back to front.
    fn stacked(&self) -> Vec<&'static Spec> {
        let mut stacked = self.specs.to_vec();
        stacked.sort_by_key(|spec| self.placed.iter().position(|placed| placed.id == spec.id));
        stacked
    }

    pub fn toggle(&mut self, spec: &Spec, cx: &mut Context<Self>) {
        let shown = !self.is_shown(spec);
        if self.grab.is_some_and(|grab| grab.spec.id == spec.id) {
            self.release(cx);
        }
        self.placed.edit(|placed| {
            entry(placed, spec.id).shown = shown;
            if shown {
                raise(placed, spec.id);
            }
        });
        if !shown && self.tweaking(spec) {
            self.tweaking = None;
        }
        cx.notify();
    }

    /// `spec` is drawn no more: shown again, it is in its own place. Till then it comes back at full screen.
    fn gone(&mut self, spec: &Spec) {
        if self.is_full(spec) {
            self.full = None;
        }
    }

    pub fn hide(&mut self, spec: &Spec, cx: &mut Context<Self>) {
        if self.is_shown(spec) {
            self.toggle(spec, cx);
        }
    }

    /// An `edge` dock on the screen's left edge, where the drag has it.
    pub fn on_left(&self, spec: &Spec) -> bool {
        match self.dragged(spec) {
            Some((_, left)) => left,
            None => self.find(spec.id).is_some_and(|placed| placed.left),
        }
    }

    /// Its place; a dock that `fits` may draw shorter.
    pub fn bounds(&self, spec: &Spec, screen: Size<Pixels>) -> Bounds<Pixels> {
        if let Some(full) = spec.full.filter(|_| self.is_full(spec)) {
            return full(screen);
        }
        let kept = self.dragged(spec).map(|(bounds, _)| bounds).or_else(|| {
            let [x, y, w, h] = self.find(spec.id)?.bounds?;
            Some(Bounds::new(point(px(x), px(y)), size(px(w), px(h))))
        });
        let first = (spec.first)(screen);
        let mut bounds = kept.unwrap_or(first);
        if spec.smallest.is_none() {
            bounds.size = first.size;
        }
        fit(bounds, spec, screen, self.on_left(spec))
    }

    /// A press on a dock brings it to the front.
    fn raise(&mut self, spec: &Spec, cx: &mut Context<Self>) {
        if self.stacked().into_iter().rfind(|top| self.is_shown(top)).is_some_and(|top| top.id != spec.id) {
            self.placed.edit(|placed| raise(placed, spec.id));
            cx.notify();
        }
    }

    fn grab(&mut self, spec: &'static Spec, resize: bool, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        // At full screen it stays put: its kept place is the way back.
        if self.is_full(spec) {
            return;
        }
        self.grab = Some(Grab { spec, resize, from: at, start: self.bounds(spec, screen), now: None });
        cx.notify();
    }

    fn follow(&mut self, event: &MouseMoveEvent, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let Some(Grab { spec, resize, from, start, .. }) = self.grab else {
            return;
        };
        // Its release happened outside the window.
        if event.pressed_button != Some(MouseButton::Left) {
            return self.release(cx);
        }
        let shift = event.position - from;
        let bounds = match resize {
            true => {
                let room = size(screen.width - start.origin.x, screen.height - start.origin.y);
                Bounds::new(start.origin, size(start.size.width + shift.x, start.size.height + shift.y).min(&room))
            }
            false => Bounds::new(start.origin + shift, start.size),
        };
        let left = spec.edge && bounds.center().x < screen.width / 2.;
        if let Some(grab) = &mut self.grab {
            grab.now = Some((fit(bounds, spec, screen, left), left));
        }
        cx.notify();
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if let Some(Grab { spec, now: Some((Bounds { origin, size }, left)), .. }) = self.grab.take() {
            self.placed.edit(|placed| {
                let placed = entry(placed, spec.id);
                placed.bounds = Some([origin.x.into(), origin.y.into(), size.width.into(), size.height.into()]);
                placed.left = left;
            });
            cx.notify();
        }
    }

    fn dragged(&self, spec: &Spec) -> Option<(Bounds<Pixels>, bool)> {
        self.grab.filter(|grab| grab.spec.id == spec.id)?.now
    }

    fn find(&self, id: &str) -> Option<&Placed> {
        self.placed.iter().find(|placed| placed.id == id)
    }
}

impl Placed {
    fn new(id: &str) -> Self {
        Self { id: id.to_owned(), shown: true, bounds: None, left: false }
    }
}

fn entry<'a>(placed: &'a mut Vec<Placed>, id: &str) -> &'a mut Placed {
    let index = match placed.iter().position(|placed| placed.id == id) {
        Some(index) => index,
        // Behind the others, as it was without an entry.
        None => {
            placed.insert(0, Placed::new(id));
            0
        }
    };
    &mut placed[index]
}

fn raise(placed: &mut Vec<Placed>, id: &str) {
    let index = placed.iter().position(|placed| placed.id == id);
    let raised = index.map(|index| placed.remove(index)).unwrap_or_else(|| Placed::new(id));
    placed.push(raised);
}

/// On the screen but for a header it may hide, and no smaller than its smallest or larger than the screen; an `edge`
/// one flush with the edge `left` says.
fn fit(bounds: Bounds<Pixels>, spec: &Spec, screen: Size<Pixels>, left: bool) -> Bounds<Pixels> {
    let size = bounds.size.max(&spec.smallest.unwrap_or_default()).min(&screen);
    let top = px(if spec.body_moves { -HEADER } else { 0. });
    let x = match (spec.edge, left) {
        (true, true) => px(0.),
        (true, false) => screen.width - size.width,
        (false, _) => bounds.origin.x.clamp(px(0.), screen.width - size.width),
    };
    let y = bounds.origin.y.clamp(top, screen.height - size.height);
    Bounds::new(point(x, y), size)
}
