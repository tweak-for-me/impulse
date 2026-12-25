//! The RESOURCES tab: what takes how much, each cache's CLEAR, the media limit, the user's own data.

use std::{hash::BuildHasher, path::PathBuf, rc::Rc, sync::Arc};

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, EventEmitter, Hsla, IntoElement, Render, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::Key;
use model::{Clear, Ref};
use rustc_hash::FxBuildHasher;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        MeasuredRows, Press, Shade, Size, Variant, anchor, badge, button, button_with_icon, collapsible, eyebrow, hint, icon, pressable,
        progress, segmented, text as drawn, title,
    },
};

use super::{Light, Resources, Scan};
use crate::{
    hotkeys::Hotkeys,
    settings::{Setting, entry, entry_with, label, setting, setting_about},
    sync::{OpenSync, Syncer},
    ui::{
        assets::Icon,
        dialog::ask,
        key, redraw_on,
        text::{sized, t, text},
    },
};

const LIMITS: [(Key, Option<u64>); 6] = [
    (key::RESOURCES_LIMIT_500M, Some(500 << 20)),
    (key::RESOURCES_LIMIT_1G, Some(1 << 30)),
    (key::RESOURCES_LIMIT_2G, Some(2 << 30)),
    (key::RESOURCES_LIMIT_5G, Some(5 << 30)),
    (key::RESOURCES_LIMIT_10G, Some(client::media::limit::MAX_BYTES)),
    (key::RESOURCES_LIMIT_NONE, None),
];

const IN_USE: Setting = Setting::new(key::RESOURCES_IN_USE, key::RESOURCES_IN_USE_HINT);
const CLEAR_CACHES: Setting = Setting::new(key::RESOURCES_CLEAR_CACHES, key::RESOURCES_CLEAR_CACHES_HINT);
const LIMIT: Setting = Setting::new(key::RESOURCES_LIMIT, key::RESOURCES_LIMIT_HINT);
const PROGRESS: Setting = Setting::new(key::RESOURCES_PROGRESS, key::RESOURCES_PROGRESS_HINT).under(key::RESOURCES_KEPT);
const HOTKEYS: Setting = Setting::new(key::RESOURCES_HOTKEYS, key::RESOURCES_HOTKEYS_HINT).under(key::RESOURCES_KEPT);
const LOGS: Setting = Setting::new(key::RESOURCES_LOGS, key::RESOURCES_LOGS_HINT).under(key::RESOURCES_KEPT);
const DATA: Setting = Setting::bare(key::RESOURCES_DATA_FOLDER).under(key::RESOURCES_KEPT);

pub struct ResourcesView {
    resources: Entity<Resources>,
    hotkeys: Entity<Hotkeys>,
    sync: Entity<Syncer>,
    /// The maps under "Map progress" are listed.
    maps_open: bool,
    scroll: gpui_kit::ScrollHandle,
}

impl EventEmitter<OpenSync> for ResourcesView {}

impl ResourcesView {
    /// Its settings for the search, in the order drawn.
    pub fn listed() -> Vec<Setting> {
        vec![IN_USE, CLEAR_CACHES, LIMIT, PROGRESS, HOTKEYS, LOGS, DATA]
    }
}

impl ResourcesView {
    pub fn new(
        resources: Entity<Resources>,
        hotkeys: Entity<Hotkeys>,
        sync: Entity<Syncer>,
        scroll: gpui_kit::ScrollHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&resources, &hotkeys, &sync], cx);
        Self { resources, hotkeys, sync, scroll, maps_open: false }
    }
}

impl Render for ResourcesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let body = v_flex();
        let resources = self.resources.read(cx);
        let (Some(light), Some(scan)) = (&resources.light, &resources.scan) else {
            return body.child(hint(t(cx, key::RESOURCES_READING), cx)).into_any_element();
        };
        // What the store holds, while the sign-in stands and a round has told it.
        let sync = self.sync.read(cx);
        let stored = sync.stored().filter(|_| sync.connected()).map(|held| held.maps + held.files);
        body.child(summary(light, scan, cx))
            .children(stored.map(|bytes| in_drive(bytes, cx)))
            .children(caches(light, cx))
            .child(clear_all(light, cx))
            .child(limits(resources.limit(), cx))
            .child(eyebrow(t(cx, key::RESOURCES_KEPT), cx).pt(tk.u(4.5)).pb(tk.u(1.)))
            .child(anchor(PROGRESS.anchor(), self.progress_row(scan, stored.is_some(), cx)))
            .child(self.hotkeys_row(light, cx))
            .child(logs_row(light, cx))
            .child(data_row(resources.data_dir().to_path_buf(), cx))
            .into_any_element()
    }
}

