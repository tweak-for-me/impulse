//! The list's logical projection is independent of scrolling and game readouts.

use std::rc::Rc;

use client::{
    bindings::Target,
    profile::ModLayout,
    trainer::{Line, Listing, Sheet},
};
use gpui_kit::{App, Context, ElementId, SharedString, Window, prelude::*, px};
use tweak_ui::{
    tokens,
    widgets::{MeasuredRows, Row, Rows},
};

use super::{
    CheatList, Menu, Printed,
    heads::Counts,
    printed::Bindings,
    row::Draw,
    view::{Scope, View},
};
use crate::run::busy;

pub(super) struct Shown {
    pub listing: Listing,
    pub scope: Scope,
    /// By the text typed.
    pub typed: bool,
    /// By anything: the text, Show them or a tab other than All.
    pub filtering: bool,
    pub running: bool,
    pub active: bool,
    pub kept: usize,
    pub can_save: bool,
    pub can_reset: bool,
    pub held: Vec<bool>,
    pub caps: bool,
    pub view: View,
    first_cap: Option<usize>,
    revision: u64,
    keys: Rc<[ElementId]>,
    tabs: Rc<[usize]>,
    pub positions: Vec<Option<usize>>,
    cap: Option<(Target, usize)>,
}

impl Shown {
    pub fn contains(&self, index: usize) -> bool {
        self.positions.get(index).is_some_and(Option::is_some)
    }

    fn follow_cap(&mut self, target: Option<&Target>, sheet: &Sheet) {
        if self.cap.as_ref().map(|(previous, _)| previous) == target {
            return;
        }
        self.cap = target.filter(|_| self.caps).and_then(|target| {
            let id = match target {
                Target::Cheat { cheat, .. } | Target::Value { cheat, .. } => cheat,
                Target::Global(_) => return None,
            };
            let i = sheet.cheats().iter().position(|c| c.id == *id)?;
            Some((target.clone(), self.positions[i]?))
        });
    }
}

