//! How the HUD is drawn: the bar, the docks with the slices' views in them, the settings' cog.

use client::library::Game;
use gpui_kit::{
    App, Context, Div, Hsla, IntoElement, Render, StyleRefinement, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Press, separator, toolbar},
};

use super::{CONTEXT, Hud, minimap, toasts};
use crate::{
    hotkeys::hotkeys_scope,
    library::vacant,
    overlay::{
        docks::{self, Docked},
        layout::{EDGE, GAP, MAP, MINIMAP, MODS, NEARBY, SESSION, TOASTS, TOP, TRACKING},
        warning::chip,
    },
    run::{run_button, session_panel},
    trainer::title,
    ui::{assets::Icon, key, text::t},
};

impl Render for Hud {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let game = self.library.read(cx).opened().cloned();
        let game = game.as_deref();
        let (mapped, minimapped) = (self.maps.read(cx).mapped(), self.minimapped(cx));
        let frames = docks::frame(&self.docks, self.contents(game, mapped, minimapped, cx), window, cx);
        div()
            .id("hud")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::leave_overlay))
            .on_action(cx.listener(Self::find_mod))
            .relative()
            .size_full()
            .bg(Hsla { a: 0.4, ..tk.stage.base })
            .child(self.bar(game, mapped, minimapped, cx))
            .children(frames)
            .child(self.gear.view(cx))
            .child(docks::input(&self.docks))
    }
}

impl Hud {
    /// The docks shown that have something to hold now, each with its settings.
    fn contents(&self, game: Option<&Game>, mapped: bool, minimapped: bool, cx: &App) -> Vec<Docked> {
        let tk = tokens(cx);
        let shown = self.docks.read(cx).shown();
        let full = || StyleRefinement::default().size_full();
        shown
            .into_iter()
            .filter_map(|spec| {
                let content = match (spec.id, game) {
                    // Each on its own: a pan of the map or a step of the player redraws one dock, the others replay.
                    (MODS, Some(_)) => self.mods.clone().cached(full()).into_any_element(),
                    (MODS, None) => div().p(tk.u(4.)).child(vacant(self.library.read(cx), cx)).into_any_element(),
                    (MAP, Some(_)) if mapped => self.map.clone().cached(full()).into_any_element(),
                    (MINIMAP, Some(_)) if minimapped && self.maps.read(cx).live_map().read(cx).ready(cx) => {
                        self.minimap.clone().cached(full()).into_any_element()
                    }
                    (MINIMAP, Some(_)) if minimapped => minimap::no_live_map(cx).into_any_element(),
                    (NEARBY, Some(_)) if minimapped => self.nearby.clone().into_any_element(),
                    (TRACKING, Some(_)) if minimapped => self.track.clone().into_any_element(),
                    (SESSION, Some(game)) if game.installed() => div().p(tk.u(4.)).child(self.session(game, cx)).into_any_element(),
                    (TOASTS, _) => {
                        let (choices, left) = (self.settings.read(cx).prefs().toasts, self.docks.read(cx).on_left(spec));
                        toasts::sample(choices, left, self.layer.read(cx), cx).into_any_element()
                    }
                    _ => return None,
                };
                let tweaks = self.tweaks.iter().find(|(id, _)| *id == spec.id).map(|(_, tweaks)| tweaks.clone());
                Some(Docked { spec, content, tweaks })
            })
            .collect()
    }

    /// The bar over the docks: the game's title (with the fullscreen warning's chip), the docks' toggles and CLOSE, the
    /// run's button.
    fn bar(&self, game: Option<&Game>, mapped: bool, minimapped: bool, cx: &App) -> Div {
        let tk = tokens(cx);
        let exclusive = self.layer.read(cx).exclusive();
        let layer = self.layer.clone();
        let close = docks::bar_slot(false, cx)
            .child(docks::bar_button("hud-close", t(cx, key::CLOSE), Icon::Close, cx).on_press(move |_, _, cx| layer.read(cx).leave()));
        let title = game.map(|game| {
            title(self.trainers.read(cx), game, Text::Headline, None, cx)
                .max_w_full()
                .px(tk.u(3.5))
                .py(tk.u(2.))
                .rounded(tk.radius(Radius::Base))
                .bg(tk.color.scrim)
                .border_1()
                .border_color(tk.color.stroke_1)
        });
        let toggles = docks::toggles(&self.docks, cx, |spec| match spec.id {
            MAP => mapped,
            MINIMAP | NEARBY | TRACKING => minimapped,
            _ => true,
        });
        h_flex()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(TOP - GAP))
            .px(px(EDGE))
            .gap(px(GAP))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .gap(tk.u(1.))
                    // With the warning the group is taller than the bar: from the top it still ends above the docks.
                    .when(exclusive, |left| left.self_start())
                    .children(title)
                    .when(exclusive, |left| left.child(chip(cx))),
            )
            .child(toolbar("hud-toolbar", t(cx, key::PAGE_OVERLAY), cx).children(toggles).child(separator(cx)).child(close))
            .child(
                h_flex()
                    .flex_1()
                    .justify_end()
                    .when_some(game, |right, game| right.child(run_button(&self.runs, &self.ask, game, true, cx))),
            )
    }

    fn session(&self, game: &Game, cx: &App) -> Div {
        session_panel(self.runs.read(cx), self.trainers.read(cx), game, false, hotkeys_scope(&self.hotkeys, &game.id, cx), cx)
    }
}
