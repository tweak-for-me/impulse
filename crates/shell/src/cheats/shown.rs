//! The list's logical projection is independent of scrolling and game readouts.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use client::{
    bindings::Target,
    profile::{ModLayout, TrainerProfile},
    trainer::{Line, Listing, Sheet},
};
use gpui_kit::{App, Context, ElementId, SharedString, Window, canvas, prelude::*, px};
use tweak_ui::{
    tokens,
    widgets::{MeasuredRows, Row, Rows},
};

use super::{
    CheatList, Menu, Printed,
    list::Counts,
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
    /// Values shown in place of the game's: the edited collection's, or while nothing runs the chosen one's or
    /// what comes back at the next start.
    pub kept: HashMap<usize, f64>,
    /// How many rows come back at the next start.
    pub saved_rows: usize,
    /// The collections of the rows in one, by id: less the chosen one, which its rows tell by themselves.
    pub members: HashMap<usize, Vec<u32>>,
    /// The rows Save passes over by the user's choice, while it is on.
    pub never_saved: HashSet<usize>,
    /// The chosen collection's members are picked, among all the rows.
    pub editing: bool,
    /// The collection that is on in the run.
    pub on: Option<u32>,
    /// On the Saved tab: its rows are only taken out.
    pub leaves: bool,
    /// The Save switch is on.
    pub saves: bool,
    pub can_save: bool,
    pub can_reset: bool,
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
                Target::Global(_) | Target::Collection { .. } => return None,
            };
            let i = sheet.cheats().iter().position(|c| c.id == *id)?;
            Some((target.clone(), self.positions[i]?))
        });
    }
}

impl CheatList {
    pub(super) fn shows_keys(&self) -> bool {
        self.docked.is_none_or(|dock| dock.hotkeys)
    }

