//! The mod list and its toolbar, shared between the page and the dock.

use client::{
    Load,
    library::{Choice, Game, Support},
    trainer::Sheet,
};
use gpui_kit::{
    Context, Div, IntoElement, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};

use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Rows, Size, Variant, button, callout, icon, keycap, rows, text, text_field},
};

use super::{CheatList, Printed, view::Scope};
use crate::{
    library::catalog_failed,
    run::{ended_callout, run_note},
    ui::{
        assets::Icon,
        input::clear_filter,
        key, notice_card,
        text::{failed, t, tf},
    },
};

impl CheatList {
    pub(super) fn cheats(&self, game: Option<&Game>, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (gap, docked) = (tk.u(3.), self.docked.is_some());
        let column = v_flex().flex_1().min_w_0().when(!docked, |column| column.gap(gap));
        let Some(game) = game else { return column };
        // Until the next run, whatever the game's trainer is now.
        let ended = ended_callout(self.runs.read(cx), &game.id, cx);
        let has_ended = ended.is_some();
        // A dock frames the list, which goes edge to edge there: what shows above it keeps off the dock's edges.
        let head = v_flex().gap(gap).when(docked, |head| head.p(gap)).children(ended);
        if game.support == Support::NoTrainer {
            let card = self.no_table(game, cx).unwrap_or_else(|| self.no_trainer(game, cx));
            return column.child(head.child(card));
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
            None if trainers.is_loading(&game.id) => return column.when(has_ended, |column| column.child(head)),
            _ => {
                let card = notice_card(t(cx, key::CHEATS_LOADING_TAG), t(cx, key::CHEATS_LOADING), t(cx, key::CHEATS_KEPT), cx);
                return column.child(head.child(card));
            }
        };
        let Some(printed) = self.printed.as_ref().filter(|printed| printed.sheet == sheet.id) else {
            return column.when(has_ended, |column| column.child(head));
        };
        let above = [
            self.table_header(game, sheet, cx).map(IntoElement::into_any_element),
            support_callout(game, cx).map(IntoElement::into_any_element),
            self.refusals_callout(game, cx).map(IntoElement::into_any_element),
            (!running)
                .then(|| match game.installed() {
                    true => run_note(self.runs.read(cx), &game.id, cx).map(IntoElement::into_any_element),
                    false => Some(text(Text::Meta, t(cx, key::CHEATS_NOT_INSTALLED), cx).text_color(tk.color.text_3).into_any_element()),
                })
                .flatten(),
            printed.notes.as_ref().map(|notes| self.notes(notes, sheet, cx).into_any_element()),
        ];
        let mut above = above.into_iter().flatten().peekable();
        let (list, depth) = (cx.weak_entity(), self.narrow_depth);
        column
            .on_children_prepainted(move |children, window, cx| {
                let next = children.last().and_then(|bounds| super::view::narrow_depth(bounds.size.width, cx));
                if depth != next {
                    let list = list.clone();
                    window.defer(cx, move |_, cx| {
                        _ = list.update(cx, |list, cx| {
                            if list.narrow_depth != next {
                                list.narrow_depth = next;
                                cx.notify();
                            }
                        });
                    });
                }
            })
            .when(has_ended || above.peek().is_some(), |column| column.child(head.children(above)))
            .on_key_down(cx.listener(Self::navigate))
            .child(self.form_at_point(cx))
            // Last: its width is the one measured above.
            .child(self.cheat_list(game, sheet, printed, cx))
    }

    /// Offers the trainers of the title's other releases and the picker for any other, to an installed game.
    fn no_trainer(&self, game: &Game, cx: &Context<Self>) -> Div {
        let library = self.library.read(cx);
        // Not "none yet": the catalog that would say is missing, and with it every trainer to choose.
        if let Some(failure) = library.catalog_failure() {
            return catalog_failed(failure, cx);
        }
        let tk = tokens(cx);
        let heading = tf(cx, key::CHEATS_NO_TRAINER, &[("game", Arg::Str(&game.name))]);
        let body = match game.others().next() {
            Some(other) => tf(cx, key::CHEATS_OTHER_STORE, &[("store", Arg::Str(&other.store))]),
            None => t(cx, key::CHEATS_NO_TRAINER_BODY),
        };
        let uses = game.others().enumerate().map(|(at, other)| {
            let (id, from) = (game.id.clone(), other.record.clone());
            button(
                ("use-trainer", at),
                tf(cx, key::CHEATS_USE_TRAINER, &[("store", Arg::Str(&other.store))]),
                Variant::Outline,
                Role::Neutral,
                Size::Sm,
                cx,
            )
            .on_press(cx.listener(move |list, _, _, cx| {
                list.library.update(cx, |library, cx| library.set_trainer(&id, Choice::record(&from), cx));
            }))
        });
        let id = game.id.clone();
        let other = button("other-trainer", t(cx, key::CHEATS_OTHER_TRAINER), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(move |list, _, window, cx| list.picker.update(cx, |picker, cx| picker.trainer(&id, window, cx))));
        notice_card(t(cx, key::CHEATS_NO_TRAINER_TAG), heading, body, cx)
            .when(game.installed(), |card| card.child(h_flex().flex_wrap().justify_center().gap(tk.u(2.)).children(uses).child(other)))
    }

