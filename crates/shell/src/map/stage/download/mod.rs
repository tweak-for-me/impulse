//! The download of the pictures and clips of a map's pins: a view beside the stage, so its progress repaints no terrain.

mod job;

use std::mem;

use client::media::preload::{Include, MAX_PARALLEL, Plan, Progress};
use gpui_kit::{
    App, Bounds, Context, Div, Entity, IntoElement, Pixels, Render, SharedString, TextTransform, Window,
    base::{Align, ElementExt},
    component::{h_flex, v_flex},
    div, point,
    prelude::*,
    px, size,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{
        Dropdown, KEY_CONTEXT, MenuEvent, MultiSelection, Press, Side, Size, Slider, SliderLook, Variant, WithTip, badge, button, caption,
        checkbox, clipped, icon, icon_button, list_row, popover_at, pressable, progress, text, tip, well,
    },
};

use super::{Menu, Stage};
use crate::{
    Load,
    map::{
        BUTTON,
        board::{Board, BoardEvent},
    },
    ui::{
        assets::Icon,
        floating, key,
        text::{sized, t, tf},
    },
};
use job::{Draft, Job, Phase, fraction, percent};

const WIDTH: f32 = 300.;

fn file_count(n: usize, cx: &App) -> SharedString {
    let mut value = n.to_string();
    let mut end = value.len();
    while end > 3 {
        end -= 3;
        value.insert_str(end, &t(cx, key::NUMBER_GROUP));
    }
    value.into()
}

pub(in crate::map) struct DownloadView {
    stage: Entity<Stage>,
    board: Entity<Board>,
    // `⋯`'s place in the window, which the popover stands beside.
    beside: Bounds<Pixels>,
    job: Option<Job>,
    // The stage's: read in `render`, the stage would redraw this on every pan.
    menu: Menu,
    help: bool,
}

impl DownloadView {
    pub(in crate::map) fn new(stage: Entity<Stage>, cx: &mut Context<Self>) -> Self {
        let board = stage.read(cx).board.clone();
        cx.observe(&stage, |view, stage, cx| view.follow(stage.read(cx).menu, cx)).detach();
        // THIS SPOT offers a region while none transfers.
        cx.observe_self(|view, cx| {
            let transferring = view.transferring();
            view.stage.update(cx, |stage, cx| {
                if mem::replace(&mut stage.transferring, transferring) != transferring {
                    cx.notify();
                }
            });
        })
        .detach();
        cx.observe(&board, |view, board, cx| {
            if !matches!(board.read(cx).map, Load::Ready(_)) {
                view.clear(cx);
            }
        })
        .detach();
        cx.subscribe(&board, |view, _, event: &BoardEvent, cx| match event {
            // A download is of the map it began on.
            BoardEvent::Installed { first: true, .. } => view.clear(cx),
            BoardEvent::Installed { .. } => view.refresh(cx),
            _ => {}
        })
        .detach();
        Self { stage, board, beside: Bounds::default(), job: None, menu: Menu::Closed, help: false }
    }

    /// The popover is one of the stage's menus, one of which is open at a time.
    fn set_menu(&self, menu: Menu, cx: &mut Context<Self>) {
        self.stage.update(cx, |stage, cx| stage.set_menu(menu, cx));
    }

    /// The stage's menu changed: only a transfer under way outlives the popover.
    fn follow(&mut self, menu: Menu, cx: &mut Context<Self>) {
        let last = mem::replace(&mut self.menu, menu);
        if last == menu {
            return;
        }
        if last == Menu::Media {
            self.help = false;
            self.job.take_if(|job| !job.transferring());
        }
        cx.notify();
    }

    fn status(step: Progress) -> (Icon, Role) {
        if !step.finished() {
            (Icon::Download, Role::Accent)
        } else if step.full || step.failed != 0 {
            (Icon::Info, Role::Warning)
        } else {
            (Icon::Check, Role::Success)
        }
    }

    fn chip(&self, step: Progress, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (glyph, role) = Self::status(step);
        let ink = tk.color.tone(role).ink;
        let percent = Self::percent(step, cx);
        let line =
            h_flex().justify_between().child(icon(glyph.path(), 13., ink)).child(text(Text::Code, percent.clone(), cx).text_color(ink));
        let bar = progress("pin-download-bar", percent, fraction(step)).role(role).thin();
        let open = pressable("pin-download-chip", t(cx, key::MAP_DOWNLOAD_TITLE), Variant::Ghost, role, Size::Sm, cx)
            .size_full()
            .px(tk.u(2.))
            .aria_expanded(false)
            .child(v_flex().w_full().gap(tk.u(0.5)).child(line).child(bar))
            .on_press(cx.listener(|view, _, window, cx| {
                view.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
                view.set_menu(Menu::Media, cx);
            }));
        floating(cx).rounded(tk.radius(Radius::Base)).w(px(84.)).h(px(BUTTON)).child(open)
    }