impl CheatList {
    pub(super) fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let running = self.is_running(cx);
        let Some(sheet) = self.sheet(cx) else { return };
        let Some(printed) = self.printed.as_mut() else { return };
        printed.recycle(Some(window), cx);
        if self.shown.is_none() {
            printed.filter(sheet, self.filter.read(cx).value());
        }
        let printed = self.printed.as_ref().expect("printed above");
        let caps = self.docked.is_none_or(|dock| dock.hotkeys) && busy(self.runs.read(cx), &printed.game, cx).is_none();
        if self.shown.as_ref().is_none_or(|shown| (shown.running, shown.caps) != (running, caps)) {
            self.shown = Some(self.project(sheet, printed, running, caps, cx));
        }
        let shown = self.shown.as_mut().expect("prepared above");
        shown.view.narrow_depth = self.narrow_depth;
        self.selection.take_if(|(i, _)| !shown.contains(*i));
        self.reveal = self.reveal.filter(|&i| shown.contains(i));
        let cap = self.hotkeys.read(cx).active_cap().filter(|target| target.trainer() == Some(&sheet.trainer));
        shown.follow_cap(cap, sheet);
        let lost_cap = cap.is_some() && shown.cap.is_none();
        let lost_menu = match self.menu {
            Some(Menu::Cheat(i)) => !running || !shown.contains(i),
            Some(Menu::Keys(i, _)) => !caps || !shown.contains(i),
            _ => false,
        };
        if lost_menu {
            self.menu = None;
        }
        if lost_cap {
            self.hotkeys.update(cx, |keys, cx| keys.cancel(cx));
        }
    }

    fn project(&self, sheet: &Sheet, printed: &Printed, running: bool, caps: bool, cx: &App) -> Shown {
        let results = printed.results.as_ref();
        let refused = self.runs.read(cx).refusals(&printed.game, cx).filter(|_| self.only_refused);
        let profile = self.trainers.read(cx).trainer_profile(&printed.game);
        let scope = self.scope(profile);
        let matches = |i: usize| {
            let include = match scope {
                Scope::All => true,
                Scope::Pinned => sheet.pinned.contains(&i),
                Scope::Active => running && sheet.lit(i),
            };
            include
                && results.is_none_or(|(_, matches)| matches[i])
                && refused.is_none_or(|marks| marks.contains_key(&i) || sheet.actions(i).any(|action| marks.contains_key(&action)))
        };
        let typed = results.is_some();
        let filtering = typed || refused.is_some() || scope != Scope::All;
        let listing = sheet.listing(filtering.then_some(&matches as &dyn Fn(usize) -> bool), &profile.hidden);
        let layout = profile.layout.resolve(listing.total);
        let numbers = self.docked.map_or_else(|| profile.numbers.unwrap_or(layout == ModLayout::List), |dock| dock.numbers);
        let digits = listing.total.max(10).ilog10() as usize + 1;
        let view = View { layout, numbers, digits, narrow_depth: self.narrow_depth };
        let mut positions = vec![None; printed.rows.len()];
        let mut first_cap = None;
        let keys: Rc<[ElementId]> = listing
            .lines
            .iter()
            .enumerate()
            .map(|(at, line)| match line {
                Line::Row { index, .. } => {
                    positions[*index] = Some(at);
                    if caps && printed.rows[*index].bindings != Bindings::None {
                        first_cap.get_or_insert(at);
                    }
                    for action in sheet.actions(*index) {
                        positions[action] = Some(at);
                    }
                    ("row", *index).into()
                }
                Line::Section { id, .. } => ("section", gpui_kit::hash(id)).into(),
                Line::Group { id, .. } => ("group", gpui_kit::hash(id)).into(),
            })
            .collect();
        let active = running && (listing.active > 0 || (listing.hidden > 0 && sheet.active() > 0));
        let kept = if running { 0 } else { sheet.restorable(&profile.values).len() };
        let held = profile.collections.iter().map(|collection| running && sheet.holds(&collection.mods)).collect();
        let tabs = (0..keys.len()).collect();
        Shown {
            listing,
            scope,
            typed,
            filtering,
            running,
            active,
            kept,
            can_save: sheet.can_save(),
            can_reset: active && sheet.can_reset(),
            held,
            caps,
            view,
            first_cap,
            revision: gpui_kit::hash(&keys),
            keys,
            tabs,
            positions,
            cap: None,
        }
    }

    pub(super) fn lines(&self, rows: Rows, shown: &Shown, cx: &Context<Self>) -> Rows {
        let scroll = if self.docked.is_some() { &self.dock_scroll } else { &self.page_scroll };
        let mut retain = Vec::new();
        retain.extend(shown.first_cap);
        retain.extend(self.selected_row().and_then(|i| shown.positions[i]));
        if let Some(Menu::Cheat(i) | Menu::Keys(i, _)) = self.menu {
            retain.extend(shown.positions[i]);
        }
        if let Some((_, at)) = &shown.cap {
            retain.push(*at);
        }
        let keys = shown.keys.clone();
        let pitch = shown.view.pitch(cx);
        let geometry = (shown.view, pitch.to_bits(), f32::from(tokens(cx).u(1.)).to_bits(), shown.caps, shown.filtering);
        let revision = gpui_kit::hash(&(shown.revision, geometry));
        let drawn = gpui_kit::hash(&(revision, shown.running));
        let run =
            MeasuredRows { scroll: scroll.clone(), count: keys.len(), revision, estimate: px(pitch), tabs: shown.tabs.clone(), retain };
        let line = cx.processor(move |list, at, window, cx| {
            if let Line::Row { index, .. } = list.shown.as_ref().unwrap().listing.lines[at] {
                list.mount_field(index, window, cx);
            }
            // It reads the list: whatever notifies the list draws every row, a row's own hover that row.
            let line = cx.processor(Self::line);
            Row::memo(drawn, move |window, cx| line(at, window, cx))
        });
        rows.measured(("sheet", self.edition), run, move |i, _| keys[i].clone(), line)
    }

    fn line(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> Row {
        let shown = self.shown.as_ref().unwrap();
        let printed = self.printed.as_ref().unwrap();
        let counts = |rows, live| Counts { rows, live: if shown.running { live } else { 0 } };
        match &shown.listing.lines[at] {
            Line::Section { id, first, rows, live, folded } => {
                let title = printed.rows[*first].section.clone();
                let why = if at == 0 { busy(self.runs.read(cx), &printed.game, cx) } else { None };
                self.group((id, title), 0, counts(*rows, *live), *folded, why, cx).into()
            }
            Line::Group { id, name, level, rows, live, folded } => {
                let indent = shown.view.indent(*level);
                self.group((id, SharedString::from(name.clone())), indent, counts(*rows, *live), *folded, None, cx).into()
            }
            Line::Row { index, level, depth, number } => {
                let (label, trail) = if shown.view.numbers || shown.filtering {
                    let id = gpui_kit::hash(&(self.edition, shown.view.numbers, shown.filtering));
                    let labels = window.use_keyed_state(("mod-labels", id), cx, |_, cx| {
                        let label = shown.view.numbers.then(|| SharedString::from(format!("{number:02}")));
                        let trail = shown.filtering.then(|| printed.trail(self.trainers.read(cx).sheet(&printed.game).unwrap(), *index));
                        (label, trail)
                    });
                    labels.read(cx).clone()
                } else {
                    (None, None)
                };
                let trainers = self.trainers.read(cx);
                let sheet = trainers.sheet(&printed.game).unwrap();
                let profile = trainers.trainer_profile(&printed.game);
                let kept = profile.save_mods.then_some(&profile.values);
                let game = self.reading.as_ref().map(|(readout, ..)| readout.read(cx));
                let draw = Draw {
                    sheet,
                    printed,
                    live: shown.running,
                    caps: shown.caps,
                    first_cap: shown.first_cap == Some(at),
                    kept,
                    game,
                    view: shown.view,
                    trail,
                };
                let row = self.cheat_row(&draw, *index, level + depth, label, cx);
                if self.reveal == Some(*index) {
                    self.reveal = None;
                    return gpui_kit::div()
                        .child(row)
                        .on_children_prepainted(|bounds, window, _| {
                            if let Some(target) = bounds.first() {
                                window.request_autoscroll(*target);
                            }
                        })
                        .into();
                }
                row.into()
            }
        }
    }
}
