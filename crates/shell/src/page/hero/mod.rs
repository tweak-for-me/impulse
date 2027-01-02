//! The open game's hero: its art and title (`banner`), and the bar of the run's button and the game's actions, which
//! stays over the pane while the page scrolls (`pinned`).

mod banner;
mod menu;

use std::{path::Path, sync::Arc};

use client::library::{Game, GameId};
use gpui_kit::{
    App, Context, Div, Entity, Hsla, IntoElement, Render, ScrollHandle, SharedString, Stateful, Window, component::h_flex, div, prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Edge, Press, Size, Variant, WithTip, bar, icon, pressable_on_media, tabs, text},
};

use super::owners::Owners;
use crate::{
    hotkeys::Hotkeys,
    library::{GamePicker, Library, LibraryEvent},
    overlay::{Layer, overlay_hotkey},
    run::{Ask, RunEvent, Runs, run_button},
    settings::{Settings, Switch},
    trainer::Trainers,
    ui::{
        assets::Icon,
        key, redraw_on,
        text::{t, text as said, tf},
    },
};
use banner::backdrop;
pub use banner::banner;

/// The bar's room above and below its controls, in units: the pinned strip's height counts it.
const BAR_PAD: f32 = 4.;

/// The bar over the banner: the run's button and the game's actions.
pub struct Hero {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    ask: Entity<Ask>,
    layer: Entity<Layer>,
    picker: Entity<GamePicker>,
    settings: Entity<Settings>,
    hotkeys: Entity<Hotkeys>,
    extra: super::extensions::GameMenu,
    /// The `⋯` menu is open.
    menu: bool,
    /// The bar's sideways scroll, once it is wider than the pane.
    scroll: ScrollHandle,
}

