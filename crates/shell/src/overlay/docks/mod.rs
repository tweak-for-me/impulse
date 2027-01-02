//! Docks: panels floating over the overlay, each moved by its header (some by their content too) and, if it may be, sized by its
//! corner, shown and hidden from a toolbar; a dock may have settings of its own (`tweaks`). Plugins' docks (`extra`) come after
//! ours. One layout for all games, kept in `docks.json`.

mod extra;
mod frame;
#[cfg(test)]
mod tests;
mod tweaks;

use std::{collections::HashMap, rc::Rc};

use client::storage::{Paths, Stored};
use gpui_kit::{
    AnyElement, App, Bounds, Context, Hsla, IntoElement, MouseButton, MouseMoveEvent, Pixels, Point, SharedString, Size, point, px, size,
};
use i18n::Key;
use serde::{Deserialize, Serialize};
use tweak_ui::widgets::icon;

use crate::ui::{Credit, assets::Icon, text::t};
use frame::HEADER;
pub(super) use frame::{Docked, bar_button, bar_slot, below_header, frame, input, tall, toggles};
pub(super) use tweaks::{Tweaks, WIDTH as TWEAKS_WIDTH, key_row, list, pref, stops_row, switch_row};

#[derive(Clone)]
pub(super) struct Spec {
    pub id: SharedString,
    pub title: Title,
    pub icon: Icon,
    /// The plugin it is from: its picture is in place of `icon`.
    pub credit: Option<Credit>,
    /// Where it opens first, on a screen this size.
    pub first: fn(Size<Pixels>) -> Bounds<Pixels>,
    pub behaviour: Behaviour,
}

#[derive(Clone, Copy)]
pub(super) struct Behaviour {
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
    /// No toggle and no way to close it: what it holds tells when it shows.
    pub bare: bool,
}

#[derive(Clone)]
pub(super) enum Title {
    Ours(Key),
    /// A plugin's own words, of any length.
    Said(SharedString),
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

#[derive(Clone)]
struct Grab {
    spec: Rc<Spec>,
    resize: bool,
    from: Point<Pixels>,
    start: Bounds<Pixels>,
    /// Where the drag has it and whether on the left: saved on release.
    now: Option<(Bounds<Pixels>, bool)>,
}

pub(super) struct Docks {
    /// Ours, then the plugins'.
    specs: Vec<Rc<Spec>>,
    ours: usize,
    /// What the plugins' docks hold, by id.
    bodies: HashMap<SharedString, crate::plugins::part::Part>,
    picker: Option<Rc<[SharedString]>>,
    picker_open: bool,
    /// Only shown and closing plugins need a frame.
    drawn: Vec<usize>,
    /// Back to front; a dock without an entry is as its spec says, behind the placed ones. A gone plugin's entry stays.
    placed: Stored<Vec<Placed>>,
    grab: Option<Grab>,
    /// The dock whose settings are open; not kept.
    tweaking: Option<SharedString>,
    /// The dock at full screen, over its kept place; not kept.
    full: Option<SharedString>,
    /// Where each dock's toggle was drawn last.
    toggles: HashMap<SharedString, Bounds<Pixels>>,
}

impl Docks {
    pub fn load(paths: &Paths, ours: &[&Spec]) -> Self {
        Self {
            specs: ours.iter().map(|&spec| Rc::new(spec.clone())).collect(),
            ours: ours.len(),
            bodies: HashMap::new(),
            picker: None,
            picker_open: false,
            drawn: Vec::new(),
            placed: Stored::load(paths.docks()),
            grab: None,
            tweaking: None,
            full: None,
            toggles: HashMap::new(),
        }
    }

    pub fn is_full(&self, spec: &Spec) -> bool {
        self.full.as_ref() == Some(&spec.id)
    }

    /// Full screen and in front, or back to its place.
    pub fn toggle_full(&mut self, spec: &Spec, cx: &mut Context<Self>) {
        self.full = match self.is_full(spec) {
            true => None,
            false => Some(spec.id.clone()),
        };
        self.raise(spec, cx);
        cx.notify();
    }

    pub fn is_shown(&self, spec: &Spec) -> bool {
        self.find(&spec.id).map_or(spec.behaviour.shown, |placed| placed.shown)
    }

    /// Whether `spec`'s settings are open.
    fn tweaking(&self, spec: &Spec) -> bool {
        self.tweaking.as_ref() == Some(&spec.id)
    }

    /// Opens `spec`'s settings, the only ones open, or closes them.
    pub fn set_tweaking(&mut self, spec: &Spec, open: bool, cx: &mut Context<Self>) {
        let now = match open {
            true => Some(spec.id.clone()),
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
        if self.tweaking.take().is_some() || self.picker_open {
            self.picker_open = false;
            cx.notify();
        }
    }

    /// All the docks, back to front.
    fn stacked(&self) -> Vec<Rc<Spec>> {
        let mut stacked = self.specs[..self.ours].to_vec();
        stacked.extend(self.drawn.iter().map(|&i| self.specs[i].clone()));
        stacked.sort_by_key(|spec| self.placed.iter().position(|placed| placed.id == spec.id));
        stacked
    }

    pub fn toggle(&mut self, spec: &Spec, cx: &mut Context<Self>) {
        let shown = !self.is_shown(spec);
        if self.grab.as_ref().is_some_and(|grab| grab.spec.id == spec.id) {
            self.release(cx);
        }
        self.placed.edit(|placed| {
            entry(placed, &spec.id).shown = shown;
            if shown {
                raise(placed, &spec.id);
            }
        });
        if shown
            && matches!(spec.title, Title::Said(_))
            && let Some(index) = (self.ours..self.specs.len()).find(|&i| self.specs[i].id == spec.id)
            && !self.drawn.contains(&index)
        {
            self.drawn.push(index);
        }
        if !shown && self.tweaking(spec) {
            self.tweaking = None;
        }
        cx.notify();
    }

    /// `spec` is drawn no more: shown again, it is in its own place. Till then it comes back at full screen.
    fn gone(&mut self, spec: &Spec) {
        if matches!(spec.title, Title::Said(_)) && !self.is_shown(spec) {
            self.drawn.retain(|&i| self.specs[i].id != spec.id);
        }
        if self.is_full(spec) {
            self.full = None;
        }
    }

    pub fn show(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(spec) = self.specs.iter().find(|spec| spec.id == *id).cloned() else { return };
        if self.is_shown(&spec) { self.raise(&spec, cx) } else { self.toggle(&spec, cx) }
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
            None => self.find(&spec.id).is_some_and(|placed| placed.left),
        }
    }

