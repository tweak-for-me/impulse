//! The Settings `OVERLAY` tab: the mode, the overlay's and the minimap's hotkeys, the exclusive question.

use std::iter;

use client::{bindings::Global, profile::OverlayMode};
use gpui_kit::{App, Context, Div, Entity, IntoElement, Render, Window, div, prelude::*};
use i18n::Arg;
use tweak_ui::{
    Role,
    widgets::{Press, Size, Variant, button, segmented, switch},
};

use super::{Dll, modes};
use crate::{
    hotkeys::{GlobalCap, Hotkeys, setting as global_setting},
    settings::{Setting, Settings, row, setting},
    ui::{
        key, redraw_on,
        text::{failed, t, tf},
    },
};

/// The tab's hotkey rows: the overlay's own, then the minimap's and Nearby's. PIN HERE's are the map's. The HUD's docks
/// have theirs in their own settings, and the HOTKEYS tab all of them.
const ROWS: [Global; 9] = [
    Global::Overlay,
    Global::Minimap,
    Global::ZoomIn,
    Global::ZoomOut,
    Global::MarkNearby,
    Global::ShowNearby,
    Global::TeleportNearby,
    Global::TeleportBack,
    Global::TrackNext,
];

const MODE: Setting = Setting::new(key::OVERLAY_MODE, key::OVERLAY_MODE_HINT);

pub struct OverlaySettings {
    settings: Entity<Settings>,
    dll: Entity<Dll>,
    caps: [Entity<GlobalCap>; ROWS.len()],
}

impl OverlaySettings {
    pub fn new(hotkeys: Entity<Hotkeys>, settings: Entity<Settings>, dll: Entity<Dll>, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&settings, &dll], cx);
        let caps = ROWS.map(|global| GlobalCap::make(global, false, &hotkeys, cx));
        Self { settings, dll, caps }
    }

    /// Its settings for the search, in the order drawn; the exclusive question is not on Wine.
    pub fn listed() -> Vec<Setting> {
        iter::once(MODE).chain(ROWS.map(global_setting)).collect()
    }

    /// Which release of the in-game overlay is here, and its download while there is none.
    fn dll(&self, cx: &App) -> Div {
        let dll = self.dll.read(cx);
        let about = match (dll.release(), dll.failure()) {
            (Some(release), _) => tf(cx, key::UPDATE_STATE_IDLE, &[("version", Arg::Str(release))]),
            _ if dll.is_fetching() => t(cx, key::OVERLAY_DLL_DOWNLOADING),
            (None, Some(failure)) => failed(cx, key::OVERLAY_DLL_FAILED, failure),
            (None, None) => t(cx, key::OVERLAY_DLL_MISSING),
        };
        let missing = dll.release().is_none() && !dll.is_fetching();
        row(t(cx, key::OVERLAY_DLL), about, cx).when(missing, |row| {
            let dll = self.dll.clone();
            row.child(
                button("overlay-dll-get", t(cx, key::SETUP_DOWNLOAD), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, _, cx| dll.update(cx, |dll, cx| dll.fetch(cx))),
            )
        })
    }
}

impl Render for OverlaySettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let prefs = self.settings.read(cx).prefs();
        // On until DON'T SHOW AGAIN was pressed in the question itself.
        let (asked, current) = (!prefs.skip_exclusive_warning, prefs.overlay().here());
        let keys = ROWS.into_iter().zip(&self.caps).map(|(global, cap)| setting(&global_setting(global), cx).child(cap.clone()));
        let (captions, choices): (Vec<_>, Vec<OverlayMode>) = modes().map(|(caption, mode)| (t(cx, caption), mode)).unzip();
        let at = choices.iter().position(|mode| *mode == current).unwrap_or_default();
        let settings = self.settings.clone();
        let mode = segmented("overlay-mode", t(cx, key::OVERLAY_MODE), captions, at, move |at, _, cx| {
            settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.set_overlay(choices[at]), cx));
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .child(setting(&MODE, cx).child(mode.size(Size::Md)))
            .when(current == OverlayMode::InGame, |tab| tab.child(self.dll(cx)))
            .children(keys)
            // Under Wine no window goes over the game: no fullscreen to warn of.
            .when(!client::wine(), |tab| {
                tab.child(row(t(cx, key::OVERLAY_EXCLUSIVE_TITLE), t(cx, key::OVERLAY_EXCLUSIVE_ASK_HINT), cx).border_b_0().child(
                    switch("exclusive-ask", t(cx, key::OVERLAY_EXCLUSIVE_TITLE), asked, cx).on_press(cx.listener(move |view, _, _, cx| {
                        view.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.skip_exclusive_warning = asked, cx));
                    })),
                ))
            })
    }
}