impl Hero {
    pub(super) fn new(owners: &Owners, extra: super::extensions::GameMenu, cx: &mut Context<Self>) -> Self {
        let Owners { library, trainers, runs, ask, layer, picker, settings, hotkeys, .. } = owners;
        redraw_on(&[library, trainers, runs, layer], cx);
        // A menu is the open game's: another game (the panel may open one) closes it.
        cx.subscribe(library, |hero, _, event: &LibraryEvent, cx| {
            if matches!(event, LibraryEvent::Opened) {
                hero.close(cx);
            }
        })
        .detach();
        cx.subscribe(runs, |hero, _, event: &RunEvent, cx| {
            if !hero.menu || !matches!(event, RunEvent::Ended | RunEvent::Failed) {
                return;
            }
            if hero.library.read(cx).opened().is_some_and(|game| game.location().is_some()) {
                hero.load_branches(false, cx);
            }
        })
        .detach();
        Self {
            library: library.clone(),
            trainers: trainers.clone(),
            runs: runs.clone(),
            ask: ask.clone(),
            layer: layer.clone(),
            picker: picker.clone(),
            settings: settings.clone(),
            hotkeys: hotkeys.clone(),
            extra,
            menu: false,
            scroll: ScrollHandle::new(),
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.menu = false;
        cx.notify();
    }

    /// The art lies behind the actions: an outline needs the page under it.
    fn covered(&self, game: &Game, cx: &App) -> bool {
        game.hero.is_some() && (backdrop(cx) || self.settings.read(cx).prefs().is_on(Switch::Banner))
    }

    /// A catalog game has ADD GAME and the star only: no run, folder or source.
    fn actions(&self, game: &Arc<Game>, cx: &Context<Self>) -> Div {
        let (covered, ink) = (self.covered(game, cx), tokens(cx).color.text_3);
        let star = self.star(&game.id, covered, cx);
        let bar = h_flex().relative().justify_end().gap(tokens(cx).u(2.));
        let Some(location) = game.location().map(Path::to_owned) else {
            return bar.child(self.add_game(game, cx)).child(star);
        };
        // Over the running game; the mode and the hotkey are in Settings.
        let overlay = self.runs.read(cx).live_game() == Some(&game.id) && !self.layer.read(cx).off(cx);
        let folder = action_icon("folder", t(cx, key::PAGE_FOLDER), Icon::Folder, 15., ink, covered, cx)
            .on_press(move |_, _, cx| cx.open_with_system(&location))
            .tipped();
        let launcher = game.page.clone().map(|(launcher, uri)| {
            let label = tf(cx, key::PAGE_LAUNCHER, &[("launcher", Arg::Str(launcher))]);
            action_icon("launcher", label, Icon::External, 15., ink, covered, cx).on_press(move |_, _, cx| cx.open_url(&uri)).tipped()
        });
        bar.child(run_button(&self.runs, &self.ask, game, covered, cx))
            .children(overlay.then(|| self.overlay_button(covered, cx)))
            .child(star)
            .child(folder)
            .children(launcher)
            .child(self.more(covered, cx))
    }

    fn star(&self, id: &GameId, covered: bool, cx: &Context<Self>) -> impl IntoElement + use<> {
        let color = &tokens(cx).color;
        let (label, glyph, ink) = if self.trainers.read(cx).game_profile(id).favorite {
            (key::PAGE_UNSTAR, Icon::StarFill, color.accent.ink)
        } else {
            (key::PAGE_STAR, Icon::Star, color.text_3)
        };
        let id = id.clone();
        action_icon("favorite", t(cx, label), glyph, 16., ink, covered, cx)
            .on_press(cx.listener(move |hero, _, _, cx| {
                hero.trainers.update(cx, |trainers, cx| trainers.toggle_favorite(&id, cx));
            }))
            .tipped()
    }

    fn overlay_button(&self, covered: bool, cx: &App) -> impl IntoElement + use<> {
        let color = &tokens(cx).color;
        let (layer, label) = (self.layer.clone(), t(cx, key::PAGE_OVERLAY));
        pressable_on_media(covered, "overlay", label.clone(), Variant::Outline, Role::Neutral, Size::Lg, cx)
            .on_press(move |_, _, cx| layer.read(cx).toggle())
            .child(icon(Icon::Layers.path(), 14., color.text_1))
            .child(label)
            .child(text(Text::Label, overlay_hotkey(self.layer.read(cx)), cx).text_color(color.text_4))
    }

    /// Each engine keeps its live dot when another tab is selected.
    fn tabs(&self, game: &Game, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let tk = tokens(cx);
        let (on, current) = self.library.read(cx).engines(cx).choices(game)?;
        let runs = self.runs.read(cx);
        let (library, id, ids) = (self.library.clone(), game.id.clone(), on.iter().map(|engine| engine.id.clone()).collect::<Vec<_>>());
        let pick = move |at: usize, _: &mut Window, cx: &mut App| {
            if let Some(engine) = ids.get(at)
                && library.read(cx).open_id() == Some(&id)
                && library.read(cx).engines(cx).enabled().any(|on| on.id == *engine)
            {
                library.update(cx, |library, cx| library.activate(&id, engine, cx));
            }
        };
        let mut strip = tabs("engines", t(cx, key::PAGE_ENGINES), on.iter().map(|engine| said(cx, &engine.name)), current, pick)
            .boxed()
            .on_media(self.covered(game, cx))
            .flex_none();
        for (at, engine) in on.iter().enumerate() {
            let mods = game.offer_for(&engine.id).map(|offer| offer.cheats);
            let (badge, description) = match mods {
                Some(count) => (count.to_string().into(), tf(cx, key::PAGE_TAB_MODS, &[("count", Arg::Num(count.into()))])),
                None => (t(cx, key::PAGE_TAB_NONE), t(cx, key::PAGE_TAB_NONE)),
            };
            strip = strip.badge(at, description, text(Text::Tag, badge, cx).text_color(tk.color.text_3));
            if runs.live_on(&game.id, &engine.id) {
                strip = strip.live(at);
            }
        }
        Some(strip)
    }
}

impl Render for Hero {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(game) = self.library.read(cx).opened().cloned() else { return div().id("hero") };
        let tk = tokens(cx);
        let actions = self.actions(&game, cx).flex_none().ml_auto();
        let scroll = self.scroll.clone();
        h_flex()
            .id("hero")
            .px(tk.u(6.))
            .py(tk.u(BAR_PAD))
            .items_center()
            .gap(tk.u(4.))
            .overflow_x_scroll()
            .track_scroll(&self.scroll)
            // Wider than the pane, the wheel moves the bar alone: its own scroll runs before this stops the page's.
            .on_scroll(move |_, _, cx| {
                if scroll.max_offset().x > px(0.) {
                    cx.stop_propagation();
                }
            })
            .children(self.tabs(&game, cx))
            .child(actions)
    }
}

/// The banner has gone from under the hero's bar, by the last layout of the pane `scroll` scrolls (`banner` is its first
/// child).
pub fn alone(scroll: &ScrollHandle, cx: &App) -> bool {
    let tk = tokens(cx);
    let strip = tk.u(BAR_PAD) * 2. + px(tk.character.controls[Size::Lg as usize].height);
    scroll.bounds_for_item(0).is_some_and(|banner| banner.size.height + scroll.offset().y < strip)
}

/// `hero`'s bar over the pane, where the banner leaves it room; once the banner has gone from under it (`alone`), a strip
/// of its own that the pane scrolls beneath.
pub fn pinned(hero: &Entity<Hero>, alone: bool, cx: &App) -> Div {
    let face = if alone { bar(Edge::Bottom, cx).block_mouse_except_scroll() } else { div() };
    face.absolute().top_0().left_0().right_0().child(hero.clone())
}

fn action_icon(id: &'static str, name: SharedString, glyph: Icon, size: f32, color: Hsla, covered: bool, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let side = tk.character.controls[Size::Lg as usize].height;
    pressable_on_media(covered, id, name, Variant::Outline, Role::Neutral, Size::Lg, cx).w(px(side)).px_0().child(icon(
        glyph.path(),
        size,
        color,
    ))
}
