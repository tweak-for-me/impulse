//! The TOASTS dock: where the notes over the game slide in, shown by a sample of those on; its settings say which show
//! and how long.

use client::{bindings::Global, map::state::Tally};
use gpui_kit::{App, Div, Entity, prelude::*};
use i18n::Arg;
use tweak_ui::widgets::{Side, edge_stack};

use crate::{
    hotkeys::key_text,
    map::Went,
    overlay::{
        Layer,
        cards::notes::{self, Kind},
        docks::{Tweaks, pref, stops_row, switch_row},
    },
    settings::{SHOW_FOR, Settings, ToastChoices},
    ui::{
        key,
        text::{t, tf},
    },
};

// The area holds three: the first of those on, and the last, a mod's small pill.
const SAMPLES: usize = 3;

pub(super) fn tweaks(settings: &Entity<Settings>) -> Tweaks {
    let settings = settings.clone();
    Tweaks::new(move |cx| {
        let now = settings.read(cx).prefs().toasts;
        let seconds = tf(cx, key::OVERLAY_NEARBY_SECONDS, &[("n", Arg::Num(f64::from(now.seconds)))]);
        let mut rows: Vec<_> = Kind::ALL
            .map(|kind| {
                let set = pref(&settings, move |prefs, on| kind.set(&mut prefs.toasts, on));
                switch_row(kind.id(), kind.title(), kind.on(now), set, cx)
            })
            .into();
        let set = pref(&settings, |prefs, seconds| prefs.toasts.seconds = seconds);
        rows.push(stops_row("toasts-show-for", key::OVERLAY_TOASTS_SHOW_FOR, &SHOW_FOR, now.seconds, seconds, set, cx));
        rows
    })
}

/// The kinds on, as they show, on the side they come from, with the layer's keys.
pub(super) fn sample(choices: ToastChoices, left: bool, layer: &Layer, cx: &App) -> Div {
    let (name, group) = (t(cx, key::OVERLAY_NEARBY_SAMPLE_NAME), t(cx, key::OVERLAY_NEARBY_SAMPLE_GROUP));
    let back = layer.key(Global::TeleportBack).map(|key| key_text(Some(key)));
    let mut kinds: Vec<_> = Kind::ALL.into_iter().filter(|kind| kind.on(choices)).collect();
    if let Some(last) = kinds.len().checked_sub(1) {
        kinds.drain((SAMPLES - 1).min(last)..last);
    }
    let toasts: Vec<_> = kinds
        .into_iter()
        .map(|kind| match kind {
            Kind::Ready => notes::ready(key_text(Some(layer.hotkey())), cx),
            Kind::Mods => notes::switched(t(cx, key::OVERLAY_TOASTS_SAMPLE_MOD), true, cx),
            Kind::Teleported => notes::teleported(&Went::Pin(name.clone()), back.clone(), cx),
            Kind::Found => notes::found(name.clone(), Some(group.clone()), Some(Tally { found: 12, total: 40 }), cx),
            Kind::Pinned => notes::pinned(t(cx, key::OVERLAY_TOASTS_SAMPLE_MAP), None, cx),
        })
        .collect();
    edge_stack(&toasts, if left { Side::Left } else { Side::Right }, cx).w_full()
}
