mod results;
#[cfg(test)]
mod tests;
mod view;

use std::{collections::HashMap, rc::Rc, sync::Arc, time::Duration};

use client::{
    discovery::{Cursor, Search as Query, State},
    library::GameId,
};
use futures::{StreamExt, channel::mpsc, stream::BoxStream};
use gpui_kit::{
    App, Context, Entity, IntoElement, Pixels, Render, ScrollStrategy, SharedString, Size as Extent, Task, Window,
    component::{
        VirtualListScrollHandle,
        input::{InputEvent, InputState},
    },
    prelude::*,
};
use model::{
    ImportKind, ImportStep, Ref, SourceId,
    discovery::{Entry, Finder, QUERY_BYTES, Status},
};
use tweak_ui::{
    Role,
    widgets::{DialogHandle, Press, Size, Variant, button, dialog},
};

use crate::{
    library::{Indexed, Library, LibraryEvent},
    ui::{
        dialog::{Kept, headed, show_at},
        input::input,
        key,
        text::{content_locale, t, text, why},
    },
};
use results::Line;

/// The extension slot opens the same multi-site search as the game page.
pub struct Search {
    library: Entity<Library>,
    dialog: Option<DialogHandle>,
}

impl Search {
    pub fn new(finder: Arc<dyn Finder>, credit: crate::ui::Credit, library: Entity<Library>, cx: &mut Context<Self>) -> Self {
        library.update(cx, |lib, cx| lib.finder_slot(&finder, Some(credit), cx));
        cx.on_release(move |view, cx| view.library.update(cx, |lib, cx| lib.finder_slot(&finder, None, cx))).detach();
        Self { library, dialog: None }
    }
    pub fn leave(&mut self, _: &mut Context<Self>) {
        self.dialog = None;
    }
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        button("find-tables", t(cx, key::TABLES_FIND), Variant::Solid, Role::Accent, Size::Md, cx).on_press(cx.listener(
            |view, _, window, cx| {
                view.dialog = open(&view.library, None, window, cx);
            },
        ))
    }
}

fn destination(kinds: &[(SourceId, ImportKind)]) -> Option<&SourceId> {
    let mut matches = kinds.iter().filter(|(_, kind)| kind.extensions.iter().any(|ext| ext.eq_ignore_ascii_case("ct")));
    let (id, _) = matches.next()?;
    matches.next().is_none().then_some(id)
}

pub fn open(library: &Entity<Library>, game: Option<&GameId>, window: &mut Window, cx: &mut App) -> Option<DialogHandle> {
    let game = game.and_then(|id| library.read(cx).game(id)).map(|game| (game.id.clone(), game.name.to_string()));
    let view = cx.new(|cx| Results::new(library.clone(), game, window, cx));
    let field = view.read(cx).field.clone();
    let (body, close) = (view.clone(), view.downgrade());
    let dialog = dialog(t(cx, key::TABLES_FIND), move |handle, _, cx| {
        headed(t(cx, key::TABLES_FIND), 1032., Some(handle), body.clone(), cx).h(gpui_kit::px(680.)).max_h_full()
    })
    .on_close(move |_, cx| {
        _ = close.update(cx, |view, _| view.stop());
    });
    let handle = show_at(&field, dialog, window, cx);
    view.update(cx, |view, _| view.dialog = handle.clone());
    handle
}

