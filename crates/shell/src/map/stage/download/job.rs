//! What the download does: a draft, counted as its regions are picked, then the transfer.

use std::{
    future::ready,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use client::{
    media::preload::{Catalog, Include, Parallelism, Plan, Progress, same_media},
    storage::Paths,
};
use gpui_kit::{App, Context, SharedString, Task};
use model::Map;
use rustc_hash::FxHashSet;
use tweak_ui::widgets::MultiSelection;

use super::{DownloadView, Menu};
use crate::{
    map::named_regions,
    ui::{art::Router, key, text::t},
};

// How often the open popover tells a transfer's bytes and speed.
const DETAIL: Duration = Duration::from_millis(150);

pub(super) struct Job {
    pub(super) parallel: Arc<Parallelism>,
    pub(super) phase: Phase,
}

pub(super) enum Phase {
    Draft(Box<Draft>),
    Transfer { step: Progress, _work: Task<()> },
}

pub(super) struct Draft {
    map: Rc<Map>,
    limit: Option<u64>,
    pub(super) include: Include,
    // The ids each of the picker's regions stands for: pieces of one name are one region.
    parts: Vec<Vec<String>>,
    picker: MultiSelection,
    pub(super) regions_open: bool,
    ready: Option<(Arc<Catalog>, Plan)>,
    _count: Task<()>,
}

impl Job {
    pub(super) fn transferring(&self) -> bool {
        matches!(&self.phase, Phase::Transfer { step, .. } if !step.finished())
    }
}

pub(super) fn percent(step: Progress) -> usize {
    step.done * 100 / step.total
}

/// How much of the transfer is done, for a bar.
pub(super) fn fraction(step: Progress) -> f32 {
    step.done as f32 / step.total as f32
}

impl Draft {
    fn new(map: Rc<Map>, limit: Option<u64>, ids: &[String], include: Include, cx: &App) -> Option<Self> {
        let groups = named_regions(&map);
        let labels = groups.iter().map(|(region, _)| SharedString::from(region.name.clone())).collect();
        let parts: Vec<_> = groups.into_iter().map(|(_, parts)| parts).collect();
        let selected = selected_groups(&parts, ids)?;
        let picker = MultiSelection::new(labels, selected, t(cx, key::MAP_DOWNLOAD_WHOLE));
        Some(Self { map, limit, include, parts, picker, regions_open: false, ready: None, _count: Task::ready(()) })
    }

    /// `None` on a map with no named region.
    pub(super) fn picker(&self) -> Option<&MultiSelection> {
        (!self.parts.is_empty()).then_some(&self.picker)
    }

    /// What the picks hold; `None` while it is counted.
    pub(super) fn plan(&self) -> Option<&Plan> {
        self.ready.as_ref().map(|(_, plan)| plan)
    }

    fn pieces(&self) -> Vec<String> {
        self.picker.indices().flat_map(|at| self.parts[at].iter().cloned()).collect()
    }

    fn inspect(&mut self, paths: Paths, cx: &mut Context<DownloadView>) {
        self.ready = None;
        let (map, limit) = (self.map.clone(), self.limit);
        self.count(async move { Catalog::inspect(&map, paths, limit).await }, cx);
    }

    // Keep at most one polygon pass in flight. Intermediate picks need no pass of their own.
    fn count(&mut self, catalog: impl Future<Output = Arc<Catalog>> + 'static, cx: &mut Context<DownloadView>) {
        self._count = cx.spawn(async move |view, cx| {
            let catalog = catalog.await;
            loop {
                let Ok(Some((picked, ids))) = view.update(cx, |view, _| view.draft().map(|draft| (draft.picker.clone(), draft.pieces())))
                else {
                    return;
                };
                let plan = catalog.plan(ids).await;
                let Ok(true) = view.update(cx, |view, cx| {
                    let Some(draft) = view.draft() else { return false };
                    if !draft.picker.indices().eq(picked.indices()) {
                        return true;
                    }
                    draft.ready = Some((catalog.clone(), plan));
                    cx.notify();
                    false
                }) else {
                    return;
                };
            }
        });
    }
}

fn selected_groups(parts: &[Vec<String>], ids: &[String]) -> Option<Vec<usize>> {
    if ids.is_empty() {
        return Some(Vec::new());
    }
    let ids: FxHashSet<_> = ids.iter().collect();
    let selected: Vec<_> =
        parts.iter().enumerate().filter_map(|(i, pieces)| pieces.iter().any(|id| ids.contains(id)).then_some(i)).collect();
    // Losing every selected region on refresh must not widen the download to the whole map.
    (!selected.is_empty()).then_some(selected)
}

impl DownloadView {
    /// A new draft for `region`, or the transfer under way, in the popover.
    pub(in crate::map) fn open(&mut self, region: Option<&str>, limit: Option<u64>, cx: &mut Context<Self>) {
        if !self.transferring() {
            let Some((map, paths)) = self.board.read(cx).pin_media() else { return };
            let ids = region.map(str::to_owned);
            let Some(mut draft) = Draft::new(map, limit, ids.as_slice(), Include::default(), cx) else { return };
            draft.inspect(paths, cx);
            self.job = Some(Job { parallel: Arc::default(), phase: Phase::Draft(Box::new(draft)) });
        }
        self.set_menu(Menu::Media, cx);
        cx.notify();
    }

    /// Drops the draft or the transfer, and closes its popover.
    pub(in crate::map) fn clear(&mut self, cx: &mut Context<Self>) {
        if self.job.take().is_none() {
            return;
        }
        if self.stage.read(cx).menu == Menu::Media {
            self.set_menu(Menu::Closed, cx);
        }
        cx.notify();
    }

    /// A fresher copy of the map: a draft keeps its picks.
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some((map, paths)) = self.board.read(cx).pin_media() else { return self.clear(cx) };
        let Some(draft) = self.draft() else { return };
        if same_media(&draft.map, &map) {
            draft.map = map;
            return;
        }
        let Some(mut next) = Draft::new(map, draft.limit, &draft.pieces(), draft.include, cx) else { return self.clear(cx) };
        next.inspect(paths, cx);
        *draft = next;
        cx.notify();
    }

    /// Files left the disk: a draft counts again.
    pub(in crate::map) fn media_evicted(&mut self, cx: &mut Context<Self>) {
        let Some((_, paths)) = self.board.read(cx).pin_media() else { return };
        if let Some(draft) = self.draft() {
            draft.inspect(paths, cx);
            cx.notify();
        }
    }

    pub(super) fn transferring(&self) -> bool {
        self.job.as_ref().is_some_and(Job::transferring)
    }

    fn draft(&mut self) -> Option<&mut Draft> {
        let Phase::Draft(draft) = &mut self.job.as_mut()?.phase else { return None };
        Some(draft)
    }

    /// The draft, while its regions are the ones `picker` was drawn with.
    pub(super) fn draft_of(&mut self, picker: &MultiSelection) -> Option<&mut Draft> {
        self.draft().filter(|draft| draft.picker.same_options(picker))
    }

    /// `None`: the whole map.
    pub(super) fn pick_region(&mut self, picker: &MultiSelection, at: Option<usize>, cx: &mut Context<Self>) {
        let Some(draft) = self.draft_of(picker) else { return };
        match at {
            Some(at) => draft.picker.toggle(at),
            None => draft.picker.set_selected([]),
        }
        // Not counted yet, the count under way takes the new picks.
        if let Some((catalog, _)) = draft.ready.take() {
            draft.count(ready(catalog), cx);
        }
        cx.notify();
    }

    pub(super) fn toggle_media(&mut self, field: fn(&mut Include) -> &mut bool, cx: &mut Context<Self>) {
        if let Some(draft) = self.draft() {
            let on = field(&mut draft.include);
            *on = !*on;
            cx.notify();
        }
    }

    pub(super) fn set_parallel(&self, value: u8, cx: &mut Context<Self>) {
        if let Some(job) = &self.job
            && value != job.parallel.get()
        {
            job.parallel.set(value);
            cx.notify();
        }
    }

    pub(super) fn start(&mut self, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        let Phase::Draft(draft) = &mut job.phase else { return };
        let Some((_, plan)) = &draft.ready else { return };
        let include = draft.include;
        let step = plan.progress(include);
        if step.total == 0 || step.available == 0 {
            return cx.notify();
        }
        let (_, plan) = draft.ready.take().unwrap();
        let registry = Router::registry(cx);
        let parallel = job.parallel.clone();
        let work = cx.spawn(async move |view, cx| {
            let mut painted = Instant::now();
            let told = |step| {
                if view.update(cx, |view, cx| view.stepped(step, painted, cx)).unwrap_or_default() {
                    painted = Instant::now();
                }
            };
            plan.run(include, registry, parallel, told).await;
        });
        job.phase = Phase::Transfer { step, _work: work };
        self.set_menu(Menu::Closed, cx);
        cx.notify();
    }

    /// The transfer's next `step`. Whether it shows: the end, a new percent, or the open popover's detail when it was last
    /// `painted` long enough ago.
    fn stepped(&mut self, step: Progress, painted: Instant, cx: &mut Context<Self>) -> bool {
        let Some(Job { phase: Phase::Transfer { step: old, .. }, .. }) = &mut self.job else { return false };
        let detail = self.menu == Menu::Media && painted.elapsed() >= DETAIL;
        let shows = step.finished() || detail || percent(*old) != percent(step);
        *old = step;
        if shows {
            cx.notify();
        }
        shows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_selects_its_whole_group_even_after_a_reorder() {
        let mut parts = vec![vec!["a".into(), "b".into()], vec!["c".into()]];
        assert_eq!(selected_groups(&parts, &["b".into()]), Some([0].into()));
        parts.reverse();
        assert_eq!(selected_groups(&parts, &["a".into(), "b".into()]), Some([1].into()));
        assert_eq!(selected_groups(&parts, &["missing".into()]), None);
        assert_eq!(selected_groups(&parts, &[]), Some(Vec::new()));
    }
}
