use client::bindings::Global;
use i18n::Key;

use crate::{
    settings::Setting,
    ui::{assets::Icon, key},
};

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub global: Global,
    pub group: Key,
    caption: Key,
    hint: Key,
}

const fn row(global: Global, group: Key, caption: Key, hint: Key) -> Row {
    Row { global, group, caption, hint }
}

/// Display order doesn't change which binding fires first on a clash.
pub(super) const ROWS: [Row; Global::ALL.len()] = {
    use key::{
        HOTKEYS_GROUP_PINS as PINS, OVERLAY_DOCK_MINIMAP as MINIMAP, OVERLAY_DOCK_NEARBY as NEARBY, WORLD_EDITING as EDIT,
        WORLD_FOCUS as FOCUS,
    };
    [
        row(Global::Overlay, key::SETTINGS_OVERLAY, key::OVERLAY_HOTKEY, key::OVERLAY_HOTKEY_HINT),
        row(Global::Minimap, MINIMAP, key::OVERLAY_MINIMAP_HOTKEY, key::OVERLAY_MINIMAP_HOTKEY_HINT),
        row(Global::ZoomIn, MINIMAP, key::OVERLAY_ZOOM_IN_HOTKEY, key::OVERLAY_ZOOM_IN_HOTKEY_HINT),
        row(Global::ZoomOut, MINIMAP, key::OVERLAY_ZOOM_OUT_HOTKEY, key::OVERLAY_ZOOM_OUT_HOTKEY_HINT),
        row(Global::MarkNearby, NEARBY, key::OVERLAY_MARK_NEARBY_HOTKEY, key::OVERLAY_MARK_NEARBY_HOTKEY_HINT),
        row(Global::ShowNearby, NEARBY, key::OVERLAY_SHOW_NEARBY_HOTKEY, key::OVERLAY_SHOW_NEARBY_HOTKEY_HINT),
        row(Global::TeleportNearby, NEARBY, key::OVERLAY_TELEPORT_NEARBY_HOTKEY, key::OVERLAY_TELEPORT_NEARBY_HOTKEY_HINT),
        row(Global::TeleportBack, NEARBY, key::OVERLAY_TELEPORT_BACK_HOTKEY, key::OVERLAY_TELEPORT_BACK_HOTKEY_HINT),
        row(Global::TrackNext, key::OVERLAY_DOCK_TRACKING, key::OVERLAY_TRACK_NEXT_HOTKEY, key::OVERLAY_TRACK_NEXT_HOTKEY_HINT),
        row(Global::Pins, PINS, key::WORLD_SHOW, key::WORLD_SHOW_HELP),
        row(Global::PinHere, PINS, key::MAP_PIN_HERE, key::HOTKEYS_PIN_HERE_HINT),
        row(Global::PinShot, PINS, key::MAP_PIN_SHOT, key::HOTKEYS_PIN_SHOT_HINT),
        row(Global::PinThere, PINS, key::MAP_PIN_THERE, key::HOTKEYS_PIN_THERE_HINT),
        row(Global::PinPut, PINS, key::MAP_PIN_PUT, key::HOTKEYS_PIN_PUT_HINT),
        row(Global::PinFound, FOCUS, key::WORLD_FOUND, key::WORLD_FOUND_HELP),
        row(Global::PinTrack, FOCUS, key::WORLD_TRACK, key::WORLD_TRACK_HELP),
        row(Global::PinTravel, FOCUS, key::MAP_TELEPORT, key::WORLD_TRAVEL_HELP),
        row(Global::PinEdit, FOCUS, key::WORLD_EDIT, key::WORLD_EDIT_HELP),
        row(Global::PinShow, FOCUS, key::MAP_SHOW_ON_MAP, key::WORLD_ON_MAP_HELP),
        row(Global::PinWheel, FOCUS, key::WORLD_WHEEL, key::WORLD_WHEEL_HELP),
        row(Global::PinLeft, EDIT, key::WORLD_LEFT, key::WORLD_SIDE_HELP),
        row(Global::PinRight, EDIT, key::WORLD_RIGHT, key::WORLD_SIDE_HELP),
        row(Global::PinUp, EDIT, key::WORLD_UP, key::WORLD_HEIGHT_HELP),
        row(Global::PinDown, EDIT, key::WORLD_DOWN, key::WORLD_HEIGHT_HELP),
        row(Global::PinFar, EDIT, key::WORLD_FAR, key::WORLD_DEPTH_HELP),
        row(Global::PinNear, EDIT, key::WORLD_NEAR, key::WORLD_DEPTH_HELP),
        row(Global::PinFast, EDIT, key::WORLD_FAST, key::WORLD_FAST_HELP),
        row(Global::PinSave, EDIT, key::WORLD_SAVE, key::WORLD_SAVE_HELP),
        row(Global::PinCancel, EDIT, key::CANCEL, key::WORLD_CANCEL_HELP),
        row(Global::PinDelete, EDIT, key::MAP_DELETE, key::WORLD_DELETE_HELP),
    ]
};

const INDEX: [usize; ROWS.len()] = {
    let mut index = [usize::MAX; ROWS.len()];
    let mut i = 0;
    while i < ROWS.len() {
        let action = ROWS[i].global as usize;
        assert!(index[action] == usize::MAX, "only one descriptor per action");
        index[action] = i;
        i += 1;
    }
    index
};

pub fn caption(global: Global) -> Key {
    ROWS[INDEX[global as usize]].caption
}

pub fn hint(global: Global) -> Key {
    ROWS[INDEX[global as usize]].hint
}

pub fn setting(global: Global) -> Setting {
    Setting::new(caption(global), hint(global))
}

/// The short name and glyph of a `Global::FOCUS` action.
pub fn pin_action(global: Global) -> (Key, Icon) {
    match global {
        Global::PinFound => (key::MAP_FOUND, Icon::Check),
        Global::PinTrack => (caption(global), Icon::Navigation),
        Global::PinTravel => (caption(global), Icon::Zap),
        Global::PinEdit => (caption(global), Icon::Move),
        Global::PinShow => (key::MAP_ON_MAP, Icon::Map),
        _ => unreachable!("not a pin action"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_native_row_has_its_index_and_original_section() {
        assert_eq!(INDEX.map(|i| ROWS[i].global), Global::ALL);
        let groups = ROWS.chunk_by(|a, b| a.group == b.group).map(|group| (group[0].group, group.len()));
        assert_eq!(
            groups.collect::<Vec<_>>(),
            [
                (key::SETTINGS_OVERLAY, 1),
                (key::OVERLAY_DOCK_MINIMAP, 3),
                (key::OVERLAY_DOCK_NEARBY, 4),
                (key::OVERLAY_DOCK_TRACKING, 1),
                (key::HOTKEYS_GROUP_PINS, 5),
                (key::WORLD_FOCUS, 6),
                (key::WORLD_EDITING, 10),
            ]
        );
    }
}
