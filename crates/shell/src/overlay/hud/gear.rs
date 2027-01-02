//! The cog at the HUD's bottom right: the overlay's own hotkey, bound without leaving the game (the OVERLAY tab has it
//! too). A dock's settings are in its own header.

use gpui_kit::{App, Entity, IntoElement, base::Align, prelude::*, px};
use tweak_ui::widgets::{Side, popover};

use client::bindings::Global;

use crate::{
    hotkeys::{GlobalCap, Hotkeys},
    overlay::{
        docks::{TWEAKS_WIDTH, bar_button, bar_slot, key_row, list},
        layout::EDGE,
    },
    ui::{assets::Icon, key, text::t},
};

pub(super) struct Gear(Entity<GlobalCap>);

impl Gear {
    pub fn new(hotkeys: &Entity<Hotkeys>, cx: &mut App) -> Self {
        Self(GlobalCap::make(Global::Overlay, true, hotkeys, cx))
    }

    pub fn view(&self, cx: &App) -> impl IntoElement {
        let name = t(cx, key::OVERLAY_SETTINGS);
        let cap = self.0.clone();
        let menu = popover(name.clone(), bar_button("hud-gear", name, Icon::Settings, cx), move |_, _, cx| {
            list(t(cx, key::OVERLAY_SETTINGS), vec![key_row(&cap, cx)], cx)
        })
        .side(Side::Top)
        .align(Align::End)
        .width(TWEAKS_WIDTH);
        // Occluding, so a dock under it does not take its press.
        bar_slot(false, cx).occlude().absolute().right(px(EDGE)).bottom(px(EDGE)).child(menu)
    }
}
