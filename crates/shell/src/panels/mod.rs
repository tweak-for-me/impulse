//! A plugin's screen: its view bound to what it reads, drawn by the kit's widgets alone. What was chosen, typed and
//! scrolled is the screen's own and outlives a new view.

mod draw;
mod fields;
mod lists;
mod page;
mod state;
#[cfg(test)]
mod tests;

use std::{
    collections::HashMap,
    rc::Rc,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use gpui_kit::{
    AnyElement, App, Context, EventEmitter, FocusHandle, Focusable, ImageSource, KeyDownEvent, Render, SharedString, Task, Window, div,
    prelude::*,
};
use model::panels::{Body, Kind, Pad, RowId, STATE, Snapshot, TIME, View};
use serde_json::{Value, json};
use tweak_ui::widgets::{Reach, Side};

use draw::At;
use fields::{Editor, Sliding};
use page::{Face, KindFace, Pressed};
use state::{Kept, Page};

/// A press on the screen, or a value it was given.
#[derive(Clone)]
pub struct Action {
    pub id: String,
    pub value: Value,
    /// Of the list's row it was made in.
    pub row: Option<Value>,
    /// What the screen's fields hold.
    pub input: Arc<Value>,
}

/// Where a name in a view leads: the plugin's own file, its host's, or a game's art.
pub type Pictures = Rc<dyn Fn(&str, &App) -> Option<ImageSource>>;

/// How much room a screen has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    /// One line of the status bar.
    Line,
    /// As tall as what it holds: a card, a dock.
    Card,
    /// All of its place; its lists scroll inside.
    Whole,
}

pub struct Panel {
    space: Space,
    pictures: Pictures,
    busy: bool,
    view: Option<Arc<View>>,
    /// What the host gave, without the screen's own roots.
    topics: Arc<Snapshot>,
    state: Arc<Value>,
    page: Rc<Page>,
    kept: Kept,
    editors: HashMap<SharedString, Editor>,
    /// The select that is open.
    open: Option<FocusHandle>,
    sliding: Option<Sliding>,
    /// The key of what takes the focus as soon as it is drawn; a list's is its chosen row.
    want: Option<SharedString>,
    /// What had the focus when last drawn, and the key it is asked for by.
    stood: Option<(FocusHandle, SharedString)>,
    /// What turns the tabs over from afar, on either side of them.
    bumpers: Option<[SharedString; 2]>,
    reach: Reach,
    focus: FocusHandle,
    clock: Option<Task<()>>,
    drawn: bool,
    /// The revision the focus was looked after for.
    settled: usize,
}

impl EventEmitter<Action> for Panel {}

impl Focusable for Panel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Panel {
    pub fn new(space: Space, pictures: Pictures, cx: &mut Context<Self>) -> Self {
        Self {
            space,
            pictures,
            busy: false,
            view: None,
            topics: Arc::default(),
            state: Arc::default(),
            page: Rc::default(),
            kept: Kept::default(),
            editors: HashMap::new(),
            open: None,
            sliding: None,
            want: None,
            stood: None,
            bumpers: None,
            reach: Reach::default(),
            focus: cx.focus_handle(),
            clock: None,
            drawn: false,
            settled: 0,
        }
    }

    pub fn busy(&mut self, busy: bool, cx: &mut Context<Self>) {
        if self.busy != busy {
            self.busy = busy;
            cx.notify();
        }
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        (self.view, self.clock, self.open, self.want, self.sliding) = (None, None, None, None, None);
        self.page = Rc::new(self.page.cleared());
        self.kept = Kept::default();
        self.editors.clear();
        cx.notify();
    }

    pub fn is_empty(&self) -> bool {
        self.page.is_empty()
    }

    pub fn is_large(&self) -> bool {
        self.view.as_ref().is_some_and(|view| view.large)
    }

    pub fn set_bumpers(&mut self, bumpers: [SharedString; 2], cx: &mut Context<Self>) {
        if self.bumpers.as_ref() != Some(&bumpers) {
            self.bumpers = Some(bumpers);
            cx.notify();
        }
    }

    /// What each button does now.
    pub fn hints(&self) -> impl Iterator<Item = (Pad, SharedString)> {
        self.page.hints.iter().map(|hint| (hint.pad, hint.label.clone()))
    }

    /// Whether it has a step to go back.
    pub fn goes_back(&self) -> bool {
        self.view.as_ref().is_some_and(|view| view.back.is_some())
    }

    /// A select of it is open.
    pub fn is_picking(&self) -> bool {
        self.open.is_some()
    }