    fn percent(step: Progress, cx: &App) -> SharedString {
        tf(cx, key::MAP_DOWNLOAD_PERCENT, &[("percent", Arg::Num(percent(step) as f64))])
    }

    fn parallel(value: u8, cx: &Context<Self>) -> Div {
        let label = t(cx, key::MAP_DOWNLOAD_PARALLEL);
        let row = h_flex()
            .justify_between()
            .gap(tokens(cx).u(2.))
            .child(clipped("pin-download-limit-label", Text::Body, label.clone()).min_w_0())
            .child(badge(value.to_string(), Role::Neutral));
        let view = cx.weak_entity();
        let slider = Slider::new("pin-download-parallel", label, value as f32, (1., MAX_PARALLEL as f32), move |n, _, cx| {
            _ = view.update(cx, |view, cx| view.set_parallel(n.round() as u8, cx));
        })
        .steps(MAX_PARALLEL)
        .look(SliderLook::Rail)
        .w_full();
        v_flex().gap(tokens(cx).u(1.)).child(row).child(slider)
    }

    fn volume(step: Progress, cx: &App) -> Div {
        let mut size = sized(cx, step.bytes);
        if let Some(total) = step.estimate.filter(|&n| !step.finished() && n > step.bytes) {
            size = tf(cx, key::MAP_DOWNLOAD_VOLUME, &[("size", Arg::Str(&size)), ("total", Arg::Str(&sized(cx, total)))]);
        }
        text(Text::Body, size, cx).text_color(tokens(cx).color.text_2)
    }

    fn estimate(step: Option<Progress>, cx: &App) -> Div {
        let cached = step.map(|s| file_count(s.cached, cx));
        let size = step.and_then(|s| s.estimate).map(|size| sized(cx, size));
        Self::summary(
            [
                (key::MAP_DOWNLOAD_CACHED, cached),
                (key::MAP_DOWNLOAD_ESTIMATE, size),
                (key::MAP_DOWNLOAD_BUDGET, step.map(|s| sized(cx, s.available))),
            ],
            cx,
        )
    }

    fn speed(step: Progress, cx: &App) -> Div {
        let speed = (step.per_second > 0).then(|| tf(cx, key::MAP_DOWNLOAD_SPEED, &[("size", Arg::Str(&sized(cx, step.per_second)))]));
        let eta = step.seconds_left().map(|seconds| {
            let (key, n) = match seconds {
                0..60 => (key::MAP_DOWNLOAD_SECONDS, seconds),
                60..5400 => (key::MAP_DOWNLOAD_MINUTES, (seconds + 30) / 60),
                _ => (key::MAP_DOWNLOAD_HOURS, seconds.saturating_add(1800) / 3600),
            };
            tf(cx, key, &[("n", Arg::Num(n as f64))])
        });
        Self::summary(
            [(key::MAP_DOWNLOAD_RATE, speed), (key::MAP_DOWNLOAD_ETA, eta), (key::MAP_DOWNLOAD_BUDGET, Some(sized(cx, step.available)))],
            cx,
        )
    }

    fn summary(cells: [(Key, Option<SharedString>); 3], cx: &App) -> Div {
        let tk = tokens(cx);
        well(cx).flex().gap(tk.u(1.)).px(tk.u(1.5)).py(tk.u(2.)).children(cells.into_iter().enumerate().map(|(at, (label, value))| {
            let ink = if value.is_some() { tk.color.text_1 } else { tk.color.text_2 };
            let value = value.unwrap_or_else(|| t(cx, key::MAP_DOWNLOAD_UNKNOWN));
            v_flex()
                .flex_1()
                .min_w_0()
                .text_center()
                .gap(tk.u(0.5))
                .child(caption(label.0, t(cx, label), Size::Md, cx).text_color(tk.color.text_2))
                .child(caption(("pin-download-value", at), value, Size::Md, cx).text_transform(TextTransform::None).text_color(ink))
        }))
    }