#[derive(IntoElement)]
struct ProgressMaps {
    view: Entity<ResourcesView>,
    scan: Arc<Scan>,
}

impl RenderOnce for ProgressMaps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { view, scan } = self;
        let resources = view.read(cx).resources.read(cx);
        let revision = resources.revision;
        let shown = resources.maps.read(cx).in_use(cx).map(|id| id.cloned());
        let key = FxBuildHasher.hash_one((revision, &shown));
        let in_use = move |id: &Ref| shown.iter().flatten().any(|map| map == id);
        let tabs = window.use_keyed_state(("map-tabs", key as usize), cx, |_, _| {
            (0..scan.maps.len()).filter(|&i| !in_use(&scan.maps[i].id)).collect::<Rc<[usize]>>()
        });
        let run = MeasuredRows {
            count: scan.maps.len(),
            revision: revision as u64,
            tabs: tabs.read(cx).clone(),
            scroll: view.read(cx).scroll.clone(),
            estimate: px(39.),
            retain: Vec::new(),
        };
        let keys = scan.clone();
        let key = move |i: usize, _: &App| SharedString::from(keys.maps[i].id.to_string()).into();
        let unused = (scan.unused > 0).then(|| {
            let view = view.clone();
            let clean =
                action("clean-up", key::RESOURCES_CLEAN_UP, cx).on_press(move |_, _, cx| view.update(cx, |view, cx| view.clean_up(cx)));
            entry(None, t(cx, key::RESOURCES_UNUSED), t(cx, key::RESOURCES_UNUSED_HINT), sized(cx, scan.unused), cx)
                .min_h(px(38.))
                .border_b_0()
                .child(clean)
        });
        let make = move |index: usize, _: &mut Window, cx: &mut App| {
            let data = &scan.maps[index];
            let row =
                entry(None, data.title.clone().into(), SharedString::default(), sized(cx, data.bytes), cx).min_h(px(38.)).border_b_0();
            if in_use(&data.id) {
                return row.child(drawn(Text::Meta, t(cx, key::RESOURCES_MAP_SHOWN), cx).text_color(tokens(cx).color.text_3)).into();
            }
            let (id, title, view) = (data.id.clone(), data.title.clone(), view.clone());
            let delete = button("map-delete", t(cx, key::RESOURCES_MAP_DELETE), Variant::Ghost, Role::Neutral, Size::Sm, cx);
            row.child(delete.on_press(move |_, window, cx| view.update(cx, |view, cx| view.ask_delete(id.clone(), &title, window, cx))))
                .into()
        };
        v_flex().child(tweak_ui::widgets::rows().flush().measured("maps", run, key, make)).children(unused)
    }
}

/// The total and a bar of what takes it, a part per cache and one for what is kept.
fn summary(light: &Light, scan: &Scan, cx: &App) -> Div {
    let tk = tokens(cx);
    let kept = scan.progress + light.hotkeys + light.logs;
    let total: u64 = light.caches.iter().map(|store| store.bytes).sum::<u64>() + kept;
    let share = |bytes: u64| if total == 0 { 0. } else { bytes as f32 / total as f32 };
    let parts = light.caches.iter().enumerate().map(|(index, store)| (share(store.bytes), Shade::Solid(series(index, cx))));
    let bar = progress("resources-bar", t(cx, IN_USE.title), 0.).parts(parts.chain([(share(kept), Shade::Hatched(tk.color.text_4))]));
    v_flex()
        .gap(tk.u(2.5))
        .pb(tk.u(3.5))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .child(setting(&IN_USE, cx).border_b_0().child(title(sized(cx, total), cx)))
        .child(bar)
}

