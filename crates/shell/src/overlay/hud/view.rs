//! How the HUD is drawn: the bar, the docks with the slices' views in them, the settings' cog.

use client::library::Game;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, IntoElement, Render, StyleRefinement, Window,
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
    map::{PINS_WIDTH, unmapped},
    overlay::{
        docks::{self, Docked, Spec},
        layout::{EDGE, GAP, KEYS, MAP, MAP_DOCK, MINIMAP, MODS, NEARBY, SESSION, TOASTS, TOP, TRACKING, plugin_dock},
        warning::chip,
    },
    plugins::part::Part,
    run::{run_button, session_panel},
    trainer::title,
    ui::{assets::Icon, floating, key, text::t},
};

impl Render for Hud {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let game = self.library.read(cx).opened().cloned();
        let game = game.as_deref();
        let (mapped, minimapped) = (self.maps.read(cx).mapped(), self.minimapped(cx));
        let hold = |spec: &Spec, cx: &App| {
            if self.peeking {
                return None;
            }
            let content = self.content(spec, game, mapped, minimapped, cx)?;
            Some(Docked { content, tweaks: self.tweaks.iter().find(|(id, _)| spec.id == **id).map(|(_, tweaks)| tweaks.clone()) })
        };
        let frames = docks::frame(&self.docks, hold, window, cx);
        let tk = tokens(cx);
        div()
            .id("hud")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::leave_overlay))
            .on_action(cx.listener(Self::find_mod))
            .relative()
            .size_full()
            .when(!self.peeking, |hud| hud.bg(Hsla { a: 0.4, ..tk.stage.base }).child(self.bar(game, minimapped, cx)))
            .children(frames)
            .map(|hud| match self.peeking {
                true => hud.child(self.pins(cx)),
                false => hud.child(self.gear.view(cx)),
            })
            .child(docks::input(&self.docks))
    }
}

impl Hud {
    /// The plugins' docks in the toolbar's order, given as they change, all at once.
    pub fn set_contributions(&mut self, docks: Vec<Part>, cx: &mut Context<Self>) {
        let docks = docks.into_iter().map(|part| (plugin_dock(part.id.clone(), part.title.clone(), part.credit.clone()), part)).collect();
        // Only the HUD draws them: `Docks` tells the panes over the game nothing.
        self.docks.update(cx, |all, cx| all.set_extras(docks, cx));
        cx.notify();
    }

    /// A plugin's dock, by its qualified id.
    pub fn show_dock(&mut self, id: &str, cx: &mut Context<Self>) {
        self.docks.update(cx, |docks, cx| docks.show(id, cx));
    }

    /// What the dock `spec` has to hold now, if anything.
    fn content(&self, spec: &Spec, game: Option<&Game>, mapped: bool, minimapped: bool, cx: &App) -> Option<AnyElement> {
        let tk = tokens(cx);
        let full = || StyleRefinement::default().size_full();
        Some(match (spec.id.as_str(), game) {
            // Each on its own: a pan of the map or a step of the player redraws one dock, the others replay.
            (MODS, Some(_)) => self.mods.clone().cached(full()).into_any_element(),
            (MODS, None) => div().p(tk.u(4.)).child(vacant(self.library.read(cx), cx)).into_any_element(),
            (MAP, Some(_)) if mapped => self.map.clone().cached(full()).into_any_element(),
            (MAP, Some(_)) => unmapped(&self.maps, |_, _| {}, cx).size_full().into_any_element(),
            (MINIMAP, Some(_)) if minimapped && self.maps.read(cx).live_map().read(cx).ready(cx) => {
                self.minimap.clone().cached(full()).into_any_element()
            }
            (MINIMAP, Some(_)) if minimapped => minimap::no_live_map(cx).into_any_element(),
            (NEARBY, Some(_)) if minimapped => self.nearby.clone().into_any_element(),
            (TRACKING, Some(_)) if minimapped => self.track.clone().into_any_element(),
            // While its settings are open: else it would only lie over the map.
            (KEYS, _) if mapped && self.docks.read(cx).is_shown(&MAP_DOCK) && self.map.read(cx).shows_pins() => {
                self.keys.clone().into_any_element()
            }
            (SESSION, Some(game)) if game.installed() => div().p(tk.u(4.)).child(self.session(game, cx)).into_any_element(),
            (TOASTS, _) => {
                let (choices, left) = (self.settings.read(cx).prefs().toasts, self.docks.read(cx).on_left(spec));
                toasts::sample(choices, left, self.layer.read(cx), cx).into_any_element()
            }
            _ => return self.docks.read(cx).extra(spec, cx),
        })
    }

    /// The map's settings of its pins, while these are seen in the game.
    fn pins(&self, cx: &App) -> Div {
        let panel = floating(cx).occlude().absolute().top(px(EDGE)).bottom(px(EDGE)).right(px(EDGE)).w(px(PINS_WIDTH)).overflow_hidden();
        panel.child(self.map.read(cx).pins().clone())
    }

    /// The bar over the docks: the game's title (with the fullscreen warning's chip), the docks' toggles and CLOSE, the
    /// run's button.
    fn bar(&self, game: Option<&Game>, minimapped: bool, cx: &App) -> Div {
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
        let [ours, plugins] = docks::toggles(&self.docks, cx, |spec| match spec.id.as_str() {
            MINIMAP | NEARBY | TRACKING => minimapped,
            _ => true,
        });

        let toolbar = toolbar("hud-toolbar", t(cx, key::PAGE_OVERLAY), cx)
            .children(ours)
            .when(!plugins.is_empty(), |bar| bar.child(separator(cx)).children(plugins))
            .child(separator(cx))
            .child(close.flex_none());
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
            .child(toolbar)
            .child(
                h_flex()
                    .flex_1()
                    .justify_end()
                    .when_some(game, |right, game| right.child(run_button(&self.runs, &self.ask, game, true, cx))),
            )
    }

    fn session(&self, game: &Game, cx: &App) -> Div {
        session_panel(self.runs.read(cx), self.trainers.read(cx), game, hotkeys_scope(&self.hotkeys, &game.id, cx), cx)
    }
}
