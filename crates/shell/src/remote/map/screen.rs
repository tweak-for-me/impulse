//! Each map watch's own screen: its filters and search over the shared map, listed by the desktop's rules. The desktop's
//! filters never reach it, nor its the desktop's.

use std::{collections::HashMap, rc::Rc, sync::Arc};

use client::{
    Load,
    api::{
        Watch,
        map::{MapCommand, MapList},
    },
    map::{
        listing::Search,
        state::{LayerChange, Saved, View},
    },
    remote::Devices,
};
use gpui_kit::{App, Context};

use super::Published;
use crate::{
    map::Maps,
    remote::{Dirty, Remote, State},
};

#[derive(Default)]
pub(super) struct Screens(HashMap<Watch, Screen>);

struct Screen {
    search: Search,
    /// The map copy its filters are of: another starts them over.
    base: u32,
    /// The scene and Found it listed last: another lists again.
    listed: (u32, u32),
    cached: Option<Arc<MapList>>,
}

impl Screens {
    pub fn listed(&self, watch: Watch, scene: u32) -> bool {
        self.0.get(&watch).is_some_and(|screen| screen.lists(scene))
    }

    /// What every screen counts by changed.
    pub fn relist(&mut self) {
        self.0.values_mut().for_each(|screen| screen.cached = None);
    }

    pub fn notes_changed(&mut self, map: &Published) {
        for screen in self.0.values_mut().filter(|s| s.search.searching()) {
            map.scene.index.adopt(&mut screen.search, &map.content);
            screen.cached = None;
        }
    }
}

impl Remote {
    /// The lists of the screens that changed, or whose scene or Found did; a new watch gets a screen, one gone loses it.
    pub(in crate::remote) fn publish_lists(&mut self, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        let watches = on.views.map_watches();
        on.map.screens.0.retain(|watch, _| watches.contains(watch));
        let sharing = &mut on.map;
        let (Some(map), Some(progress)) = (&sharing.current, sharing.progress) else { return };
        let maps = self.maps.read(cx);
        let (catalog, teleports) = (map.catalog(maps, cx), maps.teleports(cx));
        let (base, scene) = (sharing.base_id, map.scene.id);
        for watch in watches {
            let Some(device) = on.views.map_device(watch, scene) else { continue };
            let fresh = || Screen::new(self.devices.map_view(device, &map.map_id, map.content.map()), base);
            let screen = sharing.screens.0.entry(watch).or_insert_with(fresh);
            if screen.base != base {
                *screen = fresh();
            }
            if let Some(list) = screen.update((scene, progress), map, &catalog, teleports) {
                on.views.map_list(watch, list.clone());
            }
        }
    }

    /// A command for `watch`'s screen, made on the scene it listed last.
    pub(in crate::remote) fn screen_command(&mut self, watch: Watch, scene: u32, command: MapCommand, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        let Some(map) = on.map.current.as_ref().filter(|map| map.scene.id == scene) else { return };
        let Some(screen) = on.map.screens.0.get_mut(&watch).filter(|screen| screen.lists(scene)) else { return };
        let Some(device) = on.views.map_device(watch, scene) else { return };
        let catalog = map.catalog(self.maps.read(cx), cx);
        if let Some(change) = screen.apply(command, map, &catalog) {
            Devices::save_layer(&mut self.devices, device, &map.map_id, change);
        }
        self.touch(Dirty::LISTS, cx);
    }
}

impl Published {
    /// The map's newest views while the shared copy is still the published one.
    fn catalog(&self, maps: &Maps, cx: &App) -> Rc<Saved> {
        match maps.snapshot(cx) {
            Load::Ready((_, content)) if Rc::ptr_eq(content.map(), self.content.map()) => content.saved().clone(),
            _ => self.content.saved().clone(),
        }
    }
}

impl Screen {
    /// Its last list was of `scene`: a command names the scene it was made on.
    fn lists(&self, scene: u32) -> bool {
        self.listed.0 == scene
    }

    fn new(view: View, base: u32) -> Self {
        Self { search: Search::own(view), base, listed: (0, 0), cached: None }
    }

    fn apply(&mut self, command: MapCommand, map: &Published, catalog: &Saved) -> Option<LayerChange> {
        let layer = map.scene.index.apply(&mut self.search, command, &map.content, catalog);
        if layer.is_none() {
            self.cached = None;
        }
        layer
    }

    fn update(&mut self, ids: (u32, u32), map: &Published, catalog: &Saved, teleports: bool) -> Option<&Arc<MapList>> {
        if self.listed.0 != ids.0 {
            map.scene.index.adopt(&mut self.search, &map.content);
        }
        if self.listed != ids || self.cached.is_none() {
            self.cached = Some(Arc::new(map.scene.index.list(ids, &self.search, &map.content, catalog, teleports)));
            self.listed = ids;
        } else if !Arc::make_mut(self.cached.as_mut()?).refresh_look(&self.search, &map.content, catalog) {
            return None;
        }
        self.cached.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_choices_reuse_membership_and_update_the_saved_view_badge() {
        let mut saved = Saved::default();
        for i in 0..10_000 {
            saved.add_pin(model::Point { x: 0.5, y: 0.5 }, None, format!("Camp {i}"), None);
        }
        saved.save_view("Camps".into(), true);
        let map = Published::for_screen(saved);
        let catalog = map.content.saved();
        let mut screen = Screen::new(catalog.view().clone(), 1);
        let first = screen.update((1, 1), &map, catalog, false).unwrap();
        assert_eq!(first.tally, (0, 10_000));
        let places = first.places.as_ptr();
        for (command, changed) in [
            (MapCommand::Style { set: 1 }, false),
            (MapCommand::Labels { on: false }, true),
            (MapCommand::Labels { on: true }, false),
            (MapCommand::Regions { on: false }, true),
            (MapCommand::Clusters { on: false }, true),
        ] {
            assert!(screen.apply(command, &map, catalog).is_some());
            let list = screen.update((1, 1), &map, catalog, false).unwrap();
            assert_eq!(list.places.as_ptr(), places);
            assert_eq!((list.set, list.changed), (1, changed));
            assert!(screen.update((1, 1), &map, catalog, false).is_none());
        }
        assert_eq!(screen.update((1, 2), &map, catalog, false).unwrap().progress, 2);
        screen.apply(MapCommand::Query { query: "Camp 9999".into() }, &map, catalog);
        screen.apply(MapCommand::Style { set: 0 }, &map, catalog);
        let list = screen.update((1, 2), &map, catalog, false).unwrap();
        assert_eq!((list.set, list.tally), (0, (0, 1)));
    }
}