/// A quiet row of what the store holds: it leads to the SYNC tab.
fn in_drive(bytes: u64, cx: &Context<ResourcesView>) -> Div {
    let tk = tokens(cx);
    // The caption, then a chevron: where it leads.
    let open = pressable("sync-open", t(cx, key::SETTINGS_SYNC), Variant::Ghost, Role::Neutral, Size::Sm, cx)
        .child(t(cx, key::SETTINGS_SYNC))
        .child(icon(Icon::ChevronRight.path(), 12., tk.color.text_3))
        .on_press(cx.listener(|_, _, _, cx| cx.emit(OpenSync)));
    h_flex()
        .min_h(px(40.))
        .gap(tk.u(3.))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .child(icon(Icon::CloudOk.path(), 14., tk.color.text_4))
        .child(drawn(Text::Label, t(cx, key::SYNC_IN_DRIVE), cx).text_color(tk.color.text_2).flex_1().min_w_0())
        .child(drawn(Text::Code, sized(cx, bytes), cx).text_color(tk.color.text_1))
        .child(open)
}

/// A row per cache, in its color in the bar, with its CLEAR while it holds something.
fn caches<'a>(light: &'a Light, cx: &'a Context<ResourcesView>) -> impl Iterator<Item = Div> + 'a {
    light.caches.iter().enumerate().map(move |(index, store)| {
        let ids = vec![store.id.clone()];
        let action = match store.clear {
            _ if store.bytes == 0 => None,
            Clear::Now => Some(clear_button("clear", index, key::RESOURCES_CLEAR, ids, cx)),
            Clear::NextStart { asked: false } => Some(clear_button("clear", index, key::RESOURCES_ON_RESTART, ids, cx)),
            Clear::NextStart { asked: true } => Some(
                drawn(Text::Meta, t(cx, key::RESOURCES_CLEARS_ON_RESTART), cx).text_color(tokens(cx).color.accent.ink).into_any_element(),
            ),
        };
        entry(Some(Shade::Solid(series(index, cx))), text(cx, &store.name), text(cx, &store.hint), sized(cx, store.bytes), cx)
            .children(action)
    })
}

/// CLEAR ALL: every cache that holds something and is not cleared at the next start already.
fn clear_all(light: &Light, cx: &Context<ResourcesView>) -> impl IntoElement {
    let clearable: Vec<Ref> = light
        .caches
        .iter()
        .filter(|store| store.bytes > 0 && store.clear != Clear::NextStart { asked: true })
        .map(|store| store.id.clone())
        .collect();
    setting(&CLEAR_CACHES, cx).child(clear_button("clear-all", 0, key::RESOURCES_CLEAR_ALL, clearable, cx))
}

/// The media limit's choices, `limit` the one on.
fn limits(limit: Option<u64>, cx: &Context<ResourcesView>) -> impl IntoElement {
    let tk = tokens(cx);
    let current = LIMITS.iter().position(|&(_, choice)| choice == limit).unwrap_or(LIMITS.len() - 1);
    let view = cx.weak_entity();
    let (name, about) = LIMIT.texts(cx);
    let choices = segmented("limit", name.clone(), LIMITS.map(|(name, _)| t(cx, name)), current, move |at, _, cx| {
        view.update(cx, |view, cx| view.set_limit(LIMITS[at].1, cx)).ok();
    })
    .size(Size::Md)
    .divided()
    .w_full();
    let column =
        v_flex().gap(tk.u(2.5)).py(tk.u(3.5)).border_b_1().border_color(tk.color.stroke_1).child(label(name, about, cx)).child(choices);
    anchor(LIMIT.anchor(), column)
}

/// The logs' size, their folder and CLEAR while there are some.
fn logs_row(light: &Light, cx: &Context<ResourcesView>) -> impl IntoElement {
    let (name, about) = LOGS.texts(cx);
    let row = entry(None, name, about, sized(cx, light.logs), cx)
        .child(folder_button("logs-folder", key::LOG_FOLDER, cx).on_press(|_, _, cx| {
            if let Some(dir) = journal::dir() {
                cx.open_with_system(dir);
            }
        }))
        .when(light.logs > 0, |row| {
            row.child(action("logs-clear", key::LOG_CLEAR, cx).on_press(cx.listener(|view, _, _, cx| view.clear_logs(cx))))
        });
    anchor(LOGS.anchor(), row)
}

/// Where the app keeps its files, and OPEN.
fn data_row(data: PathBuf, cx: &App) -> impl IntoElement {
    setting_about(&DATA, data.display().to_string(), cx)
        .border_b_0()
        .child(folder_button("data-open", key::RESOURCES_OPEN, cx).on_press(move |_, _, cx| cx.open_with_system(&data)))
}

