//! The files `bindings.json` replaces, taken over once while it is missing: `hotkeys.json` (the switches, each trainer's
//! keys) and `overlay.json` (the app's own). They are never written again: an older build still reads them.

use std::collections::{BTreeMap, HashMap};

use model::{Chord, Key, Ref};
use serde::Deserialize;

use super::{
    Global,
    layer::{Kept, Layer, Record, Saved, slot_key},
};
use crate::storage::{Paths, read};

/// Taken over with this stamp: any choice made since, on any PC, wins.
const TAKEN: u64 = 1;

/// Per cheat, per slot: the keys chosen, `None` for unbound.
type Cheats = HashMap<String, BTreeMap<usize, Option<Vec<u16>>>>;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Hotkeys {
    enabled: Option<bool>,
    game_only: bool,
    #[serde(with = "crate::storage::by_ref")]
    trainers: HashMap<Ref, Cheats>,
}

/// Virtual keys; missing or unusable means the default, empty means none (but the overlay's own).
#[derive(Default, Deserialize)]
#[serde(default)]
struct Overlay {
    hotkey: Option<Vec<u8>>,
    minimap: Option<Vec<u8>>,
    zoom_in: Option<Vec<u8>>,
    zoom_out: Option<Vec<u8>>,
    pin_plain: Option<Vec<u8>>,
    /// 0.7's PIN HERE took a shot: the key a user gave it stays with the shot.
    pin_here: Option<Vec<u8>>,
    mark_nearby: Option<Vec<u8>>,
    show_nearby: Option<Vec<u8>>,
    teleport_nearby: Option<Vec<u8>>,
    teleport_back: Option<Vec<u8>>,
    track_next: Option<Vec<u8>>,
}

impl Overlay {
    fn saved(&self, global: Global) -> &Option<Vec<u8>> {
        match global {
            Global::Overlay => &self.hotkey,
            Global::Minimap => &self.minimap,
            Global::ZoomIn => &self.zoom_in,
            Global::ZoomOut => &self.zoom_out,
            Global::PinHere => &self.pin_plain,
            Global::PinShot => &self.pin_here,
            Global::MarkNearby => &self.mark_nearby,
            Global::ShowNearby => &self.show_nearby,
            Global::TeleportNearby => &self.teleport_nearby,
            Global::TeleportBack => &self.teleport_back,
            Global::TrackNext => &self.track_next,
            // Younger than these files.
            _ => &None,
        }
    }

    fn saved_key(&self, global: Global) -> Option<Key> {
        let vks: Vec<_> = self.saved(global).as_ref()?.iter().copied().map(u16::from).collect();
        let key = Key::from_chord(Chord::from_vks(&vks)?)?;
        let (modifiers, bare) = key.parts();
        // The old file only allowed a modified keyboard key.
        (modifiers != model::Modifiers::default() && bare.vks().count() == 1 && !bare.chord().uses_mouse()).then_some(key)
    }

    /// The key it gave `global`: a default gave way to a key the user held elsewhere.
    fn key(&self, global: Global) -> Option<Key> {
        let overlay = self.saved_key(Global::Overlay).or(Global::Overlay.default_key());
        if global == Global::Overlay {
            return overlay;
        }
        if self.saved(global).as_ref().is_some_and(Vec::is_empty) {
            return None;
        }
        let default = global.default_key();
        let elsewhere = Global::ALL.into_iter().any(|other| !other.required() && other != global && self.saved_key(other) == default);
        self.saved_key(global).or_else(|| default.filter(|_| default != overlay && !elsewhere))
    }
}