struct Results {
    library: Entity<Library>,
    game: Option<(GameId, String)>,
    dialog: Option<DialogHandle>,
    field: Entity<InputState>,
    query: String,
    results: Query,
    submitted: bool,
    focus: Option<Ref>,
    scroll: VirtualListScrollHandle,
    lines: Vec<Line>,
    paged_at: (usize, Pixels),
    list_height: Pixels,
    starts: Vec<(usize, Pixels)>,
    sizes: Rc<Vec<Extent<Pixels>>>,
    expanded: Option<Files>,
    /// What was added here, with the table it became.
    added: HashMap<Ref, Ref>,
    receipt: Option<(String, model::Imported)>,
    error: Option<SharedString>,
    progress: Option<SharedString>,
    search: Option<(mpsc::UnboundedSender<BoxStream<'static, client::discovery::Reply>>, Task<()>)>,
    hint: SharedString,
    deadlines: HashMap<u64, SharedString>,
    wait: Option<Task<()>>,
    opening: Option<Task<()>>,
    intake: Option<Task<()>>,
}

struct Files {
    parent: Arc<Entry>,
    rows: Vec<Arc<Entry>>,
    cursor: Cursor,
    status: Status,
}

fn now() -> u64 {
    chrono::Utc::now().timestamp().max(0) as u64
}

impl Results {
    fn new(library: Entity<Library>, game: Option<(GameId, String)>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (field, relabel) = input(key::DISCOVERY_QUERY, window, cx);
        relabel.detach();
        if let Some(dialogs) = tweak_ui::widgets::Dialogs::of(window, cx) {
            dialogs
                .observe(window, cx, |view, _, cx| {
                    if !view.on_top(cx) {
                        view.wait = None;
                    } else if view.wait.is_none() {
                        view.schedule_retry(cx);
                    }
                })
                .detach();
        }
        let query = game.as_ref().map(|(_, name)| name.clone()).unwrap_or_default();
        field.update(cx, |field, cx| field.set_value(query.clone(), window, cx));
        cx.observe(&field, |view, field, cx| {
            let value = field.read(cx).value();
            if value.as_str() != view.query {
                view.stop();
                view.query = value.to_string();
                view.reset(cx);
                cx.notify();
            }
        })
        .detach();
        cx.subscribe_in(&field, window, |view, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                if let Some(id) = view.focus.clone() {
                    view.expand(&id, cx);
                } else {
                    view.submit(window, cx);
                }
            }
        })
        .detach();
        cx.subscribe(&library, |view, library, _: &Indexed, cx| {
            let lib = library.read(cx);
            if view
                .results
                .sites()
                .iter()
                .any(|site| !view.results.finder(&site.site.id).is_some_and(|old| lib.finders().any(|f| Arc::ptr_eq(&old, f))))
            {
                view.stop();
                view.reset(cx);
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&library, |view, _, event: &LibraryEvent, cx| {
            if let LibraryEvent::Deleted(id) = event {
                view.added.retain(|_, table| table != id);
                view.receipt.take_if(|(_, added)| added.offer.id == *id);
                cx.notify();
            }
        })
        .detach();
        let results = Query::new(library.read(cx).finders().cloned(), content_locale(cx), &query);
        Self {
            library,
            game,
            dialog: None,
            field,
            query,
            hint: view::hint(results.sites(), cx),
            results,
            submitted: false,
            focus: None,
            scroll: VirtualListScrollHandle::new(),
            lines: vec![],
            paged_at: Default::default(),
            list_height: gpui_kit::px(0.),
            starts: vec![],
            sizes: Rc::default(),
            expanded: None,
            added: HashMap::new(),
            receipt: None,
            error: None,
            progress: None,
            search: None,
            deadlines: Default::default(),
            wait: None,
            opening: None,
            intake: None,
        }
    }

    fn stop(&mut self) {
        self.search = None;
        if self.opening.take().is_some() || self.file_deadline().is_some() {
            self.expanded = None;
        }
        self.wait = None;
        self.results.stop();
    }

    fn reset(&mut self, cx: &App) {
        self.results = Query::new(self.library.read(cx).finders().cloned(), content_locale(cx), &self.query);
        self.expanded = None;
        self.focus = None;
        self.submitted = false;
        self.error = None;
        self.hint = view::hint(self.results.sites(), cx);
        self.lines.clear();
        self.paged_at = Default::default();
        self.starts.clear();
        self.sizes = Rc::default();
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }

    fn submit(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let running = self.busy();
        self.stop();
        if running {
            self.plan(cx);
            return;
        }
        self.reset(cx);
        if self.query.trim().is_empty() {
            return;
        }
        if self.query.len() > QUERY_BYTES {
            self.error = Some(t(cx, key::DISCOVERY_TOO_LONG));
            cx.notify();
            return;
        }
        self.submitted = true;
        let (send, replies) = mpsc::unbounded::<BoxStream<'static, client::discovery::Reply>>();
        self.search = Some((
            send,
            cx.spawn(async move |view, cx| {
                let mut replies = replies.flatten_unordered(None);
                while let Some(reply) = replies.next().await {
                    if view
                        .update(cx, |view, cx| {
                            view.results.apply(reply);
                            if view.on_top(cx)
                                && let Some((send, _)) = &view.search
                            {
                                _ = send.unbounded_send(view.results.onward());
                            }
                            view.plan(cx);
                        })
                        .is_err()
                    {
                        return;
                    }
                }
            }),
        ));
        self.request(false, cx);
    }

    fn busy(&self) -> bool {
        self.searching() || self.wait.is_some() || self.opening.is_some()
    }

    fn searching(&self) -> bool {
        self.results.sites().iter().any(|site| site.state == State::Searching && !site.more)
    }

    fn on_top(&self, cx: &App) -> bool {
        self.dialog.as_ref().is_some_and(|dialog| dialog.is_top(cx))
    }

    fn request(&mut self, retry: bool, cx: &mut Context<Self>) {
        if !self.on_top(cx) {
            return;
        }
        if let Some((send, _)) = &self.search {
            if !retry {
                self.paged_at = (self.results.rows().len(), self.scroll.base_handle().offset().y);
            }
            let replies = if retry { self.results.retry(now()) } else { self.results.more() };
            _ = send.unbounded_send(replies);
        }
        if retry && self.file_deadline().is_some_and(|until| until <= now()) {
            self.load_files(cx);
        }
        self.plan(cx);
    }

    fn file_deadline(&self) -> Option<u64> {
        match self.expanded.as_ref()?.status {
            Status::Busy { until } if self.opening.is_none() => Some(until),
            _ => None,
        }
    }

    fn schedule_retry(&mut self, cx: &mut Context<Self>) {
        let sites = self.results.sites().iter().filter_map(|s| if let State::Busy(u) = s.state { Some(u) } else { None });
        self.deadlines.clear();
        for until in sites.chain(self.file_deadline()) {
            self.deadlines.entry(until).or_insert_with(|| view::busy(until, cx));
        }
        if !self.on_top(cx) {
            return;
        }
        let delay = self.deadlines.keys().map(|until| view::refresh_in(until.saturating_sub(now()))).min();
        self.wait = delay.map(|seconds| {
            cx.spawn(async move |view, cx| {
                cx.background_executor().timer(Duration::from_secs(seconds)).await;
                _ = view.update(cx, |view, cx| {
                    if view.deadlines.keys().any(|until| *until <= now()) {
                        view.request(true, cx);
                    } else {
                        view.schedule_retry(cx);
                        cx.notify();
                    }
                });
            })
        });
    }

    fn expand(&mut self, id: &Ref, cx: &mut Context<Self>) {
        let Some(index) = self.results.position(id) else { return };
        self.opening = None;
        self.focus = Some(id.clone());
        if self.expanded.take().is_some_and(|f| f.parent.id == *id) {
            self.plan(cx);
            return;
        }
        let parent = self.results.rows()[index].clone();
        let file = parent.table;
        let rows = if file { vec![parent.clone()] } else { vec![] };
        self.expanded = Some(Files { parent, rows, cursor: Cursor::default(), status: Status::Ready });
        if !file {
            self.load_files(cx);
        }
        self.plan(cx);
    }

    fn load_files(&mut self, cx: &mut Context<Self>) {
        if self.opening.is_some() || !self.on_top(cx) {
            return;
        }
        let Some(files) = self.expanded.as_mut() else { return };
        let Some(work) = self.results.files(&files.parent.id, files.cursor.next.as_deref()) else { return };
        files.status = Status::Ready;
        self.opening = Some(cx.spawn(async move |view, cx| {
            let page = work.await;
            _ = view.update(cx, |view, cx| {
                view.opening = None;
                let Some(files) = view.expanded.as_mut() else { return };
                match page {
                    Ok(page) => {
                        files.cursor.turn(page.next, &page.status);
                        files.status = page.status;
                        let new = page.rows.into_iter().filter(|row| files.rows.iter().all(|had| had.id != row.id)).map(Arc::new);
                        let new = new.collect::<Vec<_>>();
                        files.rows.extend(new);
                    }
                    Err(error) => {
                        files.status = Status::Unavailable;
                        view.error = Some(why(cx, &error));
                    }
                }
                view.plan(cx);
            });
        }));
        cx.notify();
    }

    fn add(&mut self, file: &Arc<Entry>, cx: &mut Context<Self>) {
        if !self.dialog.is_open(cx)
            || self.intake.is_some()
            || self.added.contains_key(&file.id)
            || !self.expanded.as_ref().is_some_and(|f| f.rows.iter().any(|e| Arc::ptr_eq(e, file)))
        {
            return;
        }
        let library = self.library.read(cx);
        let Some(source) = destination(library.import_kinds()) else {
            self.error = Some(t(cx, key::DISCOVERY_UNAVAILABLE));
            cx.notify();
            return;
        };
        let Some(finder) = self.results.finder(&file.site) else { return };
        let mut intake = library.add_table(source, finder, file);
        let file = file.clone();
        self.progress = Some(crate::ui::text::tf(
            cx,
            key::TABLES_IN_PROGRESS,
            &[("file", i18n::Arg::Str(file.filename())), ("stage", i18n::Arg::Str(&t(cx, key::DISCOVERY_DOWNLOADING)))],
        ));
        self.error = None;
        self.intake = Some(cx.spawn(async move |view, cx| {
            while let Some(step) = intake.next().await {
                if view
                    .update(cx, |view, cx| {
                        match step {
                            ImportStep::Stage(stage) => {
                                let label = text(cx, &stage.name);
                                view.progress = Some(crate::ui::text::tf(
                                    cx,
                                    key::TABLES_IN_PROGRESS,
                                    &[("file", i18n::Arg::Str(file.filename())), ("stage", i18n::Arg::Str(&label))],
                                ));
                            }
                            ImportStep::Done(answer) => match answer {
                                Ok(receipt) => {
                                    view.added.insert(file.id.clone(), receipt.offer.id.clone());
                                    let name = if receipt.duplicate { receipt.name.clone() } else { file.filename().to_owned() };
                                    view.receipt = Some((name, receipt));
                                }
                                // The search may be another one by now.
                                Err(error) => view.error = Some(format!("{}: {}", file.filename(), why(cx, &error)).into()),
                            },
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            _ = view.update(cx, |view, cx| {
                view.progress = None;
                view.intake = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn use_added(&self, window: &mut Window, cx: &mut App) {
        if let (Some((game, _)), Some((_, table))) = (&self.game, &self.receipt)
            && self.library.update(cx, |library, cx| library.use_added(game, table, window, cx))
        {
            self.dialog.close(window, cx);
        }
    }
}
