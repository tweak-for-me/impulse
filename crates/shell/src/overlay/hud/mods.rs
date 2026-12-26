//! Cache the Mods dock separately from the moving map and minimap.

use gpui_kit::{
    App, Context, Entity, IntoElement, Render, Window,
    component::{scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
};
use tweak_ui::widgets::tabs;

use super::{Hud, MODS};
use crate::{
    cheats::CheatList,
    library::Library,
    overlay::docks::{Tweaks, pref, switch_row},
    run::Runs,
    settings::Settings,
    ui::{
        key,
        text::{t, text},
    },
};

pub struct Mods {
    pub list: Entity<CheatList>,
    pub library: Entity<Library>,
    pub runs: Entity<Runs>,
}

impl Hud {
    pub(super) fn show_live_mods(&self, cx: &mut Context<Self>) {
        let runs = self.runs.read(cx);
        let Some(game) = self.library.read(cx).opened() else { return };
        if runs.live_game() != Some(&game.id) || game.engine.as_ref().is_some_and(|engine| runs.live_on(&game.id, engine)) {
            return;
        }
        let Some(engine) = runs.live_slots().next().map(|slot| slot.engine.clone()) else { return };
        let id = game.id.clone();
        self.library.update(cx, |library, cx| library.activate(&id, &engine, cx));
    }
}

impl Mods {
    fn switcher(&self, cx: &App) -> Option<impl IntoElement + use<>> {
        let (library, runs) = (self.library.read(cx), self.runs.read(cx));
        let game = library.opened()?;
        let shown = game.engine.as_ref()?;
        // The phone can show a tab that is not live: the way back to a live one stays.
        let offered = |id| id == shown || runs.live_on(&game.id, id);
        let engines = library.engines(cx).enabled().filter(|engine| offered(&engine.id)).collect::<Vec<_>>();
        if engines.len() < 2 {
            return None;
        }
        let current = engines.iter().position(|engine| engine.id == *shown)?;
        let ids = engines.iter().map(|engine| engine.id.clone()).collect::<Vec<_>>();
        let (library, runs, game) = (self.library.clone(), self.runs.clone(), game.id.clone());
        let pick = move |at: usize, _: &mut Window, cx: &mut App| {
            if let Some(engine) = ids.get(at)
                && library.read(cx).open_id() == Some(&game)
                && runs.read(cx).live_on(&game, engine)
            {
                library.update(cx, |library, cx| library.activate(&game, engine, cx));
            }
        };
        Some(
            tabs("hud-engines", t(cx, key::PAGE_ENGINES), engines.iter().map(|engine| text(cx, &engine.name)), current, pick)
                .boxed()
                .flex_none(),
        )
    }
}

impl Render for Mods {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scroll = self.list.read(cx).dock_scroll();
        let body = div().id(MODS).size_full().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(scroll).child(self.list.clone());
        v_flex().size_full().children(self.switcher(cx)).child(div().relative().flex_1().min_h_0().child(body).vertical_scrollbar(scroll))
    }
}

pub(super) fn tweaks(settings: &Entity<Settings>) -> Tweaks {
    let settings = settings.clone();
    Tweaks::new(move |cx| {
        let now = settings.read(cx).prefs().mods;
        let hotkeys = pref(&settings, |prefs, on| prefs.mods.hotkeys = on);
        vec![switch_row("mods-hotkeys", key::OVERLAY_MODS_HOTKEYS, now.hotkeys, hotkeys, cx)]
    })
}
