mod rows;

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use gpui::{
    App, Context, Entity, ScrollHandle, SharedString, Subscription, Task, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Role, tokens,
    widgets::{MeasuredRows, Press, Size, Variant, button, figure, rows, text_field},
};

use crate::sheet::{self, Item, Line, Outline};

#[derive(Default)]
pub struct Session {
    edition: usize,
    online: bool,
    values: Vec<u32>,
    drafts: HashMap<usize, String>,
}

impl Session {
    pub fn new(count: usize) -> Self {
        Self { values: vec![0; count], online: true, ..Self::default() }
    }
}

struct Pending {
    serial: u32,
    value: u32,
    _reply: Task<()>,
}

pub struct Mods {
    session: Session,
    items: Vec<Item>,
    search: Entity<InputState>,
    _search: Subscription,
    folded: HashSet<Line>,
    headings: HashMap<Line, [SharedString; 2]>,
    outline: Outline,
    total: SharedString,
    scroll: ScrollHandle,
    pending: HashMap<usize, Pending>,
    clock: Option<Task<()>>,
    signal: SharedString,
    ticks: u32,
    writes: u32,
    replies: u32,
    passes: u64,
    frames: u32,
    builds: u32,
    mounted: usize,
    peak: usize,
    editors: u32,
}

impl Mods {
    pub fn new(session: Session, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = sheet::fixture(session.values.len());
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(env!("panel-sheet-search")));
        let subscription = cx.subscribe(&search, |view, input, event, cx| {
            if matches!(event, InputEvent::Change) && view.search == input {
                view.folded.clear();
                view.rebuild(cx);
            }
        });
        let folded = HashSet::new();
        let outline = Outline::new(&items, "", &folded);
        let mut view = Self {
            session,
            items,
            search,
            _search: subscription,
            folded,
            headings: HashMap::new(),
            total: outline.matches.to_string().into(),
            outline,
            scroll: ScrollHandle::new(),
            pending: HashMap::new(),
            clock: None,
            signal: "0".into(),
            ticks: 0,
            writes: 0,
            replies: 0,
            passes: 1,
            frames: 0,
            builds: 0,
            mounted: 0,
            peak: 0,
            editors: 0,
        };
        view.link(cx);
        view
    }

    pub fn leave(&mut self) -> Session {
        self.pending.clear();
        self.clock = None;
        std::mem::take(&mut self.session)
    }

    fn rebuild(&mut self, cx: &mut Context<Self>) {
        self.outline = Outline::new(&self.items, &self.search.read(cx).value(), &self.folded);
        self.total = self.outline.matches.to_string().into();
        self.passes += 1;
        self.scroll.set_offset(Default::default());
        cx.notify();
    }

    fn link(&mut self, cx: &mut Context<Self>) {
        self.pending.clear();
        self.clock = self.session.online.then(|| {
            cx.spawn(async move |view, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_millis(500)).await;
                    if view
                        .update(cx, |view, cx| {
                            view.ticks += 1;
                            view.signal = view.ticks.to_string().into();
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });
    }

    fn send(&mut self, id: usize, value: u32, cx: &mut Context<Self>) {
        if !self.session.online {
            return;
        }
        self.writes += 1;
        let serial = self.writes;
        let edition = self.session.edition;
        let reply = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(Duration::from_millis(600)).await;
            let _ = view.update(cx, |view, cx| {
                if view.session.edition == edition && view.pending.get(&id).is_some_and(|p| p.serial == serial) {
                    view.pending.remove(&id);
                    view.session.values[id] = value;
                    view.replies += 1;
                    cx.notify();
                }
            });
        });
        self.pending.insert(id, Pending { serial, value, _reply: reply });
        cx.notify();
    }

    pub fn stats(&self, cx: &App) -> String {
        serde_json::json!({
            "edition": self.session.edition, "online": self.session.online, "count": self.items.len(),
            "matches": self.outline.matches, "lines": self.outline.lines.len(), "query": self.search.read(cx).value().as_str(),
            "passes": self.passes, "builds": self.builds, "frames": self.frames, "mounted": self.mounted,
            "peak": self.peak, "editors": self.editors, "offset": -f32::from(self.scroll.offset().y),
            "ticks": self.ticks, "writes": self.writes, "pending": self.pending.len(), "replies": self.replies,
            "values": &self.session.values[..6], "draft": self.session.drafts.get(&2),
        })
        .to_string()
    }
}

impl Render for Mods {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frames += 1;
        self.mounted = 0;
        let lines = self.outline.lines.clone();
        let run = MeasuredRows {
            scroll: self.scroll.clone(),
            count: lines.len(),
            revision: self.passes,
            estimate: px(64.),
            tabs: self.outline.tabs.clone(),
            retain: Vec::new(),
        };
        let list = rows().flex_none().measured(("sheet", self.session.edition), run, move |i, _| lines[i].key(), cx.processor(Self::row));
        let (status, role) =
            if self.session.online { (env!("panel-link-open"), Role::Success) } else { (env!("panel-link-lost"), Role::Warning) };
        let t = tokens(cx);
        let gap = t.u(2.);
        v_flex()
            .size_full()
            .bg(t.stage.base)
            .text_color(t.color.text_1)
            .child(
                h_flex()
                    .h(px(66.))
                    .flex_none()
                    .justify_center()
                    .gap(gap)
                    .child(button("link", status, Variant::Soft, role, Size::Sm, cx).on_press(cx.listener(|view, _, _, cx| {
                        view.session.online = !view.session.online;
                        view.link(cx);
                        cx.notify();
                    })))
                    .child(button("replace", env!("import-replace"), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
                        |view, _, window, cx| {
                            window.blur(cx);
                            let mut session = Session::new(view.items.len());
                            session.edition = view.session.edition + 1;
                            session.online = view.session.online;
                            // Count sends across replacement so resetting the sheet cannot hide a stale write.
                            *view = Self { writes: view.writes, ..Self::new(session, window, cx) };
                            cx.notify();
                        },
                    ))),
            )
            .child(
                h_flex()
                    .flex_none()
                    .px(gap)
                    .pb(gap)
                    .gap(gap)
                    .child(text_field(&self.search, env!("panel-sheet-search")).flex_1().min_w_0())
                    .child(figure(self.total.clone(), cx)),
            )
            .child(
                div()
                    .id(("viewport", self.session.edition))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px(gap)
                    .pb(gap)
                    .child(list),
            )
    }
}
