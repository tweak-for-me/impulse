//! Only explicit layer choices outlive a watch. A preset can change the rest of the screen's look.

use std::{collections::HashMap, mem::discriminant};

use model::{Map, Ref};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::Devices;
use crate::{
    map::state::{LayerChange, View},
    storage::{Stored, name},
};

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(super) struct Choices {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    layers: Vec<LayerChange>,
    // Keep the on-disk list for each map. Only its style is map-specific.
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    maps: HashMap<String, [LayerChange; 1]>,
}

impl Choices {
    fn set_switch(&mut self, change: LayerChange) {
        self.layers.retain(|old| discriminant(old) != discriminant(&change));
        self.layers.push(change);
    }
}

// An unreadable preference must not unpair the device.
fn changes(value: Value) -> impl Iterator<Item = LayerChange> {
    let values = match value {
        Value::Array(items) => items,
        _ => Vec::new(),
    };
    values.into_iter().filter_map(|item| serde_json::from_value(item).ok())
}

pub(super) fn read<'de, D: Deserializer<'de>>(data: D) -> Result<Choices, D::Error> {
    let mut fields = Value::deserialize(data)?;
    let mut choices = Choices::default();
    for change in changes(fields["layers"].take()) {
        if !matches!(change, LayerChange::Style(_)) {
            choices.set_switch(change);
        }
    }
    let Value::Object(maps) = fields["maps"].take() else { return Ok(choices) };
    let mut legacy = Vec::new();
    for (id, value) in maps {
        for change in changes(value) {
            if matches!(change, LayerChange::Style(_)) {
                choices.maps.insert(id.clone(), [change]);
            } else if !legacy.contains(&change) {
                legacy.push(change);
            }
        }
    }
    // Per-map switches had no timestamps. Fill unset switches only where the maps agree.
    for change in &legacy {
        let same = |other: &LayerChange| discriminant(other) == discriminant(change);
        if !choices.layers.iter().any(same) && !legacy.iter().any(|other| same(other) && other != change) {
            choices.layers.push(change.clone());
        }
    }
    Ok(choices)
}

/// What a map's style is kept under: a read and a save must agree, or a saved style is lost.
fn map_key(id: &Ref) -> String {
    name(&id.to_string())
}

impl Devices {
    pub fn map_view(&self, device: u32, id: &Ref, map: &Map) -> View {
        let mut view = View::first(map);
        let Some(device) = self.list.iter().find(|d| d.id == device) else { return view };
        for change in &device.choices.layers {
            change.apply(&mut view);
        }
        if let Some([style]) = device.choices.maps.get(&map_key(id)) {
            style.apply(&mut view);
        }
        view
    }

    /// Only the published map and its tile sets can supply keys, never the socket.
    pub fn save_layer(devices: &mut Stored<Self>, device: u32, id: &Ref, change: LayerChange) {
        let Some(at) = devices.list.iter().position(|d| d.id == device) else { return };
        let saved = &devices.list[at].choices;
        if matches!(change, LayerChange::Style(_)) {
            let key = map_key(id);
            let style = [change];
            if saved.maps.get(&key) != Some(&style) {
                devices.get_mut().list[at].choices.maps.insert(key, style);
            }
        } else if !saved.layers.contains(&change) {
            devices.get_mut().list[at].choices.set_switch(change);
        }
        devices.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::state::{
            Look,
            tests::{id, map},
        },
        storage::temp_paths,
    };

