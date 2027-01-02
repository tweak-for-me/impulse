//! One contribution, ordered messages, and only the last accepted state.

use std::{
    collections::VecDeque,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};

use futures::future::{self, Either};
use gpui_kit::{Context, Entity, EventEmitter, ImageSource, SharedString, Task, prelude::*};
use model::{
    Failure, FailureKind,
    extensions::{Active, Item, Message, Outcome, Reply, ResultRow, Slot, Update, Work},
};
use serde_json::Value;

use crate::{
    automation::{Changed, Fact, Topics},
    panels::{Action, Panel, Pictures, Space},
    ui::{Credit, art::source, text::content_locale},
};

use super::part::Seen;

const INTERACTIVE: Duration = Duration::from_secs(5);
const BUSY: Duration = Duration::from_millis(250);
/// With the network, beside the messages.
const LONG: Duration = Duration::from_secs(60);
/// Till a background part that has named no time of its own is tried again.
const AGAIN: Duration = Duration::from_secs(60);

/// What its place shows is another thing now: its view, its trouble, or nothing.
pub struct Ready;

/// A press asked for what Impulse did not do: its target is gone, or its owner refused.
pub struct Refused;

/// The last call failed. What the one before it drew stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub at: SystemTime,
    /// It ran out of time, else it failed.
    pub late: bool,
    /// When what is shown was drawn; none when nothing is.
    pub shown: Option<SystemTime>,
}

struct Pending {
    body: Message,
    topics: Arc<model::panels::Snapshot>,
    deadline: Instant,
}

struct Running {
    mounting: bool,
    _task: Task<()>,
}

pub struct Mount {
    pub active: Arc<Active>,
    pub item: Item,
    pub topics: Entity<Topics>,
    pub credit: Credit,
    pub results: Vec<ResultRow>,
    panel: Option<Entity<Panel>>,
    ready: bool,
    game: Option<u64>,
    state: Arc<Value>,
    pending: VecDeque<Pending>,
    running: Option<Running>,
    /// Its own long work, one at a time.
    work: Option<Task<()>>,
    timer: Option<Task<()>>,
    /// What its last answer said, or a failure would be its last tick.
    again: Duration,
    drawn: Option<SystemTime>,
    trouble: Option<Trouble>,
    seen: bool,
}

impl EventEmitter<Ready> for Mount {}
impl EventEmitter<Refused> for Mount {}

impl Mount {
    pub fn new(active: Arc<Active>, item: Item, topics: Entity<Topics>, credit: Credit, cx: &mut Context<Self>) -> Self {
        let space = match item.slot {
            Slot::Status => Space::Line,
            Slot::Home | Slot::Settings => Space::Whole,
            _ => Space::Card,
        };
        let panel = item.slot.visual().then(|| cx.new(|cx| Panel::new(space, pictures(&active, &topics), cx)));
        if let Some(panel) = &panel {
            cx.subscribe(panel, |mount, _, action: &Action, cx| {
                if mount.ready {
                    let Action { id, value, row, input } = action.clone();
                    mount.send(Message::Action { id, value, row, input }, cx);
                }
            })
            .detach();
            cx.observe(panel, |mount, panel, cx| mount.show(!panel.read(cx).is_empty(), cx)).detach();
        }
        if panel.is_some() || item.slot == Slot::Search {
            let mut locale = content_locale(cx);
            cx.observe_global::<crate::ui::text::Texts>(move |mount, cx| {
                let next = content_locale(cx);
                if locale != next {
                    locale = next;
                    if mount.item.slot != Slot::Info || mount.game.is_some() {
                        mount.reindex(cx);
                    }
                }
            })
            .detach();
            cx.subscribe(&topics, |mount, _, change: &Changed, cx| {
                let game = mount.game;
                mount.changed(cx);
                if (mount.item.slot == Slot::Search || game.is_some() && mount.game == game) && change.affects(mount.item.inputs.as_deref())
                {
                    mount.reindex(cx);
                }
            })
            .detach();
        }
        if item.slot == Slot::Automation {
            cx.subscribe(&topics, |mount, _, fact: &Fact, cx| {
                mount.send(Message::Event { name: fact.name, data: fact.data.clone() }, cx);
            })
            .detach();
        }
        let kept = active.guest.as_ref().and_then(|guest| guest.kept());
        kept.into_iter().for_each(|kept| topics.update(cx, |topics, cx| topics.keep(kept, cx)));
        let mut mount = Self {
            active,
            item,
            topics,
            credit,
            panel,
            ready: false,
            game: None,
            results: vec![],
            state: Arc::new(Value::Null),
            pending: VecDeque::new(),
            running: None,
            work: None,
            timer: None,
            again: AGAIN,
            drawn: None,
            trouble: None,
            seen: false,
        };
        if mount.item.slot == Slot::Info {
            mount.changed(cx);
        } else if mount.panel.is_some() || matches!(mount.item.slot, Slot::Background | Slot::Search) {
            mount.send(Message::Mount, cx);
        }
        mount
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let snapshot = self.topics.read(cx).snapshot(cx);
        if self.item.slot == Slot::Info {
            let game = snapshot.get("game").and_then(|g| g.get("game")).and_then(Value::as_u64);
            if self.game != game {
                self.game = game;
                self.state = Arc::new(Value::Null);
                self.withdraw(cx);
                if game.is_some() {
                    self.send(Message::Mount, cx);
                }
                return;
            }
        }
        if let Some(panel) = &self.panel {
            panel.update(cx, |panel, cx| panel.bind(snapshot, cx));
        }
    }

