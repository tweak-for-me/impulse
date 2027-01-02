use std::{cell::OnceCell, rc::Rc, sync::Arc};

use gpui_kit::{
    AnyElement, App, Context, Div, IntoElement, Pixels, SharedString,
    component::{h_flex, v_flex, v_virtual_list},
    hash, point,
    prelude::*,
    px, size,
};
use i18n::Arg;
use model::discovery::{Entry, Status, Target};
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{Press, Size, Variant, button, clipped, icon, list_option, skeleton, text},
};

use super::{Results, view::external};
use crate::ui::{
    assets::Icon,
    key,
    text::{sized, t, tf},
};

pub(super) enum Line {
    Result(Arc<Entry>, OnceCell<Details>),
    File(Arc<Entry>, OnceCell<FileLabels>),
    End,
    Loading,
    Next,
}

impl Line {
    const fn height(&self) -> f32 {
        match self {
            Self::Result(..) | Self::Loading => 54.,
            Self::File(..) | Self::Next => 42.,
            Self::End => 46.,
        }
    }
}

pub(super) struct Details {
    author: Option<SharedString>,
    games: Option<SharedString>,
    date: SharedString,
    version: SharedString,
    detail: SharedString,
}

impl Details {
    fn new(row: &Entry, cx: &App) -> Self {
        let author = row.author.as_ref().map(|name| tf(cx, key::DISCOVERY_BY, &[("author", Arg::Str(name))]));
        let games = row.games.filter(|n| *n > 1).map(|count| tf(cx, key::DISCOVERY_GAMES, &[("count", Arg::Num(count.into()))]));
        let date = date(row, cx);
        let version = row.version.clone().map(SharedString::from).unwrap_or_else(|| t(cx, key::DISCOVERY_NOT_SAID));
        let detail =
            description(&[author.as_deref().unwrap_or_default(), games.as_deref().unwrap_or_default(), &version, &date, &row.host]);
        Self { author, games, date, detail, version }
    }
}

pub(super) struct FileLabels {
    filename: SharedString,
    size: SharedString,
    date: SharedString,
    detail: SharedString,
    available: bool,
}

impl FileLabels {
    fn new(file: &Entry, cx: &App) -> Self {
        let available = file.can_confirm();
        let size = file.size.map(|bytes| sized(cx, bytes)).unwrap_or_default();
        let date = date(file, cx);
        let status = if available { SharedString::default() } else { t(cx, key::DISCOVERY_NOT_TABLE) };
        let detail = description(&[&size, &date, &status]);
        Self { filename: file.filename().into(), size, date, detail, available }
    }
}

fn description(parts: &[&str]) -> SharedString {
    parts.iter().copied().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ").into()
}

fn auto_page(rows: usize, offset: Pixels, previous: (usize, Pixels)) -> bool {
    rows > previous.0 && offset < previous.1
}

fn shift(old: Pixels, new: Pixels, offset: Pixels, height: Pixels, room: Pixels) -> Pixels {
    let top = old + offset;
    if top + height > px(0.) && top < room { old - new } else { px(0.) }
}

impl Results {
    pub(super) fn plan(&mut self, cx: &mut Context<Self>) {
        self.schedule_retry(cx);
        let tk = tokens(cx);
        let scroll = self.scroll.base_handle();
        let old_focus = self.focus.as_ref().and_then(|id| {
            self.starts.iter().find_map(|&(line, y)| matches!(&self.lines[line],Line::Result(item, _) if &item.id==id).then_some(y))
        });
        let mut lines = Vec::new();
        for row in self.results.rows() {
            lines.push(Line::Result(row.clone(), OnceCell::new()));
            if let Some(files) = self.expanded.as_ref().filter(|f| f.parent.id == row.id) {
                lines.extend(files.rows.iter().map(|file| Line::File(file.clone(), OnceCell::new())));
                if !self.long_list() {
                    lines.push(Line::End);
                }
            }
        }
        if self.results.sites().iter().any(|site| site.more) && self.submitted {
            lines.push(Line::Next);
        } else if self.searching() {
            lines.extend((0..3).map(|_| Line::Loading));
        }
        let (mut sizes, mut y) = (Vec::with_capacity(lines.len()), px(0.));
        self.starts.clear();
        for (at, line) in lines.iter().enumerate() {
            let height = tk.px(line.height());
            if let Line::Result(row, _) = line {
                if let Some(old) = old_focus.filter(|_| self.focus.as_ref() == Some(&row.id)) {
                    let by = shift(old, y, scroll.offset().y, height, scroll.bounds().size.height);
                    scroll.adjust_for_reflow(point(px(0.), by));
                }
                self.starts.push((at, y));
            }
            sizes.push(size(px(0.), height));
            y += height;
        }
        self.list_height = y + tk.px(if self.long_list() { 74. } else { 28. });
        self.lines = lines;
        self.sizes = Rc::new(sizes);
        cx.notify();
    }

    // A long file list can scroll its safety notice out of view before Add is pressed.
    fn long_list(&self) -> bool {
        self.expanded.as_ref().is_some_and(|files| files.rows.len() > 3)
    }

