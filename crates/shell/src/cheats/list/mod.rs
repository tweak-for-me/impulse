//! The mod list and its toolbar, shared between the page and the dock.

mod heads;
mod menu;
mod navigation;
mod notes;
mod picked;
mod table;

use client::{
    Load,
    library::{Game, Support},
    trainer::Sheet,
};
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, IntoElement, Pixels, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::Arg;
use model::StoreId;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Rows, Size, Variant, button, callout, icon, keycap, rows, text, text_field},
};

use super::{
    CheatList, Printed,
    shown::Shown,
    view::{Scope, narrow_depth},
};
use crate::{
    library::catalog_failed,
    run::{ended_callout, play_note, run_note},
    trainer::outdated,
    ui::{
        assets::Icon,
        input::clear_filter,
        key, notice_card,
        text::{failed, t, tf},
    },
};
pub(super) use heads::Counts;
pub(super) use picked::Picked;

impl CheatList {
    pub(super) fn cheats(&self, game: Option<&Game>, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let (gap, docked) = (tk.u(3.), self.docked);
        let column = v_flex().flex_1().min_w_0().when(!docked, |column| column.gap(gap));
        let Some(game) = game else { return column };
        // Until the next run, whatever the game's trainer is now.
        let ended = ended_callout(self.runs.read(cx), &game.id, cx);
        let has_ended = ended.is_some();
        // A dock frames the list, which goes edge to edge there: what shows above it keeps off the dock's edges.
        let head = v_flex().gap(gap).when(docked, |head| head.p(gap)).children(ended);
        if let Some(card) = self.placeholder(game, cx) {
            return column.child(head.children(play_note(self.runs.read(cx), &game.id, cx)).child(card));
        }
        let sheet = self.trainers.read(cx).sheet(&game.id);
        let Some((sheet, printed)) = sheet.zip(self.printed.as_ref()).filter(|(sheet, printed)| printed.sheet == sheet.id) else {
            return column.when(has_ended, |column| column.child(head));
        };
        let above = self.above(game, sheet, printed, cx);
        column
            .on_children_prepainted(self.measure(cx))
            .when(has_ended || !above.is_empty(), |column| column.child(head.children(above)))
            .on_key_down(cx.listener(Self::navigate))
            .child(self.form_at_point(cx))
            // Last: its width is the one measured above.
            .child(self.cheat_list(game, sheet, printed, cx))
    }

    /// What stands in for a list there is none of: `None` too while the disk is asked, which answers within a frame or
    /// two, as a card would only flash.
    fn placeholder(&self, game: &Game, cx: &Context<Self>) -> Option<Div> {
        if game.support == Support::NoTrainer {
            return Some(self.no_table(game, cx).unwrap_or_else(|| self.no_trainer(game, cx)));
        }
        let trainers = self.trainers.read(cx);
        match trainers.get(&game.id) {
            Some(Load::Ready(_)) => None,
            Some(Load::Failed(failure)) => {
                let body = failed(cx, key::CHEATS_FAILED_BODY, failure);
                Some(notice_card(t(cx, key::CHEATS_FAILED_TAG), t(cx, key::CHEATS_FAILED), body, cx))
            }
            None if trainers.is_loading(&game.id) => None,
            _ => Some(notice_card(t(cx, key::CHEATS_LOADING_TAG), t(cx, key::CHEATS_LOADING), t(cx, key::CHEATS_KEPT), cx)),
        }
    }

