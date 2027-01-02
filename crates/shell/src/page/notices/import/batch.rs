use std::ops::Range;

use client::library::ImportEnd;
use gpui_kit::{
    App, Context, Div, IntoElement, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
    uniform_list,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Dropdown, MenuEvent, Press, Size, Variant, button_with_icon, clipped, icon, spinner, text},
};

use super::{ImportDialog, foot, foot_button, hint};
use crate::{
    library::Batch,
    ui::{
        assets::Icon,
        key,
        select::select_face,
        text::{sized, t, text as said, tf, why},
    },
};

impl ImportDialog {
    pub(super) fn many(&self, batch: &Batch, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let label = t(cx, key::IMPORT_MANY_INTO);
        let game = batch.game.as_ref().and_then(|id| self.library.read(cx).game(id));
        let name = h_flex()
            .min_w_0()
            .gap(tk.u(2.))
            .when_some(game, |row, game| {
                row.child(
                    tweak_ui::widgets::picture(SharedString::from(game.name.clone()), game.thumbnail.clone().map(crate::ui::art::source))
                        .size(18.)
                        .decoration(),
                )
            })
            .child(clipped("name", Text::Name, batch.groups[batch.selected].clone()).min_w_0());
        let face = select_face("group", name, cx).w(tk.px(210.));
        let view = cx.weak_entity();
        let select = Dropdown::windowed(
            move |_| face,
            label.clone(),
            batch.groups.clone(),
            batch.selected,
            tk.px(240.),
            move |event, window, cx| {
                _ = view.update(cx, |view, cx| {
                    view.groups_open = matches!(event, MenuEvent::Open(true));
                    if let MenuEvent::Pick(at) = event {
                        view.library.update(cx, |library, cx| library.destination(at, window, cx));
                    }
                    cx.notify();
                });
            },
        )
        .open(self.groups_open);
        let rows = uniform_list(
            "files",
            batch.files.len(),
            cx.processor(|view, range: Range<usize>, _, cx| {
                let Some(batch) = view.library.read(cx).importing().and_then(|i| i.batch.as_ref()) else { return vec![] };
                range.filter(|at| *at < batch.files.len()).map(|at| file(batch, at, cx)).collect::<Vec<_>>()
            }),
        )
        .w_full()
        .h(tk.px(48. * batch.files.len().min(6) as f32));
        let mut bottom = foot(cx).flex_none().border_t_1().border_color(tk.color.stroke_1).pt(tk.u(3.5)).px(tk.u(4.5)).pb(tk.u(4.5));
        if let Some(game) = game.filter(|_| batch.imported > 0 && batch.unplaced == 0) {
            let joined = tf(cx, key::IMPORT_MANY_JOINED, &[("game", Arg::Str(&game.name))]);
            bottom = bottom.child(clipped("joined", Text::Hint, joined).text_color(tk.color.text_3).flex_1().min_w_0());
        }
        let more = button_with_icon(
            "more-files",
            t(cx, key::IMPORT_MANY_MORE),
            Icon::FileImport.path(),
            Variant::Outline,
            Role::Neutral,
            Size::Md,
            cx,
        )
        .on_press(cx.listener(|view, _, _, cx| {
            Batch::more(&view.library, cx);
        }));
        let done = batch.ended == batch.files.len();
        let close = foot_button(
            "done",
            if done { key::IMPORT_MANY_CLOSE } else { key::CANCEL },
            if done { Variant::Solid } else { Variant::Outline },
            Role::Accent,
            cx,
        )
        .on_press(cx.listener(|view, _, w, cx| view.close(w, cx)));
        let notice = h_flex()
            .gap(tk.u(2.))
            .min_h(tk.px(34.))
            .flex_none()
            .border_t_1()
            .border_color(tk.color.stroke_1)
            .child(icon(Icon::Info.path(), 14., tk.color.text_3))
            .child(hint(t(cx, key::IMPORT_SINGLE), cx).min_w_0());
        let body = v_flex()
            .min_h_0()
            .pt(tk.u(3.5))
            .px(tk.u(4.5))
            .child(
                h_flex()
                    .justify_between()
                    .flex_none()
                    .mb(tk.u(2.5))
                    .child(text(Text::Name, label, cx).text_color(tk.color.text_2))
                    .child(select),
            )
            .child(rows)
            .child(notice);
        v_flex()
            .min_h_0()
            .on_drop(cx.listener(|view, files: &gpui_kit::ExternalPaths, _, cx| {
                view.library.update(cx, |lib, cx| {
                    let Some(source) = crate::drop::table_source(files.paths(), lib.import_kinds()) else { return };
                    if let Some(batch) = lib.importing().and_then(|importing| importing.batch.as_ref()) {
                        lib.import_files(source, files.paths().to_vec(), batch.destination().clone(), cx);
                    }
                });
                cx.stop_propagation();
            }))
            .child(body)
            .child(bottom.child(more).child(close))
    }
}

