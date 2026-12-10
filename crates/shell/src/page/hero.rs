//! The open game's hero: its art and title (`banner`), and the bar of the run's button and the game's actions, which
//! stays over the pane while the page scrolls (`pinned`).

use client::{
    library::{Game, GameId, Support},
    profile::OverlayMode,
};
use gpui_kit::{
    App, Context, Div, Entity, Hsla, IntoElement, ObjectFit, Render, ScrollHandle, SharedString, Stateful, Window, base::Align,
    component::h_flex, div, image_cache, img, linear_color_stop, linear_gradient, prelude::*, px, retain_all,
};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Dropdown, Edge, MenuEvent, Press, Size, Variant, WithTip, bar, icon, pressable, text, tip},
};

use crate::{
    library::{GamePicker, Library, pick_source, source_options, version_rows},
    overlay::{Layer, overlay_hotkey},
    run::{Ask, Runs, run_button},
    settings::Settings,
    trainer::{Trainers, title},
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};

/// The bar over the banner: the run's button and the game's actions.
pub struct Hero {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    ask: Entity<Ask>,
    layer: Entity<Layer>,
    picker: Entity<GamePicker>,
    settings: Entity<Settings>,
    /// The sources menu is open.
    menu: bool,
}

impl Hero {
    #[expect(clippy::too_many_arguments, reason = "the slices the hero draws")]
    pub fn new(
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        runs: Entity<Runs>,
        ask: Entity<Ask>,
        layer: Entity<Layer>,
        picker: Entity<GamePicker>,
        settings: Entity<Settings>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&library, |_, _, cx| cx.notify()).detach();
        cx.observe(&trainers, |_, _, cx| cx.notify()).detach();
        cx.observe(&runs, |_, _, cx| cx.notify()).detach();
        cx.observe(&layer, |_, _, cx| cx.notify()).detach();
        Self { library, trainers, runs, ask, layer, picker, settings, menu: false }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.menu = false;
        cx.notify();
    }

    /// ADD GAME: GET ON each store of the title, then the executable by hand, as the catalog record open.
    fn add_game(&self, game: &Game, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let get = game.stores.iter().map(|(store, _)| tf(cx, key::PAGE_GET_ON, &[("store", Arg::Str(store))]));
        let options: Vec<SharedString> = get.chain([t(cx, key::PAGE_ADD_MANUALLY)]).collect();
        let caption = t(cx, key::PAGE_ADD_GAME);
        let trigger = pressable("add-game", caption.clone(), Variant::Solid, Role::Accent, Size::Lg, cx)
            .child(icon(Icon::Plus.path(), 13., tk.color.accent.fg))
            .child(caption.clone());
        let hero = cx.weak_entity();
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            hero.update(cx, |hero, cx| {
                match event {
                    MenuEvent::Pick(at) => {
                        hero.menu = false;
                        if let Some(game) = hero.library.read(cx).opened().cloned() {
                            match game.stores.get(at) {
                                Some((_, link)) => cx.open_url(link),
                                None => hero.picker.update(cx, |picker, cx| picker.add_to(game.source.id.clone(), window, cx)),
                            }
                        }
                    }
                    MenuEvent::Open(open) => hero.menu = open,
                    MenuEvent::PickIn(..) => {}
                }
                cx.notify();
            })
            .ok();
        };
        Dropdown::new(move |_| trigger, caption, options, usize::MAX, on_event).align(Align::End).width(px(220.)).open(self.menu)
    }

    /// The art lies behind the actions: an outline needs the page under it.
    fn covered(&self, game: &Game, cx: &App) -> bool {
        game.hero.is_some() && !self.settings.read(cx).prefs().no_banner
    }

    /// A catalog game has ADD GAME and the star only: no run, folder or source.
    fn actions(&self, game: &Game, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let covered = self.covered(game, cx);
        let running = self.runs.read(cx).is_live(&game.id);
        let favorite = self.trainers.read(cx).game_profile(&game.id).favorite;
        let id = game.id.clone();
        let star_label = t(cx, if favorite { key::PAGE_UNSTAR } else { key::PAGE_STAR });
        let star = action_icon(
            "favorite",
            star_label.clone(),
            if favorite { Icon::StarFill } else { Icon::Star },
            16.,
            if favorite { tk.color.accent.ink } else { tk.color.text_3 },
            covered,
            cx,
        )
        .on_press(cx.listener(move |hero, _, _, cx| {
            hero.trainers.update(cx, |trainers, cx| trainers.toggle_favorite(&id, cx));
        }))
        .tip(tip(star_label));
        let bar = h_flex().relative().justify_end().gap(tk.u(2.));
        let Some(location) = game.install.as_ref().map(|install| install.location.clone()) else {
            return bar.child(self.add_game(game, cx)).child(star);
        };
        let layer = self.layer.clone();
        let overlay_label = t(cx, key::PAGE_OVERLAY);
        let folder_label = t(cx, key::PAGE_FOLDER);
        bar.child(run_button(&self.runs, &self.ask, game, covered, cx))
            // Over the running game; the mode and the hotkey are in Settings.
            .when(running && !self.layer.read(cx).off(cx), |bar| {
                bar.child(
                    pressable("overlay", overlay_label.clone(), Variant::Outline, Role::Neutral, Size::Lg, cx)
                        .when(covered, |button| button.bg(tk.color.scrim))
                        .on_press(move |_, _, cx| layer.read(cx).toggle())
                        .child(icon(Icon::Layers.path(), 14., tk.color.text_1))
                        .child(overlay_label)
                        .child(text(Text::Label, overlay_hotkey(self.layer.read(cx)), cx).text_color(tk.color.text_4)),
                )
            })
            .child(star)
            .child(
                action_icon("folder", folder_label.clone(), Icon::Folder, 15., tk.color.text_3, covered, cx)
                    .on_press(move |_, _, cx| cx.open_with_system(&location))
                    .tip(tip(folder_label)),
            )
            .when_some(game.page.clone(), |bar, (launcher, uri)| {
                let label = tf(cx, key::PAGE_LAUNCHER, &[("launcher", Arg::Str(launcher))]);
                bar.child(
                    action_icon("launcher", label.clone(), Icon::External, 15., tk.color.text_3, covered, cx)
                        .on_press(move |_, _, cx| cx.open_url(&uri))
                        .tip(tip(label)),
                )
            })
            .child(self.more(game, covered, cx))
    }

    /// `⋯`: the game's sources with their Version row, unless a run holds its install, and the game's overlay mode.
    fn more(&self, game: &Game, covered: bool, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let trainers = self.trainers.read(cx);
        let held = self.runs.read(cx).holds(&game.id);
        let modes: Vec<SharedString> = overlay_modes().map(|(_, caption)| t(cx, *caption)).collect();
        let mode = overlay_modes().position(|(choice, _)| *choice == trainers.game_profile(&game.id).overlay());
        // A run holds the install: the modes alone; else the sources, the Version row, and the modes as a row of their own.
        let (mut options, actions, current, version) = if held {
            (modes.clone(), Vec::new(), mode.unwrap_or(usize::MAX), None)
        } else {
            source_options(self.library.read(cx), game, cx)
        };
        let overlay = options.len();
        if !held {
            options.push(t(cx, key::PAGE_OVERLAY));
        }
        let label = t(cx, key::PAGE_SOURCE);
        let more = action_icon("source", label.clone(), Icon::More, 15., tk.color.text_3, covered, cx);
        // The rows drawn are this game's, as they were then: a run may have started or another game opened since.
        let id = game.id.clone();
        let hero = cx.weak_entity();
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            hero.update(cx, |hero, cx| {
                match event {
                    MenuEvent::Pick(at) if held => {
                        hero.menu = false;
                        hero.set_overlay(&id, at, cx);
                    }
                    MenuEvent::Pick(at) => {
                        hero.menu = false;
                        if !hero.runs.read(cx).holds(&id)
                            && hero.library.read(cx).game(&id).is_some()
                            && let Some(entry) = actions.get(at)
                        {
                            pick_source(&hero.library, &hero.picker, id.clone(), entry.clone(), window, cx);
                        }
                    }
                    MenuEvent::PickIn(row, at) if row == overlay => {
                        hero.menu = false;
                        hero.set_overlay(&id, at, cx);
                    }
                    MenuEvent::PickIn(_, at) => {
                        hero.menu = false;
                        hero.trainers.update(cx, |trainers, cx| trainers.choose_release(at, cx));
                    }
                    MenuEvent::Open(open) => {
                        hero.menu = open;
                        if open && !held {
                            hero.trainers.update(cx, |trainers, cx| trainers.load_releases(cx));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        };
        let menu =
            Dropdown::new(move |_| more, label.clone(), options, current, on_event).align(Align::End).width(px(220.)).open(self.menu);
        let menu = match version {
            Some(at) => {
                let shown = trainers.sheet(&game.id).and_then(|sheet| sheet.version.as_deref());
                let (rows, current) = version_rows(trainers.releases(game), shown, cx);
                menu.branch(at, rows, current)
            }
            None => menu,
        };
        let menu = if held { menu } else { menu.branch(overlay, modes, mode) };
        menu.tip(tip(label))
    }

    /// The `at`th of the menu's overlay modes for `game`.
    fn set_overlay(&self, game: &GameId, at: usize, cx: &mut App) {
        if let Some(&(mode, _)) = overlay_modes().nth(at) {
            self.trainers.update(cx, |trainers, cx| trainers.set_overlay(game, mode, cx));
        }
    }
}

/// The game's own overlay mode: the OVERLAY tab's, IN-GAME, OVER THE GAME, OFF.
const OVERLAY_MODES: [(Option<OverlayMode>, Key); 4] = [
    (None, key::PAGE_OVERLAY_DEFAULT),
    (Some(OverlayMode::InGame), key::PAGE_OVERLAY_IN_GAME),
    (Some(OverlayMode::Over), key::PAGE_OVERLAY_OVER),
    (Some(OverlayMode::Off), key::PAGE_OVERLAY_OFF),
];

/// The modes the menu lists: never OVER THE GAME under Wine, where it does not work.
fn overlay_modes() -> impl Iterator<Item = &'static (Option<OverlayMode>, Key)> {
    let wine = client::wine();
    OVERLAY_MODES.iter().filter(move |(mode, _)| !(wine && *mode == Some(OverlayMode::Over)))
}

impl Render for Hero {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(game) = self.library.read(cx).opened().cloned() else { return div() };
        self.actions(&game, cx)
    }
}

/// The open game's art (with the `no_banner` pref on, the stage under an accent glow instead) and title, with room at
/// the top for the bar the page pins over it.
pub fn banner(game: &Game, trainers: &Trainers, art_shown: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    let base = tk.stage.base;
    let has_trainer = game.support != Support::NoTrainer;
    let cover = || div().absolute().top_0().left_0().size_full();
    let art = move |url: String| img(url).size_full().object_fit(ObjectFit::Cover).grayscale(!has_trainer);
    div()
        .relative()
        .min_h(px(230.))
        .flex_none()
        .flex()
        .flex_col()
        .justify_between()
        .gap(tk.u(5.))
        .px(tk.u(6.))
        .pt(tk.u(4.))
        .pb(tk.u(5.5))
        .overflow_hidden()
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .when(art_shown, |hero| {
            hero.when_some(game.hero.clone(), |hero, url| {
                // Not every Steam app has hero art; the title thumbnail always exists.
                let spare = game.thumbnail.clone();
                // A cache per game: `img`'s global one keeps every banner decoded until quit.
                let cache = image_cache(retain_all(SharedString::from(game.id.to_string()))).size_full();
                hero.child(cover().child(cache.child(art(url).with_fallback(move || match spare.clone() {
                    Some(url) => art(url).into_any_element(),
                    None => div().into_any_element(),
                }))))
            })
            .child(cover().bg(linear_gradient(
                90.,
                linear_color_stop(Hsla { a: 0.94, ..base }, 0.),
                linear_color_stop(Hsla { a: 0.15, ..base }, 0.8),
            )))
            .child(cover().bg(linear_gradient(
                180.,
                linear_color_stop(Hsla { a: 0., ..base }, 0.4),
                linear_color_stop(base, 1.),
            )))
        })
        // No art: the stage shows through the accent's glow.
        .when(!art_shown, |hero| {
            hero.child(cover().bg(linear_gradient(
                120.,
                linear_color_stop(Hsla { a: 0., ..base }, 0.35),
                linear_color_stop(tk.color.accent.soft, 1.),
            )))
        })
        .child(div().h(px(tk.character.controls[Size::Lg as usize].height)))
        .child(title(trainers, game, Text::Display, cx).relative())
}

/// `hero`'s bar over the pane `scroll` scrolls, where the banner leaves it room; once the banner has gone from under it,
/// a strip of its own that the pane scrolls beneath (`banner` is the pane's first child).
pub fn pinned(hero: &Entity<Hero>, scroll: &ScrollHandle, cx: &App) -> Div {
    let tk = tokens(cx);
    let strip = tk.u(4.) * 2. + px(tk.character.controls[Size::Lg as usize].height);
    let alone = scroll.bounds_for_item(0).is_some_and(|banner| banner.size.height + scroll.offset().y < strip);
    let face = if alone { bar(Edge::Bottom, cx).block_mouse_except_scroll() } else { div() };
    face.absolute().top_0().left_0().right_0().px(tk.u(6.)).py(tk.u(4.)).child(hero.clone())
}

fn action_icon(id: &'static str, name: SharedString, glyph: Icon, size: f32, color: Hsla, covered: bool, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let side = tk.character.controls[Size::Lg as usize].height;
    pressable(id, name, Variant::Outline, Role::Neutral, Size::Lg, cx)
        .w(px(side))
        .px_0()
        .when(covered, |button| button.bg(tk.color.scrim))
        .child(icon(glyph.path(), size, color))
}
