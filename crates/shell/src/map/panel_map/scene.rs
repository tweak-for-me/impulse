use std::rc::Rc;

use client::{
    api::{MapGroup, MapLabel, MapPin, MapProgress, MapRegion, MapScene, MapSet},
    map::state::{Face, Layers, ProgressTally, Saved},
};
use model::Map;
use rustc_hash::FxHashMap;

use super::{PanelMap, Place, point};

impl PanelMap {
    pub(super) fn build(map: Rc<Map>, saved: &Saved, layers: &Layers, name: String, names: impl Iterator<Item = String>) -> Self {
        let sets = map
            .tile_sets
            .iter()
            .zip(names)
            .map(|(set, name)| {
                let t = &set.tiles;
                MapSet { name, size: t.size, min: t.min_zoom, max: t.max_zoom, bounds: t.bounds.map(|b| b.map(point)) }
            })
            .collect();
        let labels = map
            .labels
            .iter()
            .map(|l| MapLabel { text: l.text.clone(), at: point(l.at), color: l.color, size: l.size, zoom: l.zoom })
            .collect();
        let regions = map
            .regions
            .iter()
            .map(|r| MapRegion {
                name: r.name.clone(),
                color: r.color,
                thickness: r.thickness,
                zoom: r.zoom,
                outlines: r.outlines.iter().map(|ring| ring.iter().copied().map(point).collect()).collect(),
            })
            .collect();
        let mut groups = Vec::new();
        let mut offsets = Vec::new();
        let defaults = client::map::state::View::first(&map);
        for category in &layers.categories {
            offsets.push(groups.len());
            for group in &category.groups {
                groups.push(MapGroup {
                    category: category.name.clone(),
                    name: group.name.clone(),
                    color: group.color,
                    shown: !defaults.hides(&group.id),
                });
            }
        }
        let group = |(category, slot): (usize, usize)| (offsets[category] + slot) as u32;
        let mut faces = Vec::new();
        let mut by_face = FxHashMap::default();
        let mut icon = |face: &Face| {
            *by_face.entry(face.clone()).or_insert_with(|| {
                faces.push(face.clone());
                faces.len() as u32 - 1
            })
        };
        let mut places = Vec::new();
        let mut pins = Vec::new();
        let mut stamps = Vec::new();
        for (index, pin) in map.pins.iter().enumerate().filter(|(i, _)| !layers.hides(*i)) {
            let id = pins.len() as u32;
            let layer = layers.group(pin.group);
            pins.push(MapPin {
                id,
                at: point(pin.at),
                name: pin.name.clone(),
                group: Some(group(pin.group)),
                color: layer.color,
                icon: layer.face.as_ref().map(&mut icon),
                teleport: pin.position.is_some(),
            });
            places.push(Place::Map(index));
            stamps.push(0);
        }
        for pin in saved.pins() {
            let id = pins.len() as u32;
            pins.push(MapPin {
                id,
                at: pin.at,
                name: pin.name.clone(),
                group: layers.group_of(pin).map(group),
                color: layers.color_of(pin),
                icon: layers.face_of(pin).map(&mut icon),
                teleport: pin.position.is_some() || map.frame.is_some(),
            });
            places.push(Place::Mine(pin.id.clone()));
            stamps.push(pin.updated);
        }
        let progress = progress(&map, saved, &places);
        let scene = MapScene { name, background: map.background, sets, groups, pins, labels, regions };
        let handles = places.iter().cloned().enumerate().map(|(i, place)| (place, i as u32)).collect();
        Self { map, places, handles, faces, stamps, scene: scene.into(), progress: progress.into() }
    }
}

fn progress(map: &Map, saved: &Saved, places: &[Place]) -> MapProgress {
    let mut progress = ProgressTally::default();
    let mut found = Vec::new();
    for (id, place) in places.iter().enumerate() {
        let (original, on) = match place {
            Place::Map(index) => {
                let pin = &map.pins[*index];
                (Some(pin.id.as_str()), saved.found(&pin.id))
            }
            Place::Mine(id) => {
                let Some(pin) = saved.active_pin(id) else { continue };
                (pin.stands_for(), saved.found_mine(pin))
            }
        };
        progress.add(original, on);
        if on {
            found.push(id as u32);
        }
    }
    MapProgress { found, done: progress.tally.found as u32, total: progress.tally.total as u32 }
}

