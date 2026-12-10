//! The rows: pinned first, then the trainer's categories, each foldable; a filter over them.

use client::{
    Load,
    library::{Game, Support},
    trainer::{PINNED, Sheet},
};
use gpui_kit::{
    App, Context, Div, IntoElement, SharedString, Stateful,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};

use i18n::Arg;
use model::Kind;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Press, Row, Rows, Size, Variant, WithTip, anchor, button, callout, clipped, icon, icon_button, keycap, panel, rows, text, tip,
    },
};

use super::{CheatList, Printed, controls::column};
use crate::{
    hotkeys::caps,
    run::run_note,
    ui::{
        anchor,
        assets::Icon,
        input::filter,
        key,
        text::{failed, t, tf},
    },
};

impl CheatList {
    pub(super) fn cheats(&self, game: Option<&Game>, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (gap, docked) = (tk.u(3.), self.docked.is_some());
        let column = v_flex().flex_1().min_w_0().when(!docked, |column| column.gap(gap));
        // A dock frames the list, which goes edge to edge there: what shows above it keeps off the dock's edges.
        let head = v_flex().gap(gap).when(docked, |head| head.p(gap));
        let Some(game) = game else { return column };
        if game.support == Support::NoTrainer {
            return column.child(head.child(self.no_trainer(game, cx)));
        }
        let running = self.is_running(cx);
        let trainers = self.trainers.read(cx);
        let sheet = match trainers.get(&game.id) {
            Some(Load::Ready(sheet)) => sheet,
            Some(Load::Failed(failure)) => {
                let body = failed(cx, key::CHEATS_FAILED_BODY, failure);
                return column.child(head.child(notice_card(t(cx, key::CHEATS_FAILED_TAG), t(cx, key::CHEATS_FAILED), body, cx)));
            }
            // The disk answers within a frame or two: a card would only flash.
            None if trainers.is_loading(&game.id) => return column,
            _ => {
                let card = notice_card(t(cx, key::CHEATS_LOADING_TAG), t(cx, key::CHEATS_LOADING), t(cx, key::CHEATS_KEPT), cx);
                return column.child(head.child(card));
            }
        };
        let Some(printed) = self.printed.as_ref().filter(|printed| printed.game == game.id) else { return column };
        let above = [
            (game.support == Support::UpdatePending).then(|| update_callout(cx).into_any_element()),
            (!running).then(|| match game.installed() {
                true => run_note(self.runs.read(cx), &game.id, cx).into_any_element(),
                false => text(Text::Meta, t(cx, key::CHEATS_NOT_INSTALLED), cx).text_color(tk.color.text_3).into_any_element(),
            }),
            printed.notes.as_ref().map(|notes| self.notes(notes, sheet, cx).into_any_element()),
        ];
        let mut above = above.into_iter().flatten().peekable();
        column
            .when(above.peek().is_some(), |column| column.child(head.children(above)))
            .child(self.cheat_list(game, sheet, printed, running, cx))
    }

    /// Offers the trainers of the title's other releases and the picker for any other, to an installed game.
    fn no_trainer(&self, game: &Game, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let body = match game.others.first() {
            Some(other) => tf(cx, key::CHEATS_OTHER_STORE, &[("store", Arg::Str(&other.store))]),
            None => t(cx, key::CHEATS_NO_TRAINER_BODY),
        };
        let uses = game.others.iter().enumerate().map(|(at, other)| {
            let (id, from) = (game.id.clone(), other.record.id.clone());
            button(
                ("use-trainer", at),
                tf(cx, key::CHEATS_USE_TRAINER, &[("store", Arg::Str(&other.store))]),
                Variant::Outline,
                Role::Neutral,
                Size::Sm,
                cx,
            )
            .on_press(
                cx.listener(move |list, _, _, cx| list.library.update(cx, |library, cx| library.set_trainer(&id, Some(from.clone()), cx))),
            )
        });
        let id = game.id.clone();
        let other = button("other-trainer", t(cx, key::CHEATS_OTHER_TRAINER), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(move |list, _, window, cx| list.picker.update(cx, |picker, cx| picker.trainer(&id, window, cx))));
        notice_card(t(cx, key::CHEATS_NO_TRAINER_TAG), tf(cx, key::CHEATS_NO_TRAINER, &[("game", Arg::Str(&game.name))]), body, cx)
            .when(game.installed(), |card| card.child(h_flex().flex_wrap().justify_center().gap(tk.u(2.)).children(uses).child(other)))
    }