    pub(super) fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let running = self.is_running(cx);
        let Some(sheet) = self.sheet(cx) else { return };
        let Some(printed) = self.printed.as_mut() else { return };
        printed.recycle(Some(window), cx);
        if self.shown.is_none() {
            printed.filter(sheet, self.filter.read(cx).value());
        }
        let printed = self.printed.as_ref().expect("printed above");
        let caps = self.shows_keys() && self.edited(cx).is_none() && busy(self.runs.read(cx), &printed.game, cx).is_none();
        let stale = self.shown.as_ref().is_none_or(|shown| (shown.running, shown.caps) != (running, caps));
        if stale {
            self.shown = Some(self.project(sheet, printed, running, caps, cx));
        }
        let strip = self.on_strip(cx).map(|collection| collection.id);
        let shown = self.shown.as_mut().expect("prepared above");
        shown.view.narrow_depth = self.narrow_depth;
        self.picked.take_if(|picked| stale && !picked.keep(|row| shown.contains(row)));
        self.reveal = self.reveal.filter(|&i| shown.contains(i));
        let cap = self.hotkeys.read(cx).active_cap().filter(|target| target.trainer() == Some(&sheet.trainer));
        shown.follow_cap(cap, sheet);
        let lost_cap = match cap {
            Some(&Target::Collection { id, .. }) => !caps || !strip.is_some_and(|strip| strip == id),
            Some(_) => shown.cap.is_none(),
            None => false,
        };
        let lost_menu = match self.menu {
            Some(Menu::Cheat(i)) => !(if shown.editing { shown.kept.contains_key(&i) } else { running }) || !shown.contains(i),
            Some(Menu::Keys(i, _)) => !caps || !shown.contains(i),
            Some(Menu::Row(i) | Menu::Marks(i)) => !shown.contains(i),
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
        let scope = self.scope(profile, cx);
        let chosen = self.collection(cx).filter(|collection| scope == Scope::Collection(collection.id));
        let editing = chosen.is_some() && self.edited(cx).is_some();
        let mut members = sheet.memberships(&profile.collections);
        let saved = if running { None } else { self.trainers.read(cx).saved_mods(sheet.id) };
        let saved: HashMap<usize, f64> = saved.into_iter().flatten().collect();
        let kept = match chosen.filter(|_| editing || !running) {
            Some(collection) => sheet.member_values(collection).collect(),
            None => saved.clone(),
        };
        let comes_back = |row: usize| sheet.on_row(row).any(|at| saved.contains_key(&at));
        let matches = |i: usize| {
            let include = match scope {
                Scope::All => true,
                Scope::Pinned => sheet.pinned.contains(&i),
                Scope::Active if running => sheet.lit(i),
                Scope::Active => comes_back(i),
                Scope::Collection(_) if editing => true,
                Scope::Collection(id) => members.get(&i).is_some_and(|of| of.contains(&id)),
            };
            include
                && results.is_none_or(|(_, matches)| matches[i])
                && refused.is_none_or(|refused| sheet.on_row(i).any(|at| refused.contains_key(&at)))
        };
        let typed = results.is_some();
        let filtering = typed || refused.is_some() || scope != Scope::All && !editing;
        let listing = sheet.listing(filtering.then_some(&matches as &dyn Fn(usize) -> bool), &profile.hidden);
        if let Some(chosen) = chosen {
            members.values_mut().for_each(|of| of.retain(|id| *id != chosen.id));
            members.retain(|_, of| !of.is_empty());
        }
        let view = self.view(profile, listing.total);
        let (keys, positions) = places(&listing.lines, sheet, printed.rows.len());
        let capped = |line: &Line| line.row().is_some_and(|row| printed.rows[row].bindings != Bindings::None);
        let first_cap = if caps { listing.lines.iter().position(capped) } else { None };
        let saves = profile.save_mods && sheet.can_save();
        let never = |&i: &usize| saves && sheet.primary(i) && sheet.never_saved(i, profile);
        let active = running && (listing.active > 0 || (listing.hidden > 0 && sheet.active() > 0));
        let saved_rows = (0..printed.rows.len()).filter(|&i| sheet.primary(i) && comes_back(i)).count();
        let tabs = (0..keys.len()).collect();
        Shown {
            listing,
            scope,
            typed,
            filtering,
            running,
            kept,
            saved_rows,
            members,
            never_saved: (0..printed.rows.len()).filter(never).collect(),
            editing,
            on: sheet.activated().filter(|_| running).map(|active| active.collection),
            leaves: !running && scope == Scope::Active,
            saves,
            can_save: sheet.can_save(),
            can_reset: active && sheet.can_reset(),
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

    fn view(&self, profile: &TrainerProfile, total: usize) -> View {
        let layout = profile.layout.resolve(total);
        let numbers = self.docked.map_or_else(|| profile.numbers.unwrap_or(layout == ModLayout::List), |dock| dock.numbers);
        View { layout, numbers, digits: total.max(10).ilog10() as usize + 1, narrow_depth: self.narrow_depth }
    }

    pub(super) fn lines(&self, rows: Rows, shown: &Shown, cx: &Context<Self>) -> Rows {
        let scroll = if self.docked.is_some() { &self.dock_scroll } else { &self.page_scroll };
        let mut retain = Vec::new();
        retain.extend(shown.first_cap);
        retain.extend(self.cursor().and_then(|i| shown.positions[i]));
        if let Some(Menu::Cheat(i) | Menu::Row(i) | Menu::Marks(i) | Menu::Keys(i, _)) = self.menu {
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
            let shown = list.shown.as_ref().unwrap();
            if let Line::Row { index, .. } = shown.listing.lines[at]
                && !shown.leaves
            {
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
            &Line::Row { index, level, depth, number } => self.mod_line(at, index, level + depth, number, window, cx),
        }
    }

    fn mod_line(&mut self, at: usize, index: usize, level: usize, number: usize, window: &mut Window, cx: &mut Context<Self>) -> Row {
        let shown = self.shown.as_ref().unwrap();
        let printed = self.printed.as_ref().unwrap();
        let (label, trail) = if shown.view.numbers || shown.filtering {
            let id = gpui_kit::hash(&(self.edition, shown.view.numbers, shown.filtering));
            let labels = window.use_keyed_state(("mod-labels", id), cx, |_, cx| {
                let label = shown.view.numbers.then(|| SharedString::from(format!("{number:02}")));
                let trail = shown.filtering.then(|| printed.trail(self.trainers.read(cx).sheet(&printed.game).unwrap(), index));
                (label, trail)
            });
            labels.read(cx).clone()
        } else {
            (None, None)
        };
        let trainers = self.trainers.read(cx);
        let draw = Draw {
            sheet: trainers.sheet(&printed.game).unwrap(),
            printed,
            live: shown.running && !shown.editing,
            caps: shown.caps,
            first_cap: shown.first_cap == Some(at),
            saves: shown.saves,
            never_saved: shown.never_saved.contains(&index),
            kept: &shown.kept,
            members: &shown.members,
            leaves: shown.leaves,
            editing: shown.editing,
            game: self.reading.as_ref().filter(|_| !shown.editing).map(|(readout, ..)| readout.read(cx)),
            view: shown.view,
            trail,
        };
        let row = self.cheat_row(&draw, index, level, label, cx);
        // Asked from inside the row: a box around it would take its hairline and make it a pixel taller.
        let reveal = self.reveal.take_if(|at| *at == index);
        let ask = reveal.map(|_| canvas(|bounds, window, _| window.request_autoscroll(bounds), |_, _, _, _| ()));
        let row = row.children(ask.map(|ask| ask.absolute().inset_0()));
        self.row_menu(index, row, printed.rows[index].name.clone(), cx).into()
    }
}

/// The lines' ids, and where each cheat's line is: an action's is its row's.
fn places(lines: &[Line], sheet: &Sheet, cheats: usize) -> (Rc<[ElementId]>, Vec<Option<usize>>) {
    let mut positions = vec![None; cheats];
    let keys = lines
        .iter()
        .enumerate()
        .map(|(at, line)| match line {
            Line::Row { index, .. } => {
                sheet.on_row(*index).for_each(|cheat| positions[cheat] = Some(at));
                ("row", *index).into()
            }
            Line::Section { id, .. } => ("section", gpui_kit::hash(id)).into(),
            Line::Group { id, .. } => ("group", gpui_kit::hash(id)).into(),
        })
        .collect();
    (keys, positions)
}
