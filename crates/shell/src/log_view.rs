//! The log panel: every record of this run, filterable, selectable and copyable.

use std::{
    collections::{BTreeSet, VecDeque},
    sync::Arc,
};

use futures::StreamExt;
use gpui_kit::{
    App, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Hsla, IntoElement, KeyBinding, Modifiers, Render, SharedString,
    Subscription, Task, UniformListScrollHandle, Window, actions,
    base::SelectableText,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        scroll::ScrollableElement,
    },
    div,
    prelude::*,
    px, uniform_list,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Edge, Press, Size, Variant, WithTip, bar, button, chrome, icon, icon_button, list_row, pressable, styled, text, text_field, toggle,
    },
};

use super::{
    about::Link,
    ui::{
        assets::Icon,
        flash::flash,
        input::{input, slash},
        key,
        text::{Texts, t, tf},
    },
};
use i18n::{Arg, Key};
use journal::{Level, Record};

actions!(log_view, [CopyRows, SelectAllRows, CloseLog]);

const CONTEXT: &str = "log_view";
const LEVELS: [Level; 4] = [Level::Error, Level::Warn, Level::Info, Level::Debug];

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-c", CopyRows, Some(CONTEXT)),
        KeyBinding::new("ctrl-a", SelectAllRows, Some(CONTEXT)),
        KeyBinding::new("escape", CloseLog, Some(CONTEXT)),
    ]);
}

pub enum LogEvent {
    Toggled,
    Problems,
}

pub struct LogView {
    // Mirrors the journal's buffer, so filtering never holds its lock.
    all: VecDeque<Arc<Record>>,
    next_seq: u64,
    counts: [usize; LEVELS.len()],
    // The levels the user picked; none picked shows every level.
    picked: [bool; LEVELS.len()],
    query: String,
    rows: Vec<Arc<Record>>,
    selected: BTreeSet<u64>,
    // The last clicked record: the shift-click origin and the detail strip's content.
    anchor: Option<u64>,
    follow: bool,
    // Runs while the copy button shows its confirmation.
    copied: Option<Task<()>>,
    // The COPY n caption of the last count and texts revision.
    copy_label: Option<(usize, u64, SharedString)>,
    filter: Entity<InputState>,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
    open: bool,
    _relabel: Subscription,
    _pump: Task<()>,
}

impl EventEmitter<LogEvent> for LogView {}

fn slot(level: Level) -> usize {
    LEVELS.iter().position(|l| *l == level).unwrap_or(LEVELS.len() - 1)
}

fn look(level: Level, cx: &App) -> (Key, Hsla, Hsla) {
    let c = &tokens(cx).color;
    match level {
        Level::Error => (key::LOG_ERROR, c.danger.base, c.danger.ink),
        Level::Warn => (key::LOG_WARN, c.warning.base, c.warning.ink),
        Level::Info => (key::LOG_INFO, c.text_3, c.text_3),
        _ => (key::LOG_DEBUG, c.text_4, c.text_4),
    }
}