    fn regions(picker: &MultiSelection, open: bool, cx: &Context<Self>) -> Div {
        let label = t(cx, key::MAP_REGIONS);
        let head = h_flex()
            .h(px(24.))
            .justify_between()
            .child(caption("download-regions-label", label.clone(), Size::Md, cx).text_color(tokens(cx).color.text_2))
            .when(!picker.is_empty(), |row| {
                let picker = picker.clone();
                row.child(
                    button("download-all", t(cx, key::MAP_DOWNLOAD_WHOLE), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(move |view, _, _, cx| view.pick_region(&picker, None, cx))),
                )
            });
        let view = cx.weak_entity();
        let drawn = picker.clone();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            _ = view.update(cx, |view, cx| match event {
                MenuEvent::Open(open) => {
                    if let Some(draft) = view.draft_of(&drawn) {
                        draft.regions_open = open;
                        cx.notify();
                    }
                }
                MenuEvent::Pick(at) => view.pick_region(&drawn, Some(at), cx),
            });
        };
        // The popover's, less its pad on both sides.
        let width = px(WIDTH) - tokens(cx).u(3.) * 2.;
        let menu = Dropdown::windowed_multi("download-regions", label, picker.clone(), width, on_event, cx)
            .open(open)
            .when(open, |menu| menu.key_context(KEY_CONTEXT))
            .w_full();
        v_flex().gap(tokens(cx).u(1.)).child(head).child(menu)
    }

    fn options(plan: Option<&Plan>, mut include: Include, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let mut row = |key: Key, count: Option<usize>, field: fn(&mut Include) -> &mut bool| {
            let label = t(cx, key);
            let toggle = || {
                cx.listener(move |view, _, _, cx| {
                    cx.stop_propagation();
                    view.toggle_media(field, cx);
                })
            };
            let check = checkbox("check", label.clone(), *field(&mut include), cx).on_press(toggle());
            list_row(key.0, false, cx)
                .h(px(30.))
                .gap(tk.u(2.))
                .px(tk.u(1.5))
                .mx(-tk.u(1.5))
                .child(check)
                .child(clipped("name", Text::Body, label).flex_1().min_w_0().text_color(tk.color.text_1))
                .children(count.map(|n| badge(file_count(n, cx), Role::Neutral)))
                .on_click(toggle())
        };
        v_flex()
            .gap(tk.u(0.5))
            .child(row(key::MAP_DOWNLOAD_PICTURES, plan.map(Plan::pictures), |include| &mut include.pictures))
            .child(row(key::MAP_DOWNLOAD_VIDEOS, plan.map(Plan::videos), |include| &mut include.videos))
    }

    fn hint(label: Key, cx: &App) -> Div {
        text(Text::Body, t(cx, label), cx).text_color(tokens(cx).color.text_2)
    }

    /// Nothing for no file.
    fn warning(label: Key, count: usize, cx: &App) -> Option<Div> {
        let label = (count > 0).then(|| tf(cx, label, &[("count", Arg::Num(count as f64))]))?;
        Some(h_flex().child(badge(label, Role::Warning).outline(Some(Icon::Info.path()))))
    }

    fn head(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let close = icon_button("pin-download-close", t(cx, key::CLOSE), icon(Icon::Close.path(), 11., tk.color.text_3), 24., cx)
            .on_press(cx.listener(|view, _, _, cx| view.set_menu(Menu::Closed, cx)));
        let guidance = t(cx, key::MAP_DOWNLOAD_HINT);
        let help = icon_button("pin-download-help", t(cx, key::HELP), icon(Icon::Info.path(), 13., tk.color.text_3), 24., cx)
            .aria_description(guidance.clone())
            .aria_expanded(self.help)
            .on_press(cx.listener(|view, _, _, cx| {
                view.help = !view.help;
                cx.notify();
            }));
        let help = if self.help { help.into_any_element() } else { help.tip(tip(guidance)).into_any_element() };
        h_flex()
            .gap(tk.u(1.))
            .child(clipped("pin-download-title", Text::Name, t(cx, key::MAP_DOWNLOAD_TITLE)).min_w_0())
            .child(help)
            .child(close.ml_auto())
    }

    fn body(&self, job: &Job, cx: &Context<Self>) -> Div {
        let content =
            v_flex().gap(tokens(cx).u(2.5)).child(self.head(cx)).when(self.help, |body| body.child(Self::hint(key::MAP_DOWNLOAD_HINT, cx)));
        match &job.phase {
            Phase::Draft(draft) => Self::draft_body(content, draft, job.parallel.get(), cx),
            Phase::Transfer { step, .. } => Self::transfer_body(content, *step, job.parallel.get(), cx),
        }
    }

    /// What to download, what it takes, and the start.
    fn draft_body(content: Div, draft: &Draft, parallel: u8, cx: &Context<Self>) -> Div {
        let plan = draft.plan();
        let step = plan.map(|plan| plan.progress(draft.include));
        let content = content
            .children(draft.picker().map(|picker| Self::regions(picker, draft.regions_open, cx)))
            .child(Self::options(plan, draft.include, cx))
            .child(Self::estimate(step, cx))
            .children(Self::warning(key::MAP_DOWNLOAD_MISSING, step.map_or(0, |step| step.unavailable), cx));
        if plan.is_some_and(|plan| plan.pictures() + plan.videos() == 0) {
            return content.child(Self::hint(key::MAP_DOWNLOAD_EMPTY, cx));
        }
        if step.is_some_and(|step| step.available == 0) {
            return content.child(Self::hint(key::MAP_DOWNLOAD_FULL, cx));
        }
        let label = if step.is_some() { key::SETUP_DOWNLOAD } else { key::SETUP_CHECKING };
        let start = button("pin-download-start", t(cx, label), Variant::Solid, Role::Accent, Size::Md, cx)
            .on_press_unless(step.is_none_or(|step| step.total == 0), cx.listener(|view, _, _, cx| view.start(cx)))
            .aria_description(t(cx, key::MAP_DOWNLOAD_HINT));
        content.child(Self::parallel(parallel, cx)).child(start)
    }

    /// How far it is, how fast, and CANCEL or DONE.
    fn transfer_body(content: Div, step: Progress, parallel: u8, cx: &Context<Self>) -> Div {
        let (done, total) = (file_count(step.done, cx), file_count(step.total, cx));
        let stats = tf(cx, key::MAP_DOWNLOAD_PROGRESS, &[("done", Arg::Str(&done)), ("total", Arg::Str(&total))]);
        let (_, role) = Self::status(step);
        let bar = progress("pin-download-detail", stats.clone(), fraction(step)).role(role);
        let row = h_flex().justify_between().child(text(Text::Body, stats, cx)).child(badge(Self::percent(step, cx), role));
        let label = if step.finished() { key::DONE } else { key::CANCEL };
        let stop = button("pin-download-stop", t(cx, label), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(|view, _, _, cx| view.clear(cx)));
        content
            .child(row)
            .child(bar)
            .child(Self::volume(step, cx))
            .when(!step.finished(), |body| body.child(Self::speed(step, cx)).child(Self::parallel(parallel, cx)))
            .when(step.full, |body| body.child(Self::hint(key::MAP_DOWNLOAD_FULL, cx)))
            .children(Self::warning(key::MAP_DOWNLOAD_FAILED, step.failed, cx))
            .child(stop)
    }
}

