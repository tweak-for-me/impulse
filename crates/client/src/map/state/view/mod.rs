//! `view.json`: what this device shows of a map (filters, layers, the camera).

mod views;

use model::{Map, Region, TileSet};
use rustc_hash::FxHashSet as HashSet;
use serde::{Deserialize, Serialize};

use super::{Layers, Link, MINE};
pub(super) use views::Views;
pub use views::{CurrentView, SavedView};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct View {
    #[serde(flatten)]
    pub filters: Filters,
    #[serde(flatten)]
    pub look: Look,
    /// Region titles older builds saved under this key, until a copy of the map names them (`resolve`).
    #[serde(rename = "hidden_regions")]
    pub hidden_labels: HashSet<String>,
    /// Presets of the user's pins not shown, by id.
    pub hidden_presets: HashSet<String>,
    /// The user's view (`views.json`) applied last, until a built-in one is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
    /// Center and span.
    #[serde(rename = "view")]
    pub camera: Option<(f64, f64, f64)>,
    /// The map's turn clockwise, in radians.
    #[serde(skip_serializing_if = "is_upright")]
    pub angle: f64,
    /// The chosen tile set's id; `None` or one the map no longer has: its first.
    pub tile_set: Option<String>,
    /// The group a pin was last put in: a new one goes there unless a group's list is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_group: Option<Link>,
}

fn is_upright(angle: &f64) -> bool {
    *angle == 0.
}

/// What a view picks: groups, regions, found or not, teleportable.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filters {
    /// The map's group ids.
    #[serde(rename = "hidden")]
    pub(super) hidden_groups: HashSet<String>,
    /// The user's group ids; apart from the map's, whose ids could be any.
    pub(super) hidden_mine: HashSet<String>,
    /// Region ids.
    #[serde(rename = "hidden_region_ids")]
    pub hidden_regions: HashSet<String>,
    /// At most one of these two.
    pub unfound_only: bool,
    pub found_only: bool,
    pub teleport_only: bool,
}

/// SHOW ON MAP's layers: `screen::Screen`'s for every map, a map's own under a view that keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub labels: bool,
    pub regions: bool,
    pub clusters: bool,
    /// The minimap groups close pins too, while `clusters`.
    pub mini_clusters: bool,
    /// How far above or below the player near pins are.
    pub rises: bool,
}

/// One explicit choice. Tile sets keep their id across map revisions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerChange {
    Labels(bool),
    Regions(bool),
    Clusters(bool),
    Style(String),
}

impl LayerChange {
    pub(crate) fn apply(&self, view: &mut View) {
        match self {
            Self::Labels(on) => view.look.labels = *on,
            Self::Regions(on) => view.look.regions = *on,
            Self::Clusters(on) => view.look.clusters = *on,
            Self::Style(id) => view.tile_set = Some(id.clone()),
        }
    }
}

/// A view every map has: its filters only, never kept as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    Everything,
    Unfound,
    Found,
    Nothing,
}

impl Builtin {
    pub const ALL: [Self; 4] = [Self::Everything, Self::Unfound, Self::Found, Self::Nothing];
}

impl Default for Look {
    fn default() -> Self {
        Self { labels: true, regions: true, clusters: true, mini_clusters: false, rises: true }
    }
}

impl Filters {
    pub fn hides(&self, id: &Link) -> bool {
        match id {
            Link::Map(id) => self.hidden_groups.contains(id),
            Link::Own(id) => self.hidden_mine.contains(id),
        }
    }
}

impl View {
    /// A map seen for the first time hides what its source hides by default.
    pub(crate) fn first(map: &Map) -> Self {
        let hidden = map.categories.iter().filter(|category| !category.shown);
        let hidden_groups = hidden.flat_map(|category| category.groups.iter().map(|group| group.id.clone())).collect();
        Self { filters: Filters { hidden_groups, ..Filters::default() }, ..Self::default() }
    }

    /// The chosen tile set, else the first.
    pub fn tile_set_of<'a>(&self, map: &'a Map) -> (usize, &'a TileSet) {
        map.tile_set(self.tile_set.as_deref())
    }

    pub fn hides(&self, id: &Link) -> bool {
        self.filters.hides(id)
    }

    pub fn hide(&mut self, id: &Link, hide: bool) {
        let (set, id) = match id {
            Link::Map(id) => (&mut self.filters.hidden_groups, id),
            Link::Own(id) => (&mut self.filters.hidden_mine, id),
        };
        if hide {
            set.insert(id.clone());
        } else {
            set.remove(id);
        }
    }

    /// Hides every group but `ids`.
    pub fn show_only(&mut self, ids: &[Link], layers: &Layers) {
        layers.groups().for_each(|group| self.hide(&group.id, !ids.contains(&group.id)));
    }

    /// A title an older build saved hides the regions of that name; one no region has yet waits for another copy. So does
    /// a hidden id no region has but a title (0.7 named a region without an id by its title), which then leaves.
    pub fn resolve(&mut self, regions: &[Region]) {
        let hidden = &mut self.filters.hidden_regions;
        let named = |title: &str| regions.iter().filter(|region| region.name == title).map(|region| region.id.clone()).collect::<Vec<_>>();
        let titles: Vec<String> =
            hidden.iter().filter(|id| !regions.iter().any(|region| region.id == **id) && !named(id).is_empty()).cloned().collect();
        for title in titles {
            hidden.remove(&title);
            hidden.extend(named(&title));
        }
        self.hidden_labels.retain(|label| {
            let ids = named(label);
            let found = !ids.is_empty();
            hidden.extend(ids);
            !found
        });
    }

    /// Sets the filters `view` stands for and leaves the user's view; layers and the user's pins stay.
    pub fn apply(&mut self, view: Builtin, layers: &Layers) {
        self.set_filters(Filters { unfound_only: view == Builtin::Unfound, found_only: view == Builtin::Found, ..Filters::default() });
        if view == Builtin::Nothing {
            layers.groups().for_each(|group| self.hide(&group.id, true));
        }
        self.active = None;
    }

    pub(super) fn set_filters(&mut self, filters: Filters) {
        self.filters = filters;
        // Titles an older build hid would hide their regions again in a later copy.
        self.hidden_labels.clear();
    }

    /// The built-in view the filters are, if any; TELEPORTABLE ONLY counts only where the player `teleports`.
    pub(crate) fn builtin(&self, map: &Map, layers: &Layers, teleports: bool) -> Option<Builtin> {
        let Filters { hidden_regions, unfound_only, found_only, teleport_only, .. } = &self.filters;
        let regions = map.regions.iter().any(|region| hidden_regions.contains(&region.id));
        if regions || *teleport_only && teleports {
            return None;
        }
        let (hidden, all) = layers.groups().fold((0, 0), |(hidden, all), group| (hidden + usize::from(self.hides(&group.id)), all + 1));
        match (hidden, unfound_only, found_only) {
            (0, false, false) => Some(Builtin::Everything),
            (0, true, false) => Some(Builtin::Unfound),
            (0, false, true) => Some(Builtin::Found),
            (hidden, false, false) if hidden == all => Some(Builtin::Nothing),
            _ => None,
        }
    }

    pub fn pins_shown(&self) -> bool {
        !self.hidden_presets.contains(MINE)
    }

    pub fn toggle_pins(&mut self) {
        if !self.hidden_presets.remove(MINE) {
            self.hidden_presets.insert(MINE.to_owned());
        }
    }
}