impl LogView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (filter, relabel) = input(key::LOG_FILTER, window, cx);
        cx.subscribe(&filter, |view, filter, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                view.query = filter.read(cx).value().to_lowercase();
                view.refilter(cx);
            }
        })
        .detach();
        let mut pings = journal::subscribe();
        let pump = cx.spawn(async move |view, cx| {
            loop {
                if view.update(cx, |view, cx| view.pull(cx)).is_err() || pings.next().await.is_none() {
                    break;
                }
            }
        });
        Self {
            all: VecDeque::new(),
            next_seq: 0,
            counts: [0; LEVELS.len()],
            picked: [false; LEVELS.len()],
            query: String::new(),
            rows: Vec::new(),
            selected: BTreeSet::new(),
            anchor: None,
            follow: true,
            copied: None,
            copy_label: None,
            filter,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            open: false,
            _relabel: relabel,
            _pump: pump,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = !self.open;
        if self.open {
            self.focus.focus(window, cx);
        }
        cx.emit(LogEvent::Toggled);
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            cx.emit(LogEvent::Toggled);
        }
    }

    /// Buffered errors and warnings, for the status bar.
    pub fn problems(&self) -> (usize, usize) {
        (self.counts[slot(Level::Error)], self.counts[slot(Level::Warn)])
    }

    fn pull(&mut self, cx: &mut Context<Self>) {
        let problems = self.problems();
        for record in journal::since(self.next_seq) {
            self.next_seq = record.seq + 1;
            self.counts[slot(record.level)] += 1;
            if self.passes(&record) {
                self.rows.push(record.clone());
            }
            self.all.push_back(record);
            if self.all.len() > journal::CAPACITY
                && let Some(old) = self.all.pop_front()
            {
                self.counts[slot(old.level)] -= 1;
                self.selected.remove(&old.seq);
                self.anchor = self.anchor.filter(|&anchor| anchor != old.seq);
                if self.rows.first().is_some_and(|row| row.seq == old.seq) {
                    self.rows.remove(0);
                }
            }
        }
        if problems != self.problems() {
            cx.emit(LogEvent::Problems);
        }
        if self.follow {
            self.scroll.scroll_to_bottom();
        }
        // Closed, only the counts show, and the page hears of them: a record must not redraw it.
        if self.open {
            cx.notify();
        }
    }

    fn passes(&self, record: &Record) -> bool {
        (!self.picked.contains(&true) || self.picked[slot(record.level)])
            && (self.query.is_empty()
                || record.message.to_lowercase().contains(&self.query)
                || record.source.to_lowercase().contains(&self.query))
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        self.rows = self.all.iter().filter(|record| self.passes(record)).cloned().collect();
        // A hidden row must not stay selected: copy would promise more than it copies.
        let rows = &self.rows;
        let visible = |seq: &u64| rows.binary_search_by_key(seq, |row| row.seq).is_ok();
        self.selected.retain(visible);
        self.anchor = self.anchor.filter(visible);
        cx.notify();
    }

    fn click(&mut self, seq: u64, modifiers: Modifiers, window: &mut Window, cx: &mut Context<Self>) {
        match self.anchor {
            Some(anchor) if modifiers.shift => {
                let span = anchor.min(seq)..=anchor.max(seq);
                self.selected = self.rows.iter().map(|row| row.seq).filter(|seq| span.contains(seq)).collect();
            }
            _ if modifiers.control => {
                if !self.selected.remove(&seq) {
                    self.selected.insert(seq);
                }
                self.anchor = Some(seq);
            }
            _ => {
                self.selected = BTreeSet::from([seq]);
                self.anchor = Some(seq);
            }
        }
        self.focus.focus(window, cx);
        cx.notify();
    }

    // The selection, or every visible row when nothing is selected.
    fn copy(&mut self, cx: &mut Context<Self>) {
        let lines: Vec<String> =
            self.rows.iter().filter(|row| self.selected.is_empty() || self.selected.contains(&row.seq)).map(|row| row.line()).collect();
        // An empty copy would only wipe the clipboard.
        if lines.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\n")));
        self.copied = Some(flash(cx, |view: &mut Self| view.copied = None));
        cx.notify();
    }

    // Empties the view only: the file keeps every record.
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.all.clear();
        self.rows.clear();
        self.counts = [0; LEVELS.len()];
        self.selected.clear();
        self.anchor = None;
        cx.emit(LogEvent::Problems);
        cx.notify();
    }

    // Made when the count or the language changes, not per repaint.
    fn copy_text(&mut self, cx: &App) -> SharedString {
        let count = self.selected.len();
        if count == 0 {
            return t(cx, key::LOG_COPY_ALL);
        }
        let revision = cx.global::<Texts>().revision();
        match &self.copy_label {
            Some((n, rev, text)) if *n == count && *rev == revision => text.clone(),
            _ => {
                let text = tf(cx, key::LOG_COPY, &[("count", Arg::Num(count as f64))]);
                self.copy_label = Some((count, revision, text.clone()));
                text
            }
        }
    }

    fn toolbar(&self, copy: SharedString, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let chips = LEVELS.into_iter().enumerate().map(|(slot, level)| {
            let (label, mark, _) = look(level, cx);
            let label = t(cx, label);
            let on = self.picked[slot];
            // As the kit's `toggle` looks, with the level's mark before its name.
            let (variant, role) = if on { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
            pressable(("log-level", slot), label.clone(), variant, role, Size::Sm, cx)
                .px(tk.u(2.))
                .gap(tk.u(1.5))
                .aria_toggled(on.into())
                .on_press(cx.listener(move |view, _, _, cx| {
                    view.picked[slot] = !on;
                    view.refilter(cx);
                }))
                .child(div().size(px(7.)).flex_none().bg(mark))
                .child(text(Text::Tag, label, cx))
                .child(text(Text::Tag, self.counts[slot].to_string(), cx).text_color(tk.color.text_4))
        });
        let flashed = self.copied.is_some();
        let (copy_label, copy_variant, copy_role) =
            if flashed { (t(cx, key::LOG_COPIED), Variant::Outline, Role::Accent) } else { (copy, Variant::Outline, Role::Neutral) };
        let field_h = tk.character.controls[Size::Sm as usize].height;
        h_flex()
            .h(px(48.))
            .flex_none()
            .pl(tk.u(4.))
            .pr(tk.u(2.))
            .gap(tk.u(2.5))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .child(text(Text::Heading, t(cx, key::LOG_TITLE), cx))
            .children(chips)
            .child(text_field(&self.filter, t(cx, key::LOG_FILTER)).flex_1().min_w(px(120.)).h(px(field_h)).leading(slash(cx)))
            .child(toggle("follow", t(cx, key::LOG_FOLLOW), self.follow, Size::Sm, cx).on_press(cx.listener(|view, _, _, cx| {
                view.follow = !view.follow;
                if view.follow {
                    view.scroll.scroll_to_bottom();
                }
                cx.notify();
            })))
            .child(button("copy", copy_label, copy_variant, copy_role, Size::Sm, cx).on_press(cx.listener(|view, _, _, cx| view.copy(cx))))
            .child(
                button("clear", t(cx, key::LOG_CLEAR), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(cx.listener(|view, _, _, cx| view.clear(cx))),
            )
            .child(button("folder", t(cx, key::LOG_FOLDER), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(|_, _, cx| {
                if let Some(dir) = journal::dir() {
                    cx.open_with_system(dir);
                }
            }))
            .child({
                // An icon: the toolbar already fills the narrowest window.
                icon_button("report", t(cx, key::ABOUT_BUG), icon(Icon::Bug.path(), 14., tk.color.text_3), 32., cx)
                    .on_press(|_, _, cx| Link::Bug.open(cx))
                    .tipped()
            })
            .child(
                icon_button("log-close", t(cx, key::CLOSE), icon(Icon::Close.path(), 12., tk.color.text_3), 32., cx)
                    .on_press(cx.listener(|view, _, _, cx| view.close(cx))),
            )
    }

    fn row(&self, record: &Record, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let seq = record.seq;
        let (label, mark, ink) = look(record.level, cx);
        let label = t(cx, label);
        let (line_color, tint) = match record.level {
            Level::Error => (tk.color.text_1, Some(tk.color.danger.soft)),
            Level::Warn => (tk.color.text_2, Some(tk.color.warning.soft)),
            Level::Info => (tk.color.text_2, None),
            _ => (tk.color.text_3, None),
        };
        let selected = self.selected.contains(&seq);
        list_row(("log-row", seq as usize), selected, cx)
            .rounded_none()
            .h(px(ROW_HEIGHT))
            .w_full()
            .px(tk.u(4.))
            .gap(tk.u(3.))
            .when_some(tint.filter(|_| !selected), |row, tint| row.no_hover().bg(tint))
            .on_click(cx.listener(move |view, event: &gpui_kit::ClickEvent, window, cx| {
                view.click(seq, event.modifiers(), window, cx);
            }))
            .child(text(Text::Code, record.time.format("%H:%M:%S%.3f").to_string(), cx).w(px(92.)).flex_none().text_color(tk.color.text_4))
            .child(
                h_flex()
                    .w(px(58.))
                    .flex_none()
                    .gap(tk.u(1.5))
                    .child(div().size(px(7.)).flex_none().bg(mark))
                    .child(text(Text::Tag, label, cx).text_color(ink)),
            )
            .child(text(Text::Code, record.source.clone(), cx).w(px(150.)).flex_none().truncate().text_color(tk.color.text_3))
            .child(text(Text::Code, record.message.clone(), cx).flex_1().min_w_0().truncate().text_color(line_color))
    }

    fn detail(&self, cx: &App) -> impl IntoElement {
        let tk = tokens(cx);
        let record = self.anchor.and_then(|seq| self.all.iter().find(|record| record.seq == seq));
        styled(bar(Edge::Top, cx), Text::Code, tk)
            .id("log-detail")
            .h(px(92.))
            .flex_none()
            .px(tk.u(4.))
            .py(tk.u(2.5))
            .overflow_y_scroll()
            .map(|strip| match record {
                // Keyed by record, so a selection never carries over to another one.
                Some(record) => {
                    strip.text_color(tk.color.text_1).child(SelectableText::new(("log-detail-text", record.seq as usize), record.line()))
                }
                None => strip.text_color(tk.color.text_4).child(t(cx, key::LOG_DETAIL_EMPTY)),
            })
    }
}

const ROW_HEIGHT: f32 = 26.;

impl Render for LogView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let copy = self.copy_text(cx);
        chrome(cx)
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .key_context(CONTEXT)
            .on_action(cx.listener(|view, _: &CopyRows, _, cx| view.copy(cx)))
            .on_action(cx.listener(|view, _: &SelectAllRows, _, cx| {
                view.selected = view.rows.iter().map(|row| row.seq).collect();
                cx.notify();
            }))
            .on_action(cx.listener(|view, _: &CloseLog, _, cx| view.close(cx)))
            .child(self.toolbar(copy, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        uniform_list(
                            "log-rows",
                            self.rows.len(),
                            cx.processor(|view, range: std::ops::Range<usize>, _, cx| {
                                let rows = view.rows[range].to_vec();
                                rows.iter().map(|record| view.row(record, cx).into_any_element()).collect::<Vec<_>>()
                            }),
                        )
                        .track_scroll(&self.scroll)
                        .size_full(),
                    )
                    .vertical_scrollbar(&self.scroll),
            )
            .child(self.detail(cx))
    }
}
