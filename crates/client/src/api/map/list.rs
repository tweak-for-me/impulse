//! A watch's list of its scene: the desktop sidebar's membership and counts, by the screen's own filters.

use super::{MapBuiltin, MapCommand, MapIndex, MapList, MapLook, MapPick, MapViewName, project::Bits};
use crate::map::{
    Content,
    listing::Search,
    state::{Builtin, CurrentView, LayerChange, Look, Saved, SavedView},
};

/// Views named per section, characters per name or query, and the views' share of `LIST_BYTES`: the pins' bits and
/// tallies (at most `MOST_PINS` and `MOST_GROUPS`) fit in the rest.
const MOST_VIEWS: usize = 64;
const NAME_CHARS: usize = 80;
const CATALOG_BYTES: usize = 64 << 10;

impl MapIndex {
    /// `search`'s list of this scene, counted over `content` (the scene's places with Found as of `progress`). The views
    /// and what the filters are come from `catalog`, the map's newest state. A place a pack hides is not in the scene:
    /// a scoped list leaves it out.
    pub fn list(&self, (scene, progress): (u32, u32), search: &Search, content: &Content, catalog: &Saved, teleports: bool) -> MapList {
        let map = content.map();
        let listing = search.listing(map, content.saved(), &self.layers, teleports);
        let members = listing.counts();
        let view = listing.view();
        // Only a scoped list can inspect a switched-off group. The whole scope is that one group.
        let off_stage = search.scope().is_some_and(|at| view.hides(&self.layers.group(at).id));
        let places = members.places.iter().filter_map(|place| self.handle(place).map(|id| id as usize));
        let filters = &view.filters;
        let groups: Vec<_> = self.layers.groups().collect();
        let available = members.available;
        let face = catalog.current_of(view, map, &self.layers, teleports);
        let mut room = CATALOG_BYTES;
        let views = names(catalog.views(), &mut room);
        let packs = catalog
            .packs_on()
            .filter(|pack| !pack.views().is_empty())
            .take(MOST_VIEWS)
            .map_while(|pack| Some((fit(&pack.about.name, "", &mut room)?, names(pack.views(), &mut room))))
            .collect();
        MapList {
            scene,
            progress,
            places: bits(self.places.len(), places),
            stage: off_stage.then(|| Bits::default().encode(self.places.len())),
            tally: (members.progress.found, members.progress.total),
            groups: members.groups.iter().flatten().map(|tally| (tally.found, tally.total)).collect(),
            hidden: bits(groups.len(), (0..groups.len()).filter(|&at| view.hides(&groups[at].id))),
            regions: bits(
                self.regions.len(),
                (0..self.regions.len()).filter(|&at| filters.hidden_regions.contains(&map.regions[self.regions[at]].id)),
            ),
            teleport_only: filters.teleport_only,
            teleports,
            pins: view.pins_shown(),
            query: search.query().to_owned(),
            scope: search.scope(),
            look: view.look.into(),
            set: view.tile_set_of(map).0,
            available: (available.found, available.total),
            views,
            packs,
            view: match face {
                CurrentView::Builtin(view) => Some(MapPick::Builtin { view: view.into() }),
                CurrentView::Own { at, .. } => Some(MapPick::Saved { id: catalog.views()[at].id.clone() }),
                CurrentView::Pack { pack, at, .. } => Some(MapPick::Saved { id: catalog.packs()[pack].views()[at].id.clone() }),
                CurrentView::Custom => None,
            },
            changed: matches!(face, CurrentView::Own { changed: true, .. } | CurrentView::Pack { changed: true, .. }),
        }
    }

    /// Moves a screen's search onto this scene: the index of its copy, its scope and the user's pins it finds.
    pub fn adopt(&self, search: &mut Search, content: &Content) {
        search.install(content.haystacks().clone());
        search.recount(content.saved(), &self.layers);
    }