    /// The table's header, then what there is to know before using the list.
    fn above(&self, game: &Game, sheet: &Sheet, printed: &Printed, cx: &Context<Self>) -> Vec<AnyElement> {
        let not_installed = || text(Text::Meta, t(cx, key::CHEATS_NOT_INSTALLED), cx).text_color(tokens(cx).color.text_3);
        let idle = match game.installed() {
            _ if self.is_running(cx) => None,
            true => run_note(self.runs.read(cx), &game.id, cx).map(IntoElement::into_any_element),
            false => Some(not_installed().into_any_element()),
        };
        [
            self.table_header(game, sheet, cx).map(IntoElement::into_any_element),
            self.support_callout(game, cx).map(IntoElement::into_any_element),
            self.refusals_callout(game, cx).map(IntoElement::into_any_element),
            idle,
            printed.notes.as_ref().map(|notes| self.notes(notes, sheet, cx).into_any_element()),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Takes the list's width once it is laid out: the rows of a narrow one stand closer.
    fn measure(&self, cx: &Context<Self>) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
        let (list, drawn) = (cx.weak_entity(), self.narrow_depth);
        move |children, window, cx| {
            let depth = children.last().and_then(|bounds| narrow_depth(bounds.size.width, cx));
            if depth == drawn {
                return;
            }
            let list = list.clone();
            window.defer(cx, move |_, cx| {
                _ = list.update(cx, |list, cx| {
                    if list.narrow_depth != depth {
                        list.narrow_depth = depth;
                        cx.notify();
                    }
                });
            });
        }
    }

    /// Offers the trainers of the title's other releases and the picker for any other, to an installed game.
    fn no_trainer(&self, game: &Game, cx: &Context<Self>) -> Div {
        let library = self.library.read(cx);
        // Not "none yet": the catalog that would say is missing, and with it every trainer to choose.
        if let Some(failure) = library.catalog_failure() {
            return catalog_failed(failure, cx);
        }
        let tk = tokens(cx);
        let (heading, body) = if let Some(file) = game.unread() {
            let steam = game.install_in_use().and_then(|install| install.origin.store_id()).and_then(StoreId::steam_app);
            let body = if client::wine() && steam.is_some() { key::CHEATS_UNREAD_LINUX } else { key::CHEATS_UNREAD_BODY };
            (key::CHEATS_UNREAD, tf(cx, body, &[("file", Arg::Str(file))]))
        } else {
            let body = match game.others().next() {
                Some(other) => tf(cx, key::CHEATS_OTHER_STORE, &[("store", Arg::Str(&other.store))]),
                None => t(cx, key::CHEATS_NO_TRAINER_BODY),
            };
            (key::CHEATS_NO_TRAINER, body)
        };
        let heading = tf(cx, heading, &[("game", Arg::Str(&game.name))]);
        let uses = game.others().enumerate().map(|(at, other)| {
            let (id, from) = (game.id.clone(), other.record.id.clone());
            button(
                ("use-trainer", at),
                tf(cx, key::CHEATS_USE_TRAINER, &[("store", Arg::Str(&other.store))]),
                Variant::Outline,
                Role::Neutral,
                Size::Sm,
                cx,
            )
            .on_press(cx.listener(move |list, _, _, cx| {
                list.library.update(cx, |library, cx| library.set_trainer(&id, Some(&from), cx));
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
        let shown = self.shown.as_ref().expect("prepared before rendering the sheet");
        let listing = &shown.listing;
        let toolbar = h_flex()
            .min_h(px(40.))
            .p(tk.u(3.))
            .gap(tk.u(2.))
            .child(self.collections_bar(shown, &self.trainers.read(cx).trainer_profile(&game.id).collections, cx))
            .child(self.view_tools(shown, cx))
            .child(self.saved_bar(&game.id, shown, cx));
        let search = h_flex()
            .py(tk.u(1.5))
            .pl(tk.u(3.))
            .pr(tk.u(2.))
            .gap(tk.u(2.5))
            .child(h_flex().flex_1().min_w_0().child(self.search(cx)))
            .child(self.scopes(shown, cx))
            .child(self.list_menu(sheet, listing.hidden, cx));
        rows()
            .when(self.docked, Rows::flush)
            .row(toolbar)
            .row(search)
            .map(|rows| match self.strip(shown, cx) {
                Some(strip) => rows.row(strip),
                None => rows,
            })
            .row(self.columns(printed, shown, shown_text(listing.shown, listing.total, cx), cx))
            .map(|rows| self.lines(rows, shown, cx))
            .when(listing.shown == 0, |rows| rows.row(self.none_shown(shown, cx)))
    }

    fn search(&self, cx: &Context<Self>) -> impl IntoElement {
        text_field(&self.filter, t(cx, key::CHEATS_FILTER))
            .leading(icon(Icon::Search.path(), 14., tokens(cx).color.accent.ink))
            .flex_1()
            .min_w_0()
            .max_w(px(540.))
            .map(|field| {
                if !self.filter.read(cx).value().is_empty() {
                    field.trailing(clear_filter("clear-mods", &self.filter, cx))
                } else if self.narrow_depth.is_none() {
                    field.trailing(keycap("filter-key", t(cx, key::CHEATS_FILTER_KEY), cx).py_0().h_full())
                } else {
                    field
                }
            })
    }

    /// Why no row shows, and the way back to those there are.
    fn none_shown(&self, shown: &Shown, cx: &Context<Self>) -> Div {
        let (tk, hidden) = (tokens(cx), shown.listing.hidden_match);
        let empty = || self.collection(cx).is_some_and(|kept| kept.members().next().is_none());
        let message = match shown.scope {
            _ if hidden && !shown.filtering => key::CHEATS_ALL_HIDDEN,
            _ if hidden => key::CHEATS_NO_VISIBLE_MATCH,
            Scope::Pinned => key::CHEATS_NO_PINNED,
            Scope::Active if shown.running => key::CHEATS_NO_ACTIVE,
            Scope::Active => key::CHEATS_NO_SAVED,
            Scope::Collection(_) if !shown.typed && empty() => key::CHEATS_COLLECTION_EMPTY,
            Scope::All | Scope::Collection(_) => key::CHEATS_NO_MATCH,
        };
        let row = h_flex()
            .flex_wrap()
            .gap(tk.u(2.))
            .px(tk.u(3.5))
            .py(tk.u(4.))
            .child(text(Text::Meta, t(cx, message), cx).text_color(tk.color.text_3));
        if !hidden && shown.scope == Scope::All {
            return row;
        }
        let label = if hidden { key::CHEATS_MENU_RESET_FILTERS } else { key::CHEATS_REFUSED_ALL };
        let show = button("show-all", t(cx, label), Variant::Outline, Role::Neutral, Size::Sm, cx);
        row.child(show.on_press(self.action(cx, move |list, _, window, cx| match hidden {
            true => list.to_trainer(cx, |trainers, game, cx| trainers.toggle_hidden(game, None, cx)),
            false => list.clear_filters(window, cx),
        })))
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

    fn support_callout(&self, game: &Game, cx: &App) -> Option<impl IntoElement> {
        let (title, body) = if game.retired() {
            (key::CHEATS_RETIRED, t(cx, key::CHEATS_RETIRED_BODY))
        } else if game.update_pending() {
            (key::TRAINER_OUTDATED, outdated(self.trainers.read(cx), game, cx))
        } else {
            return None;
        };
        Some(callout(Role::Warning, t(cx, title)).description(body).glyph(Icon::Warn.path()))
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
