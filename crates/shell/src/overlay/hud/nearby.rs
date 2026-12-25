//! The Nearby dock's settings: what its toast shows, how long it stays, how near a pin must be, and its keys.

use client::{
    bindings::Global,
    map::nearby::{HIDE_AFTER, RADII},
};
use gpui_kit::{App, Entity};
use i18n::Arg;

use crate::{
    hotkeys::{GlobalCap, Hotkeys},
    overlay::docks::{Tweaks, key_row, pref, stops_row, switch_row},
    settings::Settings,
    ui::{
        key,
        text::{t, tf},
    },
};

pub(super) fn tweaks(hotkeys: &Entity<Hotkeys>, settings: &Entity<Settings>, cx: &mut App) -> Tweaks {
    let caps = [Global::MarkNearby, Global::ShowNearby, Global::TeleportNearby, Global::TeleportBack]
        .map(|global| GlobalCap::make(global, true, hotkeys, cx));
    let settings = settings.clone();
    Tweaks::new(move |cx| {
        let now = settings.read(cx).prefs().nearby;
        let hide = match now.hide_after {
            0 => t(cx, key::OVERLAY_NEARBY_NEVER),
            seconds => tf(cx, key::OVERLAY_NEARBY_SECONDS, &[("n", Arg::Num(f64::from(seconds)))]),
        };
        let radius = tf(cx, key::OVERLAY_NEARBY_METRES, &[("n", Arg::Num(f64::from(now.radius)))]);
        let picture = pref(&settings, |prefs, on| prefs.nearby.picture = on);
        let note = pref(&settings, |prefs, on| prefs.nearby.description = on);
        let hotkey = pref(&settings, |prefs, on| prefs.nearby.hotkey = on);
        let rows = [
            switch_row("nearby-picture", key::OVERLAY_NEARBY_PICTURE, now.picture, picture, cx),
            switch_row("nearby-note", key::OVERLAY_NEARBY_DESCRIPTION, now.description, note, cx),
            switch_row("nearby-hotkey", key::OVERLAY_NEARBY_HOTKEY, now.hotkey, hotkey, cx),
            stops_row(
                "nearby-hide",
                key::OVERLAY_NEARBY_HIDE_AFTER,
                &HIDE_AFTER,
                now.hide_after,
                hide,
                pref(&settings, |prefs, after| prefs.nearby.hide_after = after),
                cx,
            ),
            stops_row(
                "nearby-radius",
                key::OVERLAY_NEARBY_RADIUS,
                &RADII,
                now.radius,
                radius,
                pref(&settings, |prefs, radius| prefs.nearby.radius = radius),
                cx,
            ),
        ];
        rows.into_iter().chain(caps.iter().map(|cap| key_row(cap, cx))).collect()
    })
}