    fn cheat_list(&self, game: &Game, sheet: &Sheet, printed: &Printed, running: bool, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let query = self.filter.read(cx).value().trim().to_lowercase();
        let sections = sheet.sections().into_iter().map(|(id, cheats)| {
            let title = match id == PINNED {
                true => t(cx, key::CHEATS_PINNED),
                false => printed.rows[cheats[0]].category.clone(),
            };
            (id, title, cheats)
        });
        let mut number = 0;
        let mut shown = 0;
        // The tours point at the first row drawn's caps.
        let mut capped = false;
        let mut items: Vec<Row> = Vec::new();
        for (at, (id, title, cheats)) in sections.enumerate() {
            // Numbers are assigned before filtering and folding, so they stay stable.
            let cheats: Vec<_> = cheats
                .into_iter()
                .map(|index| {
                    number += 1;
                    (number, index)
                })
                .filter(|(_, index)| printed.rows[*index].search.contains(&query))
                .collect();
            if cheats.is_empty() {
                continue;
            }
            shown += cheats.len();
            // While filtering, a section with matches stays open and has no fold to press (as the remote panel).
            let fold = query.is_empty().then(|| sheet.folded.contains(id));
            let folded = fold == Some(true);
            items.push(self.section(at, (id, title), cheats.len(), fold, cx).into());
            if !folded {
                items.extend(cheats.into_iter().map(|row| {
                    let cap = !std::mem::replace(&mut capped, true);
                    self.cheat_row(row, sheet, printed, running, cap, cx).into()
                }));
            }
        }
        // The kit's rows: a hairline between two, none after the last, the outer ones round to the panel's corners.
        rows()
            .when(self.docked.is_some(), Rows::flush)
            .row(self.collections_bar(&game.id, sheet, running, cx))
            .row(
                filter(&self.filter, cx)
                    .h(px(38.))
                    .pl(tk.u(3.5))
                    .pr(tk.u(2.))
                    .gap(tk.u(2.5))
                    .child(keycap("filter-key", t(cx, key::CHEATS_FILTER_KEY), cx))
                    .child(text(Text::Meta, shown_text(shown, cx), cx).flex_none().text_color(tk.color.text_4))
                    .child(self.saved_bar(&game.id, sheet, running, cx)),
            )
            .rows(items)
            .when(shown == 0, |list| {
                list.row(text(Text::Meta, t(cx, key::CHEATS_NO_MATCH), cx).px(tk.u(3.5)).py(tk.u(4.)).text_color(tk.color.text_4))
            })
    }

    pub(super) fn toggle_fold(&mut self, section: &str, cx: &mut Context<Self>) {
        let Some(game) = self.selected(cx) else { return };
        self.trainers.update(cx, |trainers, cx| trainers.toggle_fold(&game, section, cx));
    }

    fn toggle_pin(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(game) = self.selected(cx) else { return };
        self.trainers.update(cx, |trainers, cx| trainers.toggle_pin(&game, index, cx));
    }

    fn section(&self, at: usize, (id, title): (&str, SharedString), count: usize, fold: Option<bool>, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let id = id.to_owned();
        h_flex()
            .h(px(36.))
            .flex_none()
            .px(tk.u(3.5))
            .gap(tk.u(2.5))
            .when(id == PINNED, |header| header.child(icon(Icon::Pin.path(), 13., tk.color.accent.ink)))
            .child(text(Text::Group, title.clone(), cx))
            .child(text(Text::Meta, format!("{count:02}"), cx).text_color(tk.color.text_4))
            .child(div().flex_1())
            .when_some(fold, |header, folded| {
                let chevron = if folded { Icon::ChevronRight } else { Icon::ChevronDown };
                header.child(
                    icon_button(("fold", at), title, icon(chevron.path(), 13., tk.color.text_3), 26., cx)
                        .on_press(cx.listener(move |list, _, _, cx| list.toggle_fold(&id, cx))),
                )
            })
    }