    fn reindex(&mut self, cx: &mut Context<Self>) {
        self.results.clear();
        self.pending.retain(|m| !matches!(m.body, Message::Mount));
        // Drop the obsolete provider call now, not after its next service request. Preserve user actions.
        if self.running.as_ref().is_some_and(|call| call.mounting) {
            self.next(cx);
        }
        self.send_after(Duration::from_millis(300), Message::Mount, cx);
    }

    fn send_after(&mut self, delay: Duration, body: Message, cx: &mut Context<Self>) {
        let delay = cx.background_executor().timer(delay);
        self.timer = Some(cx.spawn(async move |mount, cx| {
            delay.await;
            let _ = mount.update(cx, |mount, cx| mount.send(body, cx));
        }));
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        (self.running, self.work, self.timer) = (None, None, None);
        self.pending.clear();
        if let Some(panel) = &self.panel {
            panel.update(cx, |panel, cx| panel.busy(false, cx));
        }
    }

    fn withdraw(&mut self, cx: &mut Context<Self>) {
        self.cancel(cx);
        (self.drawn, self.trouble) = (None, None);
        if let Some(panel) = &self.panel {
            panel.update(cx, Panel::clear);
        }
    }

    pub(super) fn note_seen(&mut self, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.seen, true) {
            cx.emit(Seen);
        }
    }

    pub fn trouble(&self) -> Option<Trouble> {
        self.trouble
    }

    /// From the start, with the state it had.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        self.cancel(cx);
        self.send(Message::Mount, cx);
    }

    fn fail(&mut self, late: bool, cx: &mut Context<Self>) {
        self.trouble = Some(Trouble { at: SystemTime::now(), late, shown: self.drawn });
        cx.emit(Ready);
        cx.notify();
    }

    fn show(&mut self, ready: bool, cx: &mut Context<Self>) {
        if self.ready != ready {
            self.ready = ready;
            cx.emit(Ready);
        }
    }

    pub fn panel(&self) -> Option<Entity<Panel>> {
        self.panel.clone().filter(|_| self.ready && self.active.life.live())
    }

    pub fn press(&mut self, cx: &mut Context<Self>) {
        self.send(Message::Press { id: None }, cx);
    }

    pub fn pick(&mut self, row: &ResultRow, cx: &mut Context<Self>) {
        if self.results.contains(row) {
            self.send(Message::Press { id: Some(row.id.clone()) }, cx);
        }
    }

    fn send(&mut self, body: Message, cx: &mut Context<Self>) {
        if !self.active.life.live() || self.pending.len() >= 16 && body.allows_operations() {
            return;
        }
        let now = Instant::now();
        if body.allows_operations() && !self.topics.update(cx, |topics, _| topics.admit_message(now)) {
            return;
        }
        let topics = self.topics.read(cx).snapshot(cx);
        let deadline = now + self.budget(&body);
        self.pending.push_back(Pending { body, topics, deadline });
        if self.running.is_none() {
            self.next(cx);
        }
    }

    fn budget(&self, body: &Message) -> Duration {
        let long = matches!(self.item.slot, Slot::Background | Slot::Info | Slot::Search) && !body.allows_operations();
        if long { LONG } else { INTERACTIVE }
    }

    /// Before its own answer shows: that may read what it has just kept.
    fn keep(&self, cx: &mut Context<Self>) {
        if let Some(kept) = self.active.guest.as_ref().and_then(|guest| guest.kept()) {
            self.topics.update(cx, |topics, cx| topics.keep(kept, cx));
        }
    }

    fn next(&mut self, cx: &mut Context<Self>) {
        self.running = None;
        let Some(guest) = &self.active.guest else { return };
        // A press too old to act on is dropped. The plugin waits for the rest, which has all its time from now.
        while self.pending.front().is_some_and(|m| m.deadline <= Instant::now() && m.body.allows_operations()) {
            self.pending.pop_front();
        }
        let Some(Pending { body, topics, mut deadline }) = self.pending.pop_front() else { return };
        if !body.allows_operations() {
            deadline = Instant::now() + self.budget(&body);
        }
        let mounting = matches!(body, Message::Mount);
        let repeats = match body {
            Message::Tick => Some(Message::Tick),
            Message::Mount if self.item.slot == Slot::Background => Some(Message::Mount),
            _ => None,
        };
        let topics = if matches!(body, Message::Press { .. }) {
            self.topics.update(cx, |projection, cx| projection.for_press(topics, cx))
        } else {
            topics
        };
        let pressed = body.allows_operations();
        let busy = self.panel().filter(|_| matches!(body, Message::Action { .. })).map(|panel| {
            let after = deadline - INTERACTIVE + BUSY;
            let delay = cx.background_executor().timer(after.saturating_duration_since(Instant::now()));
            cx.spawn(async move |_, cx| {
                delay.await;
                panel.update(cx, |panel, cx| panel.busy(true, cx));
            })
        });
        let update =
            Update { item: self.item.id.clone(), message: body, topics, state: self.state.clone(), deadline, locale: content_locale(cx) };
        let answer = guest.update(update);
        let timeout = cx.background_executor().timer(deadline.saturating_duration_since(Instant::now()));
        let task = cx.spawn(async move |mount, cx| {
            let result = match future::select(answer, timeout).await {
                Either::Left((result, _)) => result,
                Either::Right(_) => Err(Failure::new(FailureKind::Offline)),
            };
            drop(busy);
            let _ = mount.update(cx, |mount, cx| {
                if let Some(panel) = &mount.panel {
                    panel.update(cx, |panel, cx| panel.busy(false, cx));
                }
                if !mount.active.life.live() {
                    return;
                }
                mount.keep(cx);
                match result {
                    Ok(reply) => mount.accept(reply, pressed, cx),
                    // `Offline` is a call past its deadline.
                    Err(failure) => {
                        mount.fail(failure.kind == FailureKind::Offline, cx);
                        repeats.into_iter().for_each(|body| mount.send_after(mount.again, body, cx));
                    }
                }
                mount.next(cx);
            });
        });
        self.running = Some(Running { mounting, _task: task });
    }

    /// Beside its other messages, the newest alone: a search typed on takes the place of the one before.
    fn start(&mut self, work: Work, cx: &mut Context<Self>) {
        let Some(guest) = &self.active.guest else { return };
        self.pending.retain(|m| !matches!(m.body, Message::Done { .. }));
        let (id, topics, state) = (work.id.clone(), self.topics.read(cx).snapshot(cx), self.state.clone());
        let (item, locale, deadline) = (self.item.id.clone(), content_locale(cx), Instant::now() + LONG);
        let answer = guest.update(Update { item, message: Message::Work(work), topics, state, deadline, locale });
        let timeout = cx.background_executor().timer(LONG);
        self.work = Some(cx.spawn(async move |mount, cx| {
            let result = match future::select(answer, timeout).await {
                Either::Left((Ok(reply), _)) => Outcome::Data(reply.state),
                Either::Left((Err(failure), _)) => Outcome::Error(if failure.kind == FailureKind::Offline { "offline" } else { "failed" }),
                Either::Right(_) => Outcome::Error("offline"),
            };
            let _ = mount.update(cx, |mount, cx| {
                mount.work = None;
                mount.keep(cx);
                mount.send(Message::Done { id, result }, cx);
            });
        }));
    }

    fn accept(&mut self, reply: Reply, pressed: bool, cx: &mut Context<Self>) {
        self.drawn = Some(SystemTime::now());
        if self.trouble.take().is_some() {
            cx.emit(Ready);
            cx.notify();
        }
        self.state = Arc::new(reply.state);
        if let Some(rows) = reply.results {
            self.results = rows;
        }
        if let Some(delay) = reply.again_seconds {
            self.again = Duration::from_secs(delay.into());
            self.send_after(self.again, Message::Tick, cx);
        }
        if let Some(panel) = &self.panel
            && let Some(view) = reply.view
        {
            let topics = self.topics.read(cx).snapshot(cx);
            // Home requests focus itself once nothing covers it.
            let autofocus = self.item.slot == Slot::Settings;
            panel.update(cx, |panel, cx| panel.show(view, self.state.clone(), topics, autofocus, cx));
        } else if let Some(panel) = &self.panel {
            panel.update(cx, |panel, cx| panel.restate(self.state.clone(), cx));
        }
        if let Some(work) = reply.work {
            self.start(work, cx);
        }
        let mut refused = false;
        for op in reply.operations {
            if !self.active.life.live() {
                break;
            }
            refused |= !self.topics.update(cx, |topics, cx| topics.admit(&op, cx));
        }
        if refused && pressed {
            cx.emit(Refused);
        }
    }
}

/// What a plugin's views name: its own file, one on its hosts, or a game's art from the library.
fn pictures(active: &Arc<Active>, topics: &Entity<Topics>) -> Pictures {
    let (active, topics) = (active.clone(), topics.downgrade());
    Rc::new(move |name, cx| match name.strip_prefix("art:") {
        Some(art) => topics.upgrade()?.read(cx).art(art, cx).map(source),
        None => active.address(name).map(|address| ImageSource::from(SharedString::from(address))),
    })
}