    /// Whether a letter goes to a field of it.
    pub fn is_typing(&self, window: &Window, cx: &App) -> bool {
        self.editors.values().any(|editor| editor.has_focus(window, cx))
    }

    pub fn show(&mut self, view: Arc<View>, state: Arc<Value>, topics: Arc<Snapshot>, autofocus: bool, cx: &mut Context<Self>) {
        (self.state, self.topics) = (state, topics);
        if autofocus
            && self.view.is_none()
            && let Some(key) = &view.focus
        {
            self.want = Some(key.into());
        }
        self.view = Some(view);
        self.rebind(cx);
    }

    /// The same view over a state the plugin answered with.
    pub fn restate(&mut self, state: Arc<Value>, cx: &mut Context<Self>) {
        self.state = state;
        self.follow(STATE, cx);
    }

    pub fn bind(&mut self, topics: Arc<Snapshot>, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.topics, topics);
        if self.view.as_ref().is_some_and(|view| view.changed(&old, &self.topics)) {
            self.rebind(cx);
        }
    }

    fn follow(&mut self, root: &str, cx: &mut Context<Self>) {
        if self.view.as_ref().is_some_and(|view| view.reads(root)) {
            self.rebind(cx);
        }
    }

    fn rebind(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view.clone() else { return };
        let mut topics = (*self.topics).clone();
        topics.share(STATE, self.state.clone());
        if view.reads(TIME) {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
            topics.set(TIME, json!({ "now": now }));
        }
        self.page = Rc::new(self.page.next(&view, topics, &mut self.kept));
        self.editors.retain(|key, _| self.kept.holds(key));
        if self.is_empty() {
            self.wind(cx);
        }
        cx.notify();
    }

    /// A clock on the screen moves by itself, and only while it is drawn, or while it may be what the screen waits for.
    fn wind(&mut self, cx: &mut Context<Self>) {
        if self.clock.is_some() || !self.view.as_ref().is_some_and(|view| view.reads(TIME)) {
            return;
        }
        self.clock = Some(cx.spawn(async move |panel, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let again = panel.update(cx, |panel, cx| {
                    let moves = std::mem::take(&mut panel.drawn) || panel.is_empty();
                    if moves {
                        panel.rebind(cx);
                    } else {
                        panel.clock = None;
                    }
                    moves
                });
                if !matches!(again, Ok(true)) {
                    break;
                }
            }
        }));
    }

    fn tell(&mut self, action: &str, value: Value, row: Option<&RowId>, cx: &mut Context<Self>) {
        cx.emit(Action { id: action.to_owned(), value, row: row.map(Into::into), input: self.kept.input() });
    }

    /// `revision`: of the page the press was drawn on.
    fn press(&mut self, press: &Pressed, row: Option<&RowId>, revision: usize, cx: &mut Context<Self>) {
        if self.page.revision == revision && !press.disabled {
            self.tell(&press.action, press.value.clone(), row, cx);
        }
    }

    /// Rows share a template key. Their values belong to the plugin, never to the page's input.
    fn pick(&mut self, key: &SharedString, action: Option<&str>, value: &str, row: Option<&RowId>, cx: &mut Context<Self>) {
        if row.is_none() {
            if !self.kept.hold(key, value) {
                return;
            }
            self.rebind(cx);
        }
        if let Some(action) = action {
            self.tell(action, value.into(), row, cx);
        }
    }

    pub fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.view.as_ref().and_then(|view| view.focus.clone());
        match first.filter(|_| self.want.is_none()) {
            Some(first) => self.want = Some(first.into()),
            None => self.focus.focus(window, cx),
        }
        cx.notify();
    }

    /// The handle of what is drawn at `at`. The row it is in leads its list while it has the focus.
    fn stop(&mut self, at: &At, key: &SharedString, part: &'static str, window: &mut Window, cx: &mut Context<Self>) -> FocusHandle {
        let id = (gpui_kit::ElementId::from(key.clone()), part);
        let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle().tab_stop(true)).read(cx).clone();
        self.attend(at, key, &focus, window, cx);
        focus
    }

    fn attend(&mut self, at: &At, key: &SharedString, focus: &FocusHandle, window: &mut Window, cx: &mut Context<Self>) {
        let list = at.row.as_ref().map(|row| &row.list);
        let wanted = self.want.as_ref().is_some_and(|want| match &at.row {
            Some(row) => *want == row.list && row.leads,
            None => want == key,
        });
        if wanted {
            self.want = None;
            focus.focus(window, cx);
        }
        if focus.is_focused(window) {
            self.stood = Some((focus.clone(), list.unwrap_or(key).clone()));
            let (row, key) = (at.row.as_ref().filter(|row| !row.leads).cloned(), key.clone());
            cx.defer_in(window, move |panel, _, cx| {
                if let Some(row) = row {
                    panel.choose(&row.list, &row.id, cx);
                }
                if panel.kept.stand(&key) {
                    panel.follow(model::panels::FOCUS, cx);
                }
            });
        }
    }

    /// Once the page is drawn: the focus stays on nothing that is gone, or a controller has nothing to move. `wanted`: the
    /// frame drawn had a `want`; one that came since waits for its own.
    fn settle(&mut self, wanted: bool, window: &mut Window, cx: &mut Context<Self>) {
        if wanted && self.want.take().is_some() {
            self.reach.go(Side::Top, window, cx);
            return;
        }
        let gone = |(stood, _): &&(FocusHandle, SharedString)| stood.is_focused(window) && !self.focus.contains_focused(window, cx);
        let Some((_, key)) = self.stood.as_ref().filter(gone) else { return };
        let first = || self.view.as_ref().and_then(|view| view.focus.clone()).map(Into::into);
        self.want = if self.page.face(key).is_some() { Some(key.clone()) } else { first() };
        if self.want.is_none() {
            self.reach.go(Side::Top, window, cx);
        }
        cx.notify();
    }

    /// Of a controller, or a key that stands for it. Whether the screen had a use for it.
    pub fn pad(&mut self, pad: Pad, back: bool, cx: &mut Context<Self>) -> bool {
        match pad {
            Pad::X | Pad::Y => {
                let page = self.page.clone();
                let Some(press) = page.hints.iter().find(|hint| hint.pad == pad).and_then(|hint| hint.press.as_ref()) else { return false };
                self.press(press, None, page.revision, cx);
                true
            }
            Pad::Bumpers => self.turn(back, cx),
            // A is Enter on what has the focus, B the home's own.
            Pad::A | Pad::B => false,
        }
    }

    /// One step back inside the screen; not when it is at its first.
    pub fn back(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(back) = self.view.as_ref().and_then(|view| view.back.clone()) else { return false };
        self.tell(&back, Value::Null, None, cx);
        true
    }

    /// The first strip of tabs on the page: the one the bumpers turn.
    fn strip_key(&self) -> Option<SharedString> {
        let mut strip = None;
        self.view.as_ref()?.root.walk(&mut |node| {
            if strip.is_none() && matches!(&node.body, Body::Control(control) if matches!(control.kind, Kind::Tabs(_))) {
                strip = Some(SharedString::from(&node.key));
            }
        });
        strip.filter(|key| self.page.face(key).is_some())
    }

    /// To the tab before or after the current one.
    fn turn(&mut self, back: bool, cx: &mut Context<Self>) -> bool {
        let strip = self.strip_key();
        let page = self.page.clone();
        let Some(Face::Control(control)) = strip.as_ref().and_then(|key| page.face(key)) else { return false };
        let (Some(key), KindFace::Tabs(tabs)) = (strip, &control.kind) else { return false };
        let at = tabs.current.unwrap_or_default();
        let to = if back { at.checked_sub(1) } else { Some(at + 1) };
        if let Some(tab) = to.and_then(|to| tabs.rows.get(to)).filter(|_| !control.disabled) {
            self.pick(&key, control.action.as_deref(), &tab.id, None, cx);
        }
        true
    }

    fn keys(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let side = match event.keystroke.key.as_str() {
            "up" => Side::Top,
            "down" => Side::Bottom,
            "left" => Side::Left,
            "right" => Side::Right,
            _ => return,
        };
        if self.reach.go(side, window, cx) {
            cx.stop_propagation();
        }
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn = true;
        self.wind(cx);
        let wanted = self.want.is_some();
        if wanted || self.settled != self.page.revision {
            self.settled = self.page.revision;
            cx.on_next_frame(window, move |panel, window, cx| panel.settle(wanted, window, cx));
        }
        self.reach.clear();
        let page = self.page.clone();
        let root: Option<AnyElement> = page.root.as_ref().map(|root| self.draw(root, At::root(self.space), window, cx));
        div()
            .id("panel")
            .relative()
            .w_full()
            .min_w_0()
            .when(self.space == Space::Whole, |panel| panel.flex().flex_col().size_full().min_h_0().overflow_hidden())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::keys))
            .children(root)
            .children(self.busy.then(|| draw::busy(cx)))
    }
}