    /// `cap`: its caps are the tours' `CAP`.
    fn cheat_row(
        &self,
        (number, index): (usize, usize),
        sheet: &Sheet,
        printed: &Printed,
        running: bool,
        cap: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let tk = tokens(cx);
        let row = &printed.rows[index];
        let live = running && sheet.is_live(index);
        let pinned = sheet.pinned.contains(&index);
        let waits = sheet.waits(index);
        let settable = running && !waits && sheet.cheats()[index].kind != Kind::Unknown;
        let name_color = match (live, settable) {
            (true, _) => tk.color.text_1,
            (false, true) => tk.color.text_2,
            (false, false) => tk.color.text_3,
        };
        let pin_label = t(cx, if pinned { key::CHEATS_UNPIN } else { key::CHEATS_PIN });
        let pin_color = if pinned { tk.color.accent.ink } else { tk.color.text_4 };
        // The page shows both, whatever the dock's choices.
        let (numbers, hotkeys) = (self.docked.is_none_or(|docked| docked.numbers), self.docked.is_none_or(|docked| docked.hotkeys));
        let dot = div().size(px(7.)).flex_none().border_1().map(|dot| match live {
            true => dot.bg(tk.color.accent.base).border_color(tk.color.accent.base),
            false => dot.border_color(tk.color.stroke_2),
        });
        // GPUI repaints a hover style on its own only for an element with an id.
        h_flex()
            .id(("cheat", index))
            .h(px(42.))
            .flex_none()
            .px(tk.u(3.5))
            .gap(tk.u(3.))
            .map(|row| match live {
                true => row.bg(tk.color.accent.soft),
                false => row.hover(move |style| style.bg(tk.color.hover)),
            })
            .map(|row| match numbers {
                true => row.child(h_flex().w(px(48.)).flex_none().gap(tk.u(2.)).child(dot).child(
                    text(Text::Meta, format!("{number:02}"), cx).text_color(if live { tk.color.accent.ink } else { tk.color.text_4 }),
                )),
                false => row.child(dot),
            })
            .child(
                // Shrinks with the caps, in proportion to their widths.
                h_flex()
                    .flex_auto()
                    .min_w_0()
                    .gap(tk.u(2.))
                    .child(clipped(("cheat-name", index), Text::Name, row.name.clone()).min_w_0().text_color(name_color))
                    .when_some(row.tip.clone(), |name, text| {
                        name.child(div().id(("info", index)).child(icon(Icon::Info.path(), 13., tk.color.warning.ink)).tip(tip(text)))
                    })
                    .when_some(row.parent.as_ref().filter(|_| waits), |name, parent| {
                        let hint = tf(cx, key::CHEATS_WAITS, &[("name", Arg::Str(parent))]);
                        name.child(div().id(("waits", index)).child(icon(Icon::Info.path(), 13., tk.color.text_4)).tip(tip(hint)))
                    })
                    .child(
                        icon_button(("pin", index), pin_label, icon(Icon::Pin.path(), 12., pin_color), 22., cx)
                            .on_press(cx.listener(move |list, _, _, cx| list.toggle_pin(index, cx))),
                    ),
            )
            .when(hotkeys, |cheat| {
                let caps = caps(&self.hotkeys, &printed.game, sheet, index, &row.keys, &row.shared, cx);
                cheat.child(match cap {
                    true => anchor(anchor::CAP, caps).into_any_element(),
                    false => caps.into_any_element(),
                })
            })
            .child(h_flex().min_w(px(column(printed, tk))).flex_none().justify_end().gap(tk.u(2.)).child(self.control(
                index,
                sheet,
                printed,
                running && !waits,
                live,
                cx,
            )))
    }
}

fn shown_text(shown: usize, cx: &Context<CheatList>) -> SharedString {
    let padded = format!("{shown:02}");
    tf(cx, key::CHEATS_SHOWN, &[("shown", Arg::Str(&padded)), ("count", Arg::Num(shown as f64))])
}

fn notice_card(tag: SharedString, title: SharedString, body: SharedString, cx: &App) -> Div {
    let tk = tokens(cx);
    panel(cx)
        .flex()
        .flex_col()
        .items_center()
        .gap(tk.u(3.5))
        .px(tk.u(6.))
        .py(tk.u(14.))
        .child(text(Text::Eyebrow, tag, cx).text_color(tk.color.text_3))
        .child(text(Text::Title, title, cx).text_center().text_color(tk.color.text_1))
        .child(text(Text::Body, body, cx).max_w(px(420.)).text_center().text_color(tk.color.text_3))
}

fn update_callout(cx: &Context<CheatList>) -> impl IntoElement {
    callout(Role::Warning, t(cx, key::CHEATS_UPDATED)).description(t(cx, key::CHEATS_UPDATED_BODY)).glyph(Icon::Warn.path())
}