fn file(batch: &Batch, at: usize, cx: &App) -> gpui_kit::Stateful<Div> {
    let tk = tokens(cx);
    let file = &batch.files[at];
    let (glyph, ink, words) = match &file.end {
        Some(ImportEnd::Imported { table, .. }) => {
            let mods = tf(cx, key::PAGE_TABLE_MODS, &[("count", Arg::Num(table.offer.cheats.into()))]);
            let label = if table.code.is_some() { tf(cx, key::IMPORT_MANY_CODE, &[("mods", Arg::Str(&mods))]) } else { mods };
            (Icon::Check, tk.color.success.ink, label)
        }
        Some(ImportEnd::AlreadyHere { group, .. }) => {
            let here = t(cx, key::IMPORT_MANY_HERE);
            let label = batch
                .group_name(*group)
                .map_or(here.clone(), |group| tf(cx, key::TABLES_IN_PROGRESS, &[("file", Arg::Str(group)), ("stage", Arg::Str(&here))]));
            (Icon::Minus, tk.color.text_3, label)
        }
        Some(ImportEnd::NotTable) => (Icon::Warn, tk.color.danger.ink, t(cx, key::DISCOVERY_NOT_TABLE)),
        Some(ImportEnd::Failed(error)) => (Icon::Warn, tk.color.danger.ink, why(cx, error)),
        Some(ImportEnd::Unplaced { reason, .. }) => (Icon::Warn, tk.color.warning.ink, unplaced(reason, cx)),
        None => {
            let words = file.stage.as_ref().map_or_else(SharedString::default, |stage| {
                if let Some((done, total)) = stage.bytes {
                    tf(cx, key::IMPORT_COPIED, &[("done", Arg::Str(&sized(cx, done))), ("total", Arg::Str(&sized(cx, total)))])
                } else {
                    said(cx, &stage.name)
                }
            });
            (Icon::Clock, tk.color.text_3, words)
        }
    };
    let glyph = if file.stage.is_some() {
        spinner(Icon::Sync.path(), 16., ink, cx).into_any_element()
    } else {
        icon(glyph.path(), 16., ink).into_any_element()
    };
    let color = if matches!(file.end, Some(ImportEnd::Failed(_) | ImportEnd::NotTable | ImportEnd::Unplaced { .. })) {
        ink
    } else {
        tk.color.text_3
    };
    h_flex()
        .id(("file", at))
        .role(gpui_kit::Role::ListItem)
        .aria_label(file.name.clone())
        .aria_description(words.clone())
        .w_full()
        .h(tk.px(48.))
        .border_t_1()
        .border_color(tk.color.stroke_1)
        .gap(tk.u(3.))
        .child(glyph)
        .child(
            v_flex()
                .min_w_0()
                .flex_1()
                .child(clipped("file-name", Text::Name, file.name.clone()))
                .child(clipped("outcome", Text::Hint, words).text_color(color)),
        )
}

pub(super) fn unplaced(reason: &model::Failure, cx: &App) -> SharedString {
    if reason.kind == model::FailureKind::Refused { t(cx, key::SOURCES_HELD) } else { why(cx, reason) }
}