/// What the older files held, as `bindings.json` keeps it; `None` when neither is there.
pub(super) fn take_over(paths: &Paths) -> Option<Saved> {
    let (hotkeys, overlay) = (paths.hotkeys(), paths.overlay());
    if !hotkeys.exists() && !overlay.exists() {
        return None;
    }
    // A damaged one gave the defaults before too.
    let (hotkeys, overlay): (Hotkeys, Overlay) = (read(&hotkeys).unwrap_or_default(), read(&overlay).unwrap_or_default());
    let record = |keys| Record { keys, at: TAKEN };
    let mut global = Layer::default();
    for each in Global::ALL {
        let kept = match overlay.key(each) {
            key if key == each.default_key() => continue,
            Some(key) => Kept::bound(key.vks()),
            None => Kept::Unbound,
        };
        global.slots.insert(each.name().to_owned(), record(kept));
    }
    let trainers = hotkeys.trainers.iter().map(|(trainer, cheats)| {
        let slots = cheats.iter().flat_map(|(cheat, slots)| {
            slots.iter().filter_map(move |(&slot, vks)| {
                let kept = match vks {
                    Some(vks) => Kept::bound(Chord::from_vks(vks)?.vks()),
                    None => Kept::Unbound,
                };
                Some((slot_key(cheat, slot), record(kept)))
            })
        });
        (trainer.clone(), Layer { slots: slots.collect(), ..Layer::default() })
    });
    let trainers = trainers.collect();
    Some(Saved { enabled: hotkeys.enabled.unwrap_or(true), game_only: hotkeys.game_only, global, trainers, trainers_since: 0 })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::storage::temp_paths;

    fn overlay(json: &str) -> Overlay {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_fresh_overlay_file_gives_each_its_default() {
        let saved = overlay("{}");
        assert_eq!(Global::ALL.map(|each| saved.key(each)), Global::ALL.map(Global::default_key));
    }

    #[test]
    fn a_pin_here_key_of_0_7_stays_with_the_shot_and_an_empty_one_is_none() {
        let saved = overlay(r#"{"pin_here":[162,160,75],"zoom_in":[]}"#);
        assert_eq!(saved.key(Global::PinShot).map(Key::chord), Chord::from_vks(&[162, 160, 75]));
        assert_eq!(saved.key(Global::PinHere), Global::PinHere.default_key());
        assert_eq!(saved.key(Global::ZoomIn), None);
    }

    #[test]
    fn a_default_the_user_held_elsewhere_stays_off() {
        // Ctrl, Shift and "=": the zoom-in default, saved as the minimap's key.
        let held = overlay(r#"{"minimap":[162,160,187]}"#);
        assert_eq!(held.key(Global::Minimap), Global::ZoomIn.default_key());
        assert_eq!(held.key(Global::ZoomIn), None);
        assert_eq!(held.key(Global::ZoomOut), Global::ZoomOut.default_key());
        assert_eq!(overlay(r#"{"hotkey":[162,160,189]}"#).key(Global::ZoomOut), None);
    }

    #[test]
    fn both_files_come_over_as_they_fired_and_stay_as_they_are() {
        let paths = temp_paths();
        assert!(take_over(&paths).is_none());
        let hotkeys = r#"{"version":2,"enabled":false,"game_only":true,"trainers":{"s:g":{"a":{"0":null,"1":[17,113]}}}}"#;
        fs::write(paths.hotkeys(), hotkeys).unwrap();
        fs::write(paths.overlay(), r#"{"version":2,"hotkey":[162,164,79],"minimap":[]}"#).unwrap();
        let saved = take_over(&paths).unwrap();
        assert!(!saved.enabled && saved.game_only);
        let layer = &saved.trainers[&Ref::parse("s:g").unwrap()];
        assert_eq!(layer.kept("a/0", 0), Some(&Kept::Unbound));
        assert_eq!(layer.chord("a/1", 0, None), Chord::from_vks(&[17, 113]));
        assert_eq!(saved.global.key(Global::Overlay).map(Key::chord), Chord::from_vks(&[162, 164, 79]));
        assert_eq!(saved.global.kept("minimap", 0), Some(&Kept::Unbound));
        assert_eq!(saved.global.kept("zoom-in", 0), None, "a default stays the base's");
        assert_eq!(fs::read_to_string(paths.hotkeys()).unwrap(), hotkeys, "never written");
    }
}
