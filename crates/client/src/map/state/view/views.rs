//! `views.json`: the user's views of a map, kept filters on this device only; never merged, so no stamps. A pack's own
//! views show while it is on, never changed here.

use model::Map;
use serde::{Deserialize, Serialize};

use crate::{
    map::state::{Builtin, Filters, Layers, Look, Saved, View, pack_of},
    storage,
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::map::state) struct Views {
    views: Vec<SavedView>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedView {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub filters: Filters,
    /// The layers too, when the user kept them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
}

/// What the filters are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentView {
    /// The user's view applied last, at its place in `views`; `changed` since.
    Own {
        at: usize,
        changed: bool,
    },
    /// A pack's view applied last: the pack at its place in `packs`, the view at its own among the pack's.
    Pack {
        pack: usize,
        at: usize,
        changed: bool,
    },
    Builtin(Builtin),
    Custom,
}

impl SavedView {
    pub(crate) fn differs(&self, view: &View) -> bool {
        self.filters != view.filters || self.look.is_some_and(|look| look != view.look)
    }

    /// As a pack carries it: no other pack's groups.
    pub(in crate::map::state) fn shared(&self) -> Self {
        let mut view = self.clone();
        view.filters.hidden_mine.retain(|id| pack_of(id).is_none());
        view
    }

    /// Sets its filters, and its layers if it kept them, on `view`, which it becomes the active view of.
    pub(crate) fn apply_to(&self, view: &mut View) {
        view.set_filters(self.filters.clone());
        if let Some(look) = self.look {
            view.look = look;
        }
        view.active = Some(self.id.clone());
    }
}

impl Saved {
    pub fn views(&self) -> &[SavedView] {
        &self.views.views
    }

    pub fn current(&self, map: &Map, layers: &Layers, teleports: bool) -> CurrentView {
        self.current_of(self.view(), map, layers, teleports)
    }

    /// What `view`'s filters are, among this map's views.
    pub(crate) fn current_of(&self, view: &View, map: &Map, layers: &Layers, teleports: bool) -> CurrentView {
        if let Some(at) = self.active(view) {
            return CurrentView::Own { at, changed: self.views()[at].differs(view) };
        }
        if let Some((pack, at)) = self.active_in_pack(view) {
            return CurrentView::Pack { pack, at, changed: self.packs[pack].views[at].differs(view) };
        }
        view.builtin(map, layers, teleports).map_or(CurrentView::Custom, CurrentView::Builtin)
    }

    /// The view on, the user's or a pack's, changed or not.
    pub fn active_view(&self) -> Option<&SavedView> {
        match self.active(self.view()) {
            Some(at) => Some(&self.views()[at]),
            None => self.active_in_pack(self.view()).map(|(pack, at)| &self.packs[pack].views[at]),
        }
    }

    /// The view on has layers of its own.
    pub fn keeps_look(&self) -> bool {
        self.active_view().is_some_and(|view| view.look.is_some())
    }

    fn active(&self, view: &View) -> Option<usize> {
        let id = view.active.as_deref()?;
        self.views().iter().position(|saved| saved.id == id)
    }

    /// The pack's view on, of a pack that is on.
    fn active_in_pack(&self, view: &View) -> Option<(usize, usize)> {
        self.in_pack(view.active.as_deref()?)
    }

    fn in_pack(&self, id: &str) -> Option<(usize, usize)> {
        let pack = self.packs.iter().position(|pack| pack_of(id) == Some(&*pack.about.id) && self.pack_on(&pack.about.id))?;
        Some((pack, self.packs[pack].views.iter().position(|view| view.id == id)?))
    }

    /// The user's view or one of a pack that is on, by id.
    pub(crate) fn view_by_id(&self, id: &str) -> Option<&SavedView> {
        match self.views().iter().find(|view| view.id == id) {
            Some(view) => Some(view),
            None => self.in_pack(id).map(|(pack, at)| &self.packs[pack].views[at]),
        }
    }

    /// The view `at` of the pack at `pack`, while that pack is on.
    pub(crate) fn pack_view(&self, pack: usize, at: usize) -> Option<&SavedView> {
        self.packs.get(pack).filter(|pack| self.pack_on(&pack.about.id)).and_then(|pack| pack.views.get(at))
    }

    pub fn apply_view(&mut self, at: usize) {
        if let Some(saved) = self.views.views.get(at) {
            saved.apply_to(self.view.get_mut());
        }
    }

    pub fn apply_pack_view(&mut self, pack: usize, at: usize) {
        if self.pack_view(pack, at).is_some() {
            self.packs[pack].views[at].apply_to(self.view.get_mut());
        }
    }

    /// The active view as it was kept.
    pub fn reset_view(&mut self) {
        if let Some(at) = self.active(self.view()) {
            self.apply_view(at);
        } else if let Some((pack, at)) = self.active_in_pack(self.view()) {
            self.apply_pack_view(pack, at);
        }
    }

    /// The filters as a new view, with the layers if `look`; it becomes the active one.
    pub fn save_view(&mut self, name: String, look: bool) {
        let view = self.view();
        let id = storage::random_hex::<8>();
        let saved = SavedView { id: id.clone(), name, filters: view.filters.clone(), look: look.then_some(view.look) };
        self.views.get_mut().views.push(saved);
        self.view.get_mut().active = Some(id);
    }

    /// The user's view on keeps the filters, and the layers if it kept them.
    pub fn update_view(&mut self) {
        let Some(at) = self.active(self.view()) else { return };
        let (filters, look) = (self.view().filters.clone(), self.view().look);
        let saved = &mut self.views.get_mut().views[at];
        saved.filters = filters;
        saved.look = saved.look.map(|_| look);
    }

    pub fn rename_view(&mut self, id: &str, name: String) {
        if let Some(view) = self.views.get_mut().views.iter_mut().find(|view| view.id == id) {
            view.name = name;
        }
    }

    /// Deletes the user's view on; the filters stay.
    pub fn delete_view(&mut self) {
        if let Some(at) = self.active(self.view()) {
            self.views.get_mut().views.remove(at);
            self.view.get_mut().active = None;
        }
    }

    /// `views` the user has no view of the same id of, after theirs.
    pub(in crate::map::state) fn add_views(&mut self, views: Vec<SavedView>) {
        let fresh: Vec<SavedView> = views.into_iter().filter(|view| !self.views().iter().any(|kept| kept.id == view.id)).collect();
        if !fresh.is_empty() {
            self.views.get_mut().views.extend(fresh);
        }
    }
}