impl PanelMap {
    pub fn update_progress(&mut self, maps: &super::Maps, cx: &gpui_kit::App) -> bool {
        let Some(board) = self.board(maps, cx) else { return false };
        let next = progress(&self.map, &board.saved, &self.places);
        if next == *self.progress {
            return false;
        }
        self.progress = next.into();
        true
    }
}

#[cfg(test)]
mod tests {
    use client::map::state::Link;
    use model::{Category, Group, Pin, Point};

    use super::*;

    fn map() -> Rc<Map> {
        let group = Group { id: "internal_group".into(), name: "Chests".into(), icon: None };
        let category = Category { id: "internal_category".into(), name: "Loot".into(), color: 1, shown: true, groups: vec![group] };
        let pin = |id: &str| Pin {
            id: id.into(),
            at: Point { x: 0.3, y: 0.2 },
            name: "A".into(),
            description: "card only".into(),
            group: (0, 0),
            image: None,
            video: None,
            position: None,
            level: None,
        };
        Rc::new(Map {
            tile_sets: vec![],
            background: 0,
            categories: vec![category],
            pins: vec![pin("internal_a"), pin("internal_b")],
            regions: vec![],
            labels: vec![],
            frame: None,
            teleport: false,
            unfinished: false,
        })
    }

    #[test]
    fn a_copy_and_its_original_share_one_mark_and_a_moved_copy_refuses_its_old_handle() {
        let map = map();
        let mut saved = Saved::default();
        let copy = saved.clone_pin(&map, &map.pins[0]);
        saved.toggle_hidden("internal_a");
        saved.set_found_mine(&copy, true);
        let view = PanelMap::build(map.clone(), &saved, &Layers::new(&map, &saved), String::new(), std::iter::empty());
        assert_eq!(view.progress.found, [0, 2]);
        assert_eq!((view.progress.done, view.progress.total), (1, 2));
        saved.move_pin(&copy, Point { x: 0.1, y: 0.4 }, None);
        assert!(view.place(2, &saved).is_none());
    }

    #[test]
    fn filters_are_local_but_hidden_pins_and_progress_are_shared() {
        let map = map();
        let mut saved = Saved::default();
        saved.toggle_hidden("internal_a");
        saved.view_mut().hide(&Link::Map("internal_group".into()), true);
        saved.add_pin(map.pins[0].at, None, "Loose".into(), None);
        let show = |s: &Saved| PanelMap::build(map.clone(), s, &Layers::new(&map, s), "Test".into(), std::iter::empty());
        let first = show(&saved);
        assert_eq!(first.scene.pins.len(), 2);
        assert!(first.scene.groups[0].shown);
        assert!(matches!(first.place(0, &saved), Some(Place::Map(1))));
        assert!(first.place(2, &saved).is_none());
        let json = serde_json::to_string(&*first.scene).unwrap();
        assert!(!json.contains("internal_") && !json.contains("card only"));
        saved.set_found("internal_b", true);
        let second = show(&saved);
        assert!(first.same_scene(&second) && !first.same_progress(&second));
        assert_eq!((second.progress.total, second.progress.done), (2, 1));
        assert_eq!(second.progress.found, [0]);
        assert!(super::progress(&map, &saved, &first.places) == *second.progress);
        saved.toggle_hidden("internal_b");
        assert!(second.place(0, &saved).is_none());
        let third = show(&saved);
        assert!(second.same_base(&third) && !second.same_scene(&third));
        let category = saved.add_category("Camp".into(), 2);
        saved.add_group("Food".into(), Link::Own(category.to_string()), None, None);
        assert!(!third.same_base(&show(&saved)));
    }
}