    #[test]
    fn a_pair_keeps_switches_across_maps_and_styles_separate_on_reopen() {
        let mut devices = Stored::<Devices>::default();
        devices.get_mut().add("Android");
        devices.get_mut().add("iPhone");
        let bay = id("bay");
        Devices::save_layer(&mut devices, 0, &bay, LayerChange::Labels(false));
        Devices::save_layer(&mut devices, 0, &bay, LayerChange::Style("snow".into()));
        Devices::save_layer(&mut devices, 0, &bay, LayerChange::Clusters(false));
        Devices::save_layer(&mut devices, 1, &bay, LayerChange::Regions(false));
        let cave = id("cave");
        Devices::save_layer(&mut devices, 0, &cave, LayerChange::Labels(true));
        assert!(devices.map_view(0, &bay, &map()).look.labels);
        Devices::save_layer(&mut devices, 0, &cave, LayerChange::Labels(false));
        for i in 0..150 {
            Devices::save_layer(&mut devices, 0, &id(&i.to_string()), LayerChange::Regions(false));
        }
        let raw = serde_json::to_value(&*devices).unwrap();
        assert_eq!(raw["list"][0]["maps"].as_object().unwrap().len(), 1);
        assert_eq!(raw["list"][0]["layers"].as_array().unwrap().len(), 3);
        let mut saved: Devices = serde_json::from_value(raw).unwrap();
        let map = map();
        let first = saved.map_view(0, &bay, &map);
        assert!(!first.look.labels && !first.look.clusters && !first.look.regions);
        assert_eq!(first.tile_set.as_deref(), Some("snow"));
        assert_eq!(first.tile_set_of(&map).0, 0);
        let other = saved.map_view(0, &cave, &map);
        assert_eq!(other.look, first.look);
        assert_eq!(other.tile_set, None);
        assert_eq!(saved.map_view(1, &bay, &map).look, Look { regions: false, ..Look::default() });
        saved.revoke(0);
        assert!(!serde_json::to_string(&saved).unwrap().contains("snow"));
    }

    #[test]
    fn choosing_the_same_style_retries_an_unsaved_change() {
        let paths = temp_paths();
        let file = paths.remote_devices();
        let mut devices = Stored::<Devices>::load(file.clone());
        devices.get_mut().add("Android");
        let bay = id("bay");
        let style = LayerChange::Style("snow".into());
        std::fs::create_dir_all(&file).unwrap();
        Devices::save_layer(&mut devices, 0, &bay, style.clone());
        assert!(devices.unsaved());
        std::fs::remove_dir(&file).unwrap();
        Devices::save_layer(&mut devices, 0, &bay, style);
        let reopened = Stored::<Devices>::load(file);
        assert_eq!(reopened.map_view(0, &bay, &map()).tile_set.as_deref(), Some("snow"));
    }

    #[test]
    fn older_maps_share_only_the_switches_they_agree_on() {
        let mut devices = Devices::default();
        devices.add("Android");
        let bay = id("bay");
        let mut raw = serde_json::to_value(&devices).unwrap();
        raw["list"][0]["maps"] = serde_json::json!({
            (name(&bay.to_string())): [{"style": "snow"}, {"labels": false}, {"regions": true}],
            "other": [{"labels": false}, {"regions": false}, {"clusters": false}],
            "third": [{"regions": false}]
        });
        let kept: Devices = serde_json::from_value(raw).unwrap();
        let map = map();
        let first = kept.map_view(0, &bay, &map);
        assert_eq!(first.look, Look { labels: false, clusters: false, ..Look::default() });
        assert_eq!(first.tile_set.as_deref(), Some("snow"));
        assert_eq!(kept.map_view(0, &id("cave"), &map).look, first.look);
    }

    #[test]
    fn a_bad_map_preference_does_not_drop_the_pair_or_other_maps() {
        let mut devices = Devices::default();
        let token = devices.add("Android");
        let mut raw = serde_json::to_value(&devices).unwrap();
        raw["list"][0]["maps"] = serde_json::json!({"bad": true, "other": [{"regions": true}]});
        raw["list"][0]["layers"] = serde_json::json!([{"regions": false}, {"labels": 123}, {"style": "snow"}]);
        let kept: Devices = serde_json::from_value(raw).unwrap();
        assert_eq!(kept.find(&token), Some(0));
        let view = kept.map_view(0, &id("cave"), &map());
        assert!(!view.look.regions);
        assert_eq!(view.tile_set, None);
    }
}