    /// Its place; a dock that `fits` may draw shorter.
    pub fn bounds(&self, spec: &Spec, screen: Size<Pixels>) -> Bounds<Pixels> {
        if let Some(full) = spec.behaviour.full.filter(|_| self.is_full(spec)) {
            return full(screen);
        }
        let kept = self.dragged(spec).map(|(bounds, _)| bounds).or_else(|| {
            let [x, y, w, h] = self.find(&spec.id)?.bounds?;
            Some(Bounds::new(point(px(x), px(y)), size(px(w), px(h))))
        });
        let mut first = (spec.first)(screen);
        // Plugins' docks start in one place: each a head lower, so that none hides another's.
        if let Some(at) = self.specs[self.ours..].iter().position(|listed| listed.id == spec.id) {
            first.origin.y += px(HEADER + 4.) * at as f32;
        }
        let mut bounds = kept.unwrap_or(first);
        if spec.behaviour.smallest.is_none() {
            bounds.size = first.size;
        }
        fit(bounds, spec.behaviour, screen, self.on_left(spec))
    }

    /// A press on a dock brings it to the front.
    fn raise(&mut self, spec: &Spec, cx: &mut Context<Self>) {
        if self.stacked().into_iter().rfind(|top| self.is_shown(top)).is_some_and(|top| top.id != spec.id) {
            self.placed.edit(|placed| raise(placed, &spec.id));
            cx.notify();
        }
    }

    fn grab(&mut self, spec: &Rc<Spec>, resize: bool, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        // At full screen it stays put: its kept place is the way back.
        if self.is_full(spec) {
            return;
        }
        self.grab = Some(Grab { spec: spec.clone(), resize, from: at, start: self.bounds(spec, screen), now: None });
        cx.notify();
    }

    fn follow(&mut self, event: &MouseMoveEvent, screen: Size<Pixels>, cx: &mut Context<Self>) {
        // Its release happened outside the window.
        if self.grab.is_some() && event.pressed_button != Some(MouseButton::Left) {
            return self.release(cx);
        }
        let Some(Grab { spec, resize, from, start, now }) = &mut self.grab else {
            return;
        };
        let shift = event.position - *from;
        let bounds = match *resize {
            true => {
                let room = size(screen.width - start.origin.x, screen.height - start.origin.y);
                Bounds::new(start.origin, size(start.size.width + shift.x, start.size.height + shift.y).min(&room))
            }
            false => Bounds::new(start.origin + shift, start.size),
        };
        let left = spec.behaviour.edge && bounds.center().x < screen.width / 2.;
        *now = Some((fit(bounds, spec.behaviour, screen, left), left));
        cx.notify();
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if let Some(Grab { spec, now: Some((Bounds { origin, size }, left)), .. }) = self.grab.take() {
            self.placed.edit(|placed| {
                let placed = entry(placed, &spec.id);
                placed.bounds = Some([origin.x.into(), origin.y.into(), size.width.into(), size.height.into()]);
                placed.left = left;
            });
            cx.notify();
        }
    }

    fn dragged(&self, spec: &Spec) -> Option<(Bounds<Pixels>, bool)> {
        self.grab.as_ref().filter(|grab| grab.spec.id == spec.id)?.now
    }

    fn find(&self, id: &str) -> Option<&Placed> {
        self.placed.iter().find(|placed| placed.id == id)
    }
}

impl Spec {
    /// Its name, with the plugin it is from.
    fn name(&self, cx: &App) -> SharedString {
        let title = self.title.text(cx);
        self.credit.as_ref().map_or_else(|| title.clone(), |credit| credit.of(&title, cx))
    }

    /// Its picture or its glyph, by the whole of which a plugin's dock is told from ours.
    fn mark(&self, picture: f32, glyph: f32, color: Hsla) -> AnyElement {
        match &self.credit {
            Some(credit) => credit.picture(picture).into_any_element(),
            None => icon(self.icon.path(), glyph, color).into_any_element(),
        }
    }
}

impl Title {
    fn text(&self, cx: &App) -> SharedString {
        match self {
            Self::Ours(key) => t(cx, *key),
            Self::Said(text) => text.clone(),
        }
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
fn fit(bounds: Bounds<Pixels>, behaviour: Behaviour, screen: Size<Pixels>, left: bool) -> Bounds<Pixels> {
    let size = bounds.size.max(&behaviour.smallest.unwrap_or_default()).min(&screen);
    let top = px(if behaviour.body_moves { -HEADER } else { 0. });
    let x = match (behaviour.edge, left) {
        (true, true) => px(0.),
        (true, false) => screen.width - size.width,
        (false, _) => bounds.origin.x.clamp(px(0.), screen.width - size.width),
    };
    let y = bounds.origin.y.clamp(top, screen.height - size.height);
    Bounds::new(point(x, y), size)
}
