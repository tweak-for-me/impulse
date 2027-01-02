//! The search's dialog: its field, the providers' groups before anything is typed, then their rows ranked as one.

use client::search::rank;
use gpui_kit::{App, Context, IntoElement, Render, SharedString, Window, prelude::*};
use tweak_ui::widgets::{DialogHandle, Press};

use super::{Item, Provider};
use crate::ui::{
    choices::{Filter, SHOWN, area, body, choice_led, glyph_lead, grouped, tags},
    dialog::{Kept, listed, show},
    key,
    text::{Texts, t},
};

pub struct Search {
    providers: Vec<Box<dyn Provider>>,
    dialog: Option<DialogHandle>,
}

/// Each card owns its results until its exit ends, even if another opens first.
struct Open {
    dialog: Option<DialogHandle>,
    items: Vec<Item>,
    initial: Initial,
    plugins: Option<(usize, SharedString)>,
    filter: Filter,
}

#[derive(Default)]
struct Initial {
    rows: Vec<usize>,
    heads: Vec<(usize, SharedString)>,
}

impl Initial {
    fn append(&mut self, offset: usize, groups: Vec<(SharedString, Vec<usize>)>) {
        for (head, rows) in groups.into_iter().filter(|(_, rows)| !rows.is_empty()) {
            if self.rows.len() == SHOWN {
                break;
            }
            self.heads.push((self.rows.len(), head));
            self.rows.extend(rows.into_iter().take(SHOWN - self.rows.len()).map(|row| offset + row));
        }
    }
}

impl Search {
    pub fn new(providers: Vec<Box<dyn Provider>>) -> Self {
        Self { providers, dialog: None }
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (mut items, mut initial) = (Vec::new(), Initial::default());
        for provider in &self.providers {
            let found = provider.find(cx);
            initial.append(items.len(), found.groups);
            items.extend(found.items);
        }
        self.dismiss(window, cx);
        let view = cx.new(|cx| {
            let filter = Filter::new(key::PICKER_FIND_FILTER, Open::filter_mut, Open::refilter, Open::choose, window, cx);
            // Provider labels and search terms belong to the locale at open.
            cx.observe_global_in::<Texts>(window, |open: &mut Open, window, cx| open.dialog.close(window, cx)).detach();
            Open { dialog: None, items, initial, plugins: None, filter }
        });
        self.dialog = show(listed(key::PICKER_FIND_TITLE, 520., view.clone(), cx), window, cx);
        view.update(cx, |open, cx| {
            open.dialog = self.dialog.clone();
            open.filter.focus(window, cx);
            open.refilter(cx);
        });
    }

    pub fn dismiss(&mut self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }
}

impl Open {
    fn filter_mut(&mut self) -> Option<&mut Filter> {
        Some(&mut self.filter)
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.filter.query(cx);
        let rows = match query.is_empty() {
            true => self.initial.rows.clone(),
            false => {
                let mut rows = rank(&self.items, &query, SHOWN, |item| (&item.search, &item.english, item.tier as u8));
                let plugin = |&i: &usize| self.items[i].credit.is_some();
                rows.sort_by_key(plugin);
                self.plugins = rows.iter().position(plugin).map(|at| (at, t(cx, key::PLUGINS_GROUP)));
                rows
            }
        };
        self.filter.show(rows);
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx)
            && let Some(item) = self.items.get(index)
        {
            self.dialog.close(window, cx);
            (item.run)(window, cx);
        }
    }
}

impl Render for Open {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let blank = self.filter.query(cx).is_empty();
        let heads: &[(usize, SharedString)] = if blank { &self.initial.heads } else { self.plugins.as_slice() };
        let rows = self
            .filter
            .shown
            .iter()
            .enumerate()
            .map(|(row, &index)| {
                let item = &self.items[index];
                let head = heads.iter().take_while(|(first, _)| *first <= row).last().map(|(_, head)| head);
                let tag = if head == Some(&item.tag) { SharedString::default() } else { item.tag.clone() };
                let lead = item.credit.as_ref().map(|credit| credit.picture(16.).into_any_element());
                choice_led(
                    ("found", index),
                    item.name.clone(),
                    lead.or_else(|| item.icon.map(|glyph| glyph_lead(glyph, cx))),
                    row == self.filter.selected,
                    cx,
                )
                .on_activate(cx.listener(move |view, _, window, cx| view.choose(index, window, cx)))
                .child(tags(item.meta.clone(), tag, cx))
            })
            .collect();
        let title = t(cx, key::PICKER_FIND_TITLE);
        let at = heads.iter().map(|&(at, _)| at).collect();
        let field = self.filter.driving(title.clone(), at, Self::filter_mut, cx);
        let (scroll, selected) = (&self.filter.scroll, self.filter.selected);
        let list = grouped(area("found", scroll), title, rows, heads, selected, cx);
        body(None, key::PICKER_FIND, field, list, scroll, self.filter.shown.is_empty() && !blank, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_search_preserves_provider_order_and_caps_the_combined_groups() {
        let mut initial = Initial::default();
        initial.append(0, vec![("empty".into(), vec![]), ("games".into(), vec![4, 0])]);
        initial.append(8, vec![("plugins".into(), (0..4_000).collect())]);
        initial.append(4_008, vec![("late".into(), vec![0])]);
        assert_eq!(initial.heads, [(0, "games".into()), (2, "plugins".into())]);
        assert_eq!(initial.rows, [4, 0].into_iter().chain(8..56).collect::<Vec<_>>());
    }
}