/// A cache's color, in the bar and beside its row.
fn series(index: usize, cx: &App) -> Hsla {
    let series = &tokens(cx).color.series;
    series[index % series.len()]
}

fn clear_button(id: &'static str, index: usize, caption: Key, ids: Vec<Ref>, cx: &Context<ResourcesView>) -> AnyElement {
    button((id, index), t(cx, caption), Variant::Outline, Role::Neutral, Size::Sm, cx)
        .on_press(cx.listener(move |view, _, _, cx| view.clear(ids.clone(), cx)))
        .into_any_element()
}

fn action(id: &'static str, caption: Key, cx: &App) -> Stateful<Div> {
    button(id, t(cx, caption), Variant::Outline, Role::Neutral, Size::Sm, cx)
}

fn folder_button(id: &'static str, caption: Key, cx: &App) -> Stateful<Div> {
    button_with_icon(id, t(cx, caption), Icon::Folder.path(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
}

impl ResourcesView {
    /// "Map progress" with what it holds; with maps or unused files under it, the whole row opens their list. `synced`:
    /// it goes to the store.
    fn progress_row(&self, scan: &Arc<Scan>, synced: bool, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        // What goes to the store says so, once a round has taken it there: what a clear of another PC's would leave.
        let synced =
            synced.then(|| badge(t(cx, key::RESOURCES_SYNCED), Role::Success).outline(Some(Icon::CloudOk.path())).into_any_element());
        let hatched = Some(Shade::Hatched(tk.color.text_4));
        let (name, about) = PROGRESS.texts(cx);
        let row = entry_with(hatched, name, about, sized(cx, scan.progress), synced, cx);
        if scan.maps.is_empty() && scan.unused == 0 {
            return row.into_any_element();
        }
        let view = cx.weak_entity();
        let list = v_flex().ml(tk.u(5.5)).pb(tk.u(0.5)).child(ProgressMaps { view: cx.entity(), scan: scan.clone() });
        collapsible(row.border_b_0())
            .fold("progress-maps", t(cx, PROGRESS.title), self.maps_open, move |open, _, cx| {
                view.update(cx, |view, cx| {
                    view.maps_open = open;
                    cx.notify();
                })
                .ok();
            })
            .child(list)
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .into_any_element()
    }

    /// The hotkeys' size, and RESET while the user changed some.
    fn hotkeys_row(&self, light: &Light, cx: &Context<Self>) -> impl IntoElement {
        let (name, about) = HOTKEYS.texts(cx);
        let row = entry(None, name, about, sized(cx, light.hotkeys), cx).when(self.hotkeys.read(cx).customized(cx), |row| {
            row.child(
                action("hotkeys-reset", key::RESOURCES_RESET, cx).on_press(cx.listener(|view, _, window, cx| view.ask_reset(window, cx))),
            )
        });
        anchor(HOTKEYS.anchor(), row)
    }

    fn clear(&mut self, ids: Vec<Ref>, cx: &mut Context<Self>) {
        self.resources.update(cx, |resources, cx| resources.clear(ids, cx));
    }

    fn set_limit(&mut self, limit: Option<u64>, cx: &mut Context<Self>) {
        self.resources.update(cx, |resources, cx| resources.set_limit(limit, cx));
    }

    fn clear_logs(&mut self, cx: &mut Context<Self>) {
        self.resources.update(cx, |resources, cx| resources.clear_logs(cx));
    }

    fn clean_up(&mut self, cx: &mut Context<Self>) {
        self.resources.update(cx, |resources, cx| resources.clean_up(cx));
    }

    fn ask_delete(&mut self, id: Ref, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        let resources = self.resources.clone();
        let words = (key::RESOURCES_DELETE_TITLE, key::RESOURCES_DELETE_ASK, key::RESOURCES_MAP_DELETE);
        ask(words, title, move |_, cx| resources.update(cx, |resources, cx| resources.delete_map(id.clone(), cx)), window, cx);
    }

    fn ask_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (hotkeys, resources) = (self.hotkeys.clone(), self.resources.clone());
        let words = (key::RESOURCES_RESET_TITLE, key::RESOURCES_RESET_ASK, key::RESOURCES_RESET);
        ask(
            words,
            "",
            move |_, cx| {
                hotkeys.update(cx, |hotkeys, cx| hotkeys.reset_trainers(cx));
                resources.update(cx, |resources, cx| resources.refresh(cx));
            },
            window,
            cx,
        );
    }
}
