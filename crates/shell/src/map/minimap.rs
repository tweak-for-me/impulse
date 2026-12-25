//! The live map, small: in the HUD over the game and in the overlay's dock.

use gpui_kit::{App, Context, Entity, IntoElement, Render, Window, prelude::*};

use super::{LiveMap, stage::Stage};

/// Follows the player. Each window keeps its own tiles and images.
pub struct Minimap {
    stage: Entity<Stage>,
}

impl Minimap {
    pub fn new(live: Entity<LiveMap>, cx: &mut Context<Self>) -> Self {
        Self { stage: cx.new(|cx| Stage::mini(live, cx)) }
    }

    /// Lets go of its tiles and images; `window` is the one it was drawn in.
    pub fn hide(&self, window: &mut Window, cx: &mut App) {
        self.stage.update(cx, |stage, _| stage.hide(window));
    }
}

impl Render for Minimap {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.stage.clone()
    }
}