    /// A screen's command on its own filters and search; groups are this scene's, views `catalog`'s.
    pub fn apply(&self, search: &mut Search, command: MapCommand, content: &Content, catalog: &Saved) -> Option<LayerChange> {
        let layers = &self.layers;
        let group = |category: usize, at: usize| layers.categories.get(category).and_then(|category| category.groups.get(at));
        match command {
            MapCommand::Query { query } => {
                search.set_query(&short(&query), content.saved(), layers);
                return None;
            }
            MapCommand::Scope { group: at } => {
                search.set_scope(at.filter(|&(category, at)| group(category, at).is_some()), layers);
                return None;
            }
            _ => {}
        }
        let view = search.own_view()?;
        let mut layer = None;
        match command {
            MapCommand::View { view: MapPick::Builtin { view: builtin } } => view.apply(builtin.into(), layers),
            MapCommand::View { view: MapPick::Saved { id } } => {
                if let Some(saved) = catalog.view_by_id(&id) {
                    saved.apply_to(view);
                }
            }
            MapCommand::Group { category, group: at, shown } => {
                if let Some(group) = group(category, at) {
                    view.hide(&group.id, !shown);
                }
            }
            MapCommand::Category { category, shown } => {
                for group in layers.categories.get(category).map_or(&[][..], |category| &category.groups) {
                    view.hide(&group.id, !shown);
                }
            }
            MapCommand::ShowOnly { category, group: at } => {
                if let Some(group) = group(category, at) {
                    view.show_only(std::slice::from_ref(&group.id), layers);
                }
            }
            MapCommand::TeleportOnly { on } => view.filters.teleport_only = on,
            MapCommand::Pins { shown } => {
                if view.pins_shown() != shown {
                    view.toggle_pins();
                }
            }
            MapCommand::Labels { on } => layer = Some(LayerChange::Labels(on)),
            MapCommand::Regions { on } => layer = Some(LayerChange::Regions(on)),
            MapCommand::Clusters { on } => layer = Some(LayerChange::Clusters(on)),
            MapCommand::Style { set } => layer = Some(LayerChange::Style(content.map().tile_sets.get(set)?.id.clone())),
            MapCommand::Query { .. } | MapCommand::Scope { .. } => {}
        }
        let change = layer?;
        change.apply(view);
        Some(change)
    }
}

impl MapList {
    /// Layer choices do not change membership or counts, but can modify a saved view.
    pub fn refresh_look(&mut self, search: &Search, content: &Content, catalog: &Saved) -> bool {
        let view = search.view(content.saved());
        let look = view.look.into();
        let set = view.tile_set_of(content.map()).0;
        if self.look == look && self.set == set {
            return false;
        }
        self.look = look;
        self.set = set;
        if let Some(MapPick::Saved { id }) = &self.view {
            self.changed = catalog.view_by_id(id).is_some_and(|saved| saved.differs(view));
        }
        true
    }
}

impl From<Look> for MapLook {
    fn from(look: Look) -> Self {
        Self { labels: look.labels, regions: look.regions, clusters: look.clusters }
    }
}

impl From<Builtin> for MapBuiltin {
    fn from(view: Builtin) -> Self {
        match view {
            Builtin::Everything => Self::Everything,
            Builtin::Unfound => Self::Unfound,
            Builtin::Found => Self::Found,
            Builtin::Nothing => Self::Nothing,
        }
    }
}

impl From<MapBuiltin> for Builtin {
    fn from(view: MapBuiltin) -> Self {
        match view {
            MapBuiltin::Everything => Self::Everything,
            MapBuiltin::Unfound => Self::Unfound,
            MapBuiltin::Found => Self::Found,
            MapBuiltin::Nothing => Self::Nothing,
        }
    }
}

/// `views` while they fit in `room`.
fn names(views: &[SavedView], room: &mut usize) -> Vec<MapViewName> {
    let named = |view: &SavedView| Some(MapViewName { id: view.id.clone(), name: fit(&view.name, &view.id, room)? });
    views.iter().take(MOST_VIEWS).map_while(named).collect()
}

/// `name`, short, if it and `id` fit in `room` as JSON (a quote or backslash escaped).
fn fit(name: &str, id: &str, room: &mut usize) -> Option<String> {
    let name = short(name);
    *room = room.checked_sub(2 * name.len() + id.len() + 32)?;
    Some(name)
}

/// Printable and at most `NAME_CHARS`.
fn short(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(NAME_CHARS).collect()
}

/// `on`, each below `len`, as bits.
fn bits(len: usize, on: impl Iterator<Item = usize>) -> String {
    let mut bits = Bits::default();
    for at in on {
        bits.set(at);
    }
    bits.encode(len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_printable_and_short_and_stop_where_the_room_ends() {
        assert_eq!(short(&format!("\u{7}{}", "é".repeat(100))), "é".repeat(NAME_CHARS));
        let mut room = 100;
        assert_eq!(fit("a\"b", "id", &mut room).as_deref(), Some("a\"b"));
        assert_eq!((fit(&"x".repeat(30), "", &mut room), room), (None, 60));
    }
}