    fn cheat_list(&self, game: &Game, sheet: &Sheet, printed: &Printed, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let projection = self.shown.as_ref().expect("prepared before rendering the sheet");
        let (shown, listing, filtering) = (projection.listing.shown, &projection.listing, projection.filtering);
        let toolbar = h_flex()
            .min_h(px(40.))
            .p(tk.u(3.))
            .gap(tk.u(2.))
            .child(self.collections_bar(projection, &self.trainers.read(cx).trainer_profile(&game.id).collections, cx))
            .child(self.view_tools(projection, cx))
            .child(self.saved_bar(&game.id, projection, cx));
        let search = text_field(&self.filter, t(cx, key::CHEATS_FILTER))
            .leading(icon(Icon::Search.path(), 14., tk.color.accent.ink))
            .flex_1()
            .min_w_0()
            .max_w(px(540.))
            .map(|field| {
                if self.filter.read(cx).value().is_empty() {
                    field.when(self.narrow_depth.is_none(), |field| {
                        field.trailing(keycap("filter-key", t(cx, key::CHEATS_FILTER_KEY), cx).py_0().h_full())
                    })
                } else {
                    field.trailing(clear_filter("clear-mods", &self.filter, cx))
                }
            });
        rows()
            .when(self.docked.is_some(), Rows::flush)
            .row(toolbar)
            .row(
                h_flex()
                    .py(tk.u(1.5))
                    .pl(tk.u(3.))
                    .pr(tk.u(2.))
                    .gap(tk.u(2.5))
                    .child(h_flex().flex_1().min_w_0().child(search))
                    .child(self.scopes(projection, cx))
                    .child(self.list_menu(sheet, listing.hidden, cx)),
            )
            .map(|rows| match self.strip(projection, cx) {
                Some(strip) => rows.row(strip),
                None => rows,
            })
            .row(self.columns(printed, projection, shown_text(shown, listing.total, cx), cx))
            .map(|rows| self.lines(rows, projection, cx))
            .when(shown == 0, |list| {
                let message = match projection.scope {
                    _ if listing.hidden_match && !filtering => key::CHEATS_ALL_HIDDEN,
                    _ if listing.hidden_match => key::CHEATS_NO_VISIBLE_MATCH,
                    Scope::Pinned => key::CHEATS_NO_PINNED,
                    Scope::Active if projection.running => key::CHEATS_NO_ACTIVE,
                    Scope::Active => key::CHEATS_NO_SAVED,
                    Scope::Collection(_)
                        if !projection.typed && self.collection(cx).is_some_and(|kept| kept.members().next().is_none()) =>
                    {
                        key::CHEATS_COLLECTION_EMPTY
                    }
                    Scope::All | Scope::Collection(_) => key::CHEATS_NO_MATCH,
                };
                let row = h_flex()
                    .flex_wrap()
                    .gap(tk.u(2.))
                    .px(tk.u(3.5))
                    .py(tk.u(4.))
                    .child(text(Text::Meta, t(cx, message), cx).text_color(tk.color.text_3));
                let categories = listing.hidden_match;
                list.row(row.when(categories || projection.scope != Scope::All, |row| {
                    let label = if categories { key::CHEATS_MENU_RESET_FILTERS } else { key::CHEATS_REFUSED_ALL };
                    row.child(button("show-all", t(cx, label), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(self.action(
                        cx,
                        move |list, _, window, cx| {
                            if categories {
                                list.to_trainer(cx, |trainers, game, cx| trainers.toggle_hidden(game, None, cx));
                            } else {
                                list.clear_filters(window, cx);
                            }
                        },
                    )))
                }))
            })
    }

    /// One for the run's refusals, not a toast each: the rows are marked, and Show them keeps only those.
    fn refusals_callout(&self, game: &Game, cx: &Context<Self>) -> Option<impl IntoElement> {
        let count = self.runs.read(cx).refusals(&game.id, cx)?.len();
        let title = tf(cx, key::CHEATS_REFUSED, &[("count", Arg::Num(count as f64))]);
        let caption = t(cx, if self.only_refused { key::CHEATS_REFUSED_ALL } else { key::CHEATS_REFUSED_SHOW });
        let show =
            button("refused-show", caption, Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(|list, _, window, cx| {
                let show = !list.only_refused;
                list.clear_text(window, cx);
                list.leave_edit(cx);
                list.only_refused = show;
            }));
        Some(callout(Role::Warning, title).description(t(cx, key::CHEATS_REFUSED_BODY)).glyph(Icon::Warn.path()).action(show))
    }

    pub(super) fn toggle_fold(&mut self, section: &str, cx: &mut Context<Self>) {
        self.to_trainer(cx, |trainers, game, cx| trainers.toggle_fold(game, section, cx));
    }
}

fn shown_text(shown: usize, total: usize, cx: &Context<CheatList>) -> SharedString {
    if shown < total {
        return tf(cx, key::CHEATS_FILTERED, &[("shown", Arg::Num(shown as f64)), ("total", Arg::Num(total as f64))]);
    }
    let padded = format!("{shown:02}");
    tf(cx, key::CHEATS_SHOWN, &[("shown", Arg::Str(&padded)), ("count", Arg::Num(shown as f64))])
}

fn support_callout(game: &Game, cx: &Context<CheatList>) -> Option<impl IntoElement> {
    let (title, body) = if game.retired() {
        (key::CHEATS_RETIRED, key::CHEATS_RETIRED_BODY)
    } else if game.update_pending() {
        (key::CHEATS_UPDATED, key::CHEATS_UPDATED_BODY)
    } else {
        return None;
    };
    Some(callout(Role::Warning, t(cx, title)).description(t(cx, body)).glyph(Icon::Warn.path()))
}