impl Render for DownloadView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chip = match self.job.as_ref().map(|job| &job.phase) {
            Some(Phase::Transfer { step, .. }) if self.menu == Menu::Closed => Some(self.chip(*step, cx).occlude()),
            _ => None,
        };
        let (open, stage, view) = (self.job.is_some() && self.menu == Menu::Media, self.stage.downgrade(), cx.weak_entity());
        let content = view.clone();
        // Built inside the popover: a press on the regions' list is a press in it.
        let popover = popover_at(t(cx, key::MAP_DOWNLOAD_TITLE), "pin-download", self.beside, move |_, _, cx| {
            let body = content.update(cx, |view, cx| view.job.as_ref().map(|job| view.body(job, cx)));
            div().children(body.ok().flatten())
        })
        .absolute()
        .side(Side::Left)
        .align(Align::End)
        .width(px(WIDTH))
        .open(open)
        .on_open_change(move |open, _, cx| {
            if !open {
                _ = stage.update(cx, |stage, cx| stage.set_menu(Menu::Closed, cx));
            }
        });
        let measure = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            let side = px(BUTTON);
            let beside = Bounds::new(bounds.bottom_right() - point(side, side), size(side, side));
            if view.read_with(cx, |view, _| view.beside == beside).unwrap_or(true) {
                return;
            }
            let view = view.clone();
            // Not in a draw: a notify there would not repaint.
            window.defer(cx, move |_, cx| {
                _ = view.update(cx, |view, cx| {
                    view.beside = beside;
                    cx.notify();
                });
            });
        };
        let corner = v_flex().size_full().items_end().justify_end().pr(px(BUTTON) + tokens(cx).u(2.));
        corner.on_prepaint(measure).child(popover).children(chip)
    }
}