    pub(super) fn list(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let header = h_flex()
            .h(tk.px(28.))
            .flex_none()
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .px(tk.u(3.))
            .gap(tk.u(4.))
            .text_color(tk.color.text_3)
            .child(text(Text::Eyebrow, t(cx, key::DISCOVERY_COL_TABLE), cx).flex_1())
            .child(text(Text::Eyebrow, t(cx, key::DISCOVERY_COL_VERSION), cx).w(tk.px(104.)))
            .child(text(Text::Eyebrow, t(cx, key::DISCOVERY_COL_DATE), cx).w(tk.px(96.)))
            .child(text(Text::Eyebrow, t(cx, key::DISCOVERY_COL_SITE), cx).w(tk.px(192.)));
        let list = v_virtual_list(cx.entity(), "found-tables", self.sizes.clone(), |view, range, _, cx| {
            range.filter_map(|at| view.lines.get(at).map(|line| view.line(line, at, cx))).collect()
        })
        .track_scroll(&self.scroll);
        v_flex()
            .flex_1()
            .max_h(self.list_height)
            .min_h_0()
            .child(header)
            .child(list.flex_1().w_full().min_h_0())
            .when(self.long_list(), |list| list.child(self.end(cx).flex_none()))
    }

    fn line(&self, line: &Line, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        match line {
            Line::Result(entry, labels) => self.result(entry, labels.get_or_init(|| Details::new(entry, cx)), cx),
            Line::File(file, labels) => self.file(file, labels.get_or_init(|| FileLabels::new(file, cx)), cx).into_any_element(),
            Line::End => self.end(cx).into_any_element(),
            Line::Loading => h_flex()
                .w_full()
                .h(tk.px(54.))
                .px(tk.u(3.))
                .border_b_1()
                .border_color(tk.color.stroke_1)
                .gap(tk.u(4.))
                .child(v_flex().flex_1().gap(tk.u(1.)).child(skeleton(cx).h(tk.px(10.)).w_1_2()).child(skeleton(cx).h(tk.px(8.)).w_1_3()))
                .children([104., 96., 192.].map(|w| h_flex().w(tk.px(w)).child(skeleton(cx).w(tk.px(70.)).h(tk.px(9.)))))
                .into_any_element(),
            Line::Next => {
                // A short or empty page leaves Next in view. Don't drain the site without a scroll.
                if auto_page(self.results.rows().len(), self.scroll.base_handle().offset().y, self.paged_at) {
                    let weak = cx.weak_entity();
                    let stamp = self.sizes.clone();
                    cx.defer(move |cx| {
                        _ = weak.update(cx, |view, cx| {
                            if Rc::ptr_eq(&stamp, &view.sizes) {
                                view.request(false, cx)
                            }
                        });
                    });
                }
                button(("more", at), t(cx, key::DISCOVERY_KEEP), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                    .on_press(cx.listener(|view, _, _, cx| view.request(false, cx)))
                    .into_any_element()
            }
        }
    }

    fn result(&self, row: &Arc<Entry>, labels: &Details, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let open = self.expanded.as_ref().is_some_and(|f| f.parent.id == row.id);
        let active = self.focus.as_ref() == Some(&row.id);
        let label = SharedString::from(row.name.clone());
        let mut details = h_flex().gap(tk.u(1.5)).min_w_0();
        if let Some(author) = &labels.author {
            details = details.child(clipped("by", Text::Hint, author.clone()).min_w_0());
        }
        if let Some(count) = &labels.games {
            details = details.child(text(Text::Hint, count.clone(), cx));
        }
        let id = row.id.clone();
        list_option(("result", hash(&id)), label.clone(), active || open, cx)
            .aria_expanded(open)
            .aria_description(labels.detail.clone())
            .aria_selected(active)
            .w_full()
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .when(open, |row| row.border_t_1().border_x_1().border_color(tk.color.stroke_2).rounded_t(tk.radius(Radius::Lg)))
            .h(tk.px(54.))
            .px(tk.u(3.))
            .gap(tk.u(4.))
            .text_color(tk.color.text_3)
            .child(v_flex().flex_1().min_w_0().child(clipped("result-name", Text::Name, label).text_color(tk.color.text_1)).child(details))
            .child(
                clipped("version", Text::Field, labels.version.clone())
                    .text_color(if row.version.is_some() { tk.color.text_2 } else { tk.color.text_4 })
                    .w(tk.px(104.)),
            )
            .child(clipped("date", Text::Hint, labels.date.clone()).text_color(tk.color.text_2).w(tk.px(96.)))
            .child(clipped("site", Text::Hint, SharedString::from(row.host.clone())).text_color(tk.color.text_2).w(tk.px(156.)))
            .child(
                icon(Icon::ChevronDown.path(), 16., tk.color.text_3)
                    .when(open, |arrow| {
                        arrow.with_transformation(gpui_kit::Transformation::rotate(gpui_kit::radians(std::f32::consts::PI)))
                    })
                    .w(tk.px(20.)),
            )
            .keeps_focus()
            .on_activate(cx.listener(move |view, _, _, cx| view.expand(&id, cx)))
            .into_any_element()
    }

    fn file(&self, file: &Arc<Entry>, labels: &FileLabels, cx: &Context<Self>) -> gpui_kit::Stateful<Div> {
        let tk = tokens(cx);
        let available = labels.available;
        let row = h_flex()
            .id(("finder-file", hash(&file.id)))
            .role(gpui_kit::Role::ListItem)
            .aria_label(labels.filename.clone())
            .aria_description(labels.detail.clone())
            .w_full()
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .h(tk.px(42.))
            .border_x_1()
            .bg(tk.color.selected)
            .px(tk.u(3.))
            .gap(tk.u(3.))
            .text_color(tk.color.text_3)
            .child(icon(if available { Icon::Table } else { Icon::File }.path(), 14., tk.color.text_3))
            .child(
                clipped(("filename", hash(&file.id)), Text::Code, labels.filename.clone())
                    .text_color(if available { tk.color.text_1 } else { tk.color.text_3 })
                    .flex_1()
                    .min_w_0(),
            )
            .child(clipped("size", Text::Field, labels.size.clone()).w(tk.px(54.)).text_right())
            .child(clipped("date", Text::Hint, labels.date.clone()).w(tk.px(90.)));
        let act = h_flex().w(tk.px(120.)).justify_end().gap(tk.u(1.5));
        let act = if self.added.contains_key(&file.id) {
            act.child(icon(Icon::Check.path(), 14., tk.color.success.ink))
                .child(text(Text::Hint, t(cx, key::DISCOVERY_ADDED), cx).text_color(tk.color.success.ink))
        } else if !available {
            act.child(text(Text::Hint, t(cx, key::DISCOVERY_NOT_TABLE), cx))
        } else {
            let file = file.clone();
            act.child(
                button(("add", hash(&file.id)), t(cx, key::DISCOVERY_ADD), Variant::Solid, Role::Accent, Size::Sm, cx)
                    .aria_description(labels.filename.clone())
                    .on_press_unless(self.intake.is_some(), cx.listener(move |view, _, _, cx| view.add(&file, cx))),
            )
        };
        row.child(act)
    }

    fn end(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let Some(files) = &self.expanded else { return h_flex() };
        let status = match &files.status {
            Status::Busy { until } => self.deadlines.get(until).cloned(),
            Status::Closed { .. } => Some(t(cx, key::DISCOVERY_SITE_CLOSED)),
            Status::Unavailable => Some(t(cx, key::DISCOVERY_SITE_UNAVAILABLE)),
            _ if self.opening.is_some() => Some(t(cx, key::DISCOVERY_LOADING)),
            _ if files.rows.is_empty() => Some(t(cx, key::DISCOVERY_SITE_NONE)),
            _ => None,
        };
        let page = match (&files.status, &files.parent.target) {
            (Status::Closed { page }, _) | (_, Target::Page(page)) => Some(page),
            _ => None,
        };
        h_flex()
            .w_full()
            .h(tk.px(46.))
            .border_x_1()
            .border_b_1()
            .border_color(tk.color.stroke_2)
            .rounded_b(tk.radius(Radius::Lg))
            .bg(tk.color.selected)
            .px(tk.u(3.))
            .gap(tk.u(2.))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .text_color(tk.color.text_3)
                    .when(!files.rows.is_empty(), |body| body.child(text(Text::Hint, t(cx, key::DISCOVERY_UNCHECKED), cx)))
                    .when_some(status, |body, label| body.child(text(Text::Hint, label, cx))),
            )
            .when(files.cursor.next.is_some() && self.opening.is_none() && files.status == Status::Ready, |row| {
                row.child(
                    button("more-files", t(cx, key::DISCOVERY_NEXT), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(|view, _, _, cx| view.load_files(cx))),
                )
            })
            .when_some(page, |row, url| row.child(external("open-page", t(cx, key::DISCOVERY_OPEN_PAGE), url, cx)))
    }
}

fn date(entry: &Entry, cx: &App) -> SharedString {
    entry
        .date
        .as_deref()
        .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .and_then(|d| d.and_hms_opt(12, 0, 0))
        .and_then(|d| crate::ui::text::day(cx, d.and_utc().timestamp().try_into().ok()?))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_scroll_with_new_results_requests_another_page() {
        let initial = (0, px(0.));
        assert!(!auto_page(0, px(0.), initial));
        assert!(!auto_page(3, px(0.), initial));
        assert!(auto_page(100, px(-20.), initial));
        let next = (100, px(-20.));
        assert!(!auto_page(100, px(-40.), next));
        assert!(!auto_page(101, px(-20.), next));
        assert!(auto_page(101, px(-40.), next));
    }

    #[test]
    fn inserting_results_keeps_the_focused_row_still_only_when_it_is_on_screen() {
        let by = |top, next| shift(px(top), px(next), px(-120.), px(56.), px(200.));
        assert_eq!(by(112., 224.), px(-112.));
        assert_eq!(by(224., 112.), px(112.));
        assert_eq!(by(0., 112.), px(0.));
        assert_eq!(by(320., 376.), px(0.));
    }
}
