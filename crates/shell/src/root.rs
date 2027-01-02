//! The window's content: the kit's stage under the page, replayed as drawn while the open map over it moves, and the
//! window's dialogs, toasts and tooltips, and a tour over them all. Over a game the page is the overlay's HUD, with no
//! stage behind it.

use std::{path::PathBuf, sync::Arc};

use client::{Registry, storage::Paths};
use gpui_kit::{App, Context, Entity, FocusHandle, IntoElement, Render, StyleRefinement, Window, div, prelude::*, px};
use tweak_ui::{
    Stage, Text, effects, tokens,
    widgets::{Dialogs, TipLayer, Toasts, modal, navigable, root_context, styled},
};

use crate::{
    drop::Drops,
    help::Help,
    map::{MapEvent, MapView},
    overlay::Layer,
    page::{Page, Provided},
    placement::{self, Keeper},
    ui::{key, redraw_on, text::t},
};

const MAP_INSET: f32 = 40.;

pub struct Root {
    page: Entity<Page>,
    map: Entity<MapView>,
    layer: Entity<Layer>,
    stage: Entity<Stage>,
    help: Entity<Help>,
    drops: Entity<Drops>,
    dialogs: Dialogs,
    toasts: Toasts,
    tips: TipLayer,
    /// The focus when nothing else has it: the kit's keys reach the root only through a focused element.
    focus: FocusHandle,
    _placement: Entity<Keeper>,
}

impl Root {
    pub fn new(
        registry: Arc<Registry>,
        plugins: Arc<client::plugins::Plugins>,
        data_dir: PathBuf,
        provided: Provided,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let paths = Paths::new(data_dir);
        let placement = cx.new(|cx| Keeper::new(&paths, window, cx));
        // Before the page: it opens the disclaimer as it is made.
        let dialogs = Dialogs::new(window, cx);
        // The page opens the look (its settings): the kit's hosts and the stage read it.
        let page = cx.new(|cx| Page::new(registry, plugins, paths, provided, window, cx));
        let (toasts, tips) = (Toasts::new(window, cx), TipLayer::new(window, cx));
        let stage = page.read(cx).stage().clone();
        placement::show(&stage, window, cx);
        let (map, layer, help) = (page.read(cx).map().clone(), page.read(cx).layer().clone(), page.read(cx).help().clone());
        let drops = page.read(cx).drops().clone();
        redraw_on(&[&map, &layer], cx);
        let focus = cx.focus_handle();
        // A dialog the page opened (the disclaimer) keeps its focus.
        if window.focused(cx).is_none() {
            focus.focus(window, cx);
        }
        cx.on_focus_lost(window, |root, window, cx| root.focus.focus(window, cx)).detach();
        Self { page, map, layer, stage, help, drops, dialogs, toasts, tips, focus, _placement: placement }
    }

    /// The map over the dimmed page; a click beside it closes it.
    fn modal(&self, cx: &App) -> impl IntoElement {
        let (closes, gone) = (self.map.clone(), self.map.clone());
        modal("map", t(cx, key::MAP_TITLE), self.page.read(cx).map_modal(cx), self.map.clone())
            // A mask cuts the map's tiles only to a rectangle.
            .square()
            .inset(px(MAP_INSET))
            .out_of(self.map.read(cx).opened_from())
            .on_close(move |_, cx| closes.update(cx, |_, cx| cx.emit(MapEvent::Close)))
            .on_gone(move |window, cx| gone.update(cx, |map, cx| map.release(window, cx)))
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        effects::hold(self.page.read(cx).stands_still(cx), window, cx);
        let t = tokens(cx);
        let over = self.layer.read(cx).is_over();
        let full = || StyleRefinement::default().absolute().top_0().left_0().size_full();
        navigable(styled(div(), Text::Body, t))
            .track_focus(&self.focus)
            .key_context(root_context("Impulse"))
            .relative()
            .size_full()
            .font(t.ui_font())
            .text_color(t.color.text_1)
            .when(!over, |root| root.child(self.stage.clone().cached(full())).children(effects::behind(cx)))
            .child(div().absolute().size_full().child(self.page.clone().cached(StyleRefinement::default().size_full())))
            .child(self.drops.clone())
            .child(self.dialogs.clone())
            .when(!over, |root| root.child(self.modal(cx)))
            .child(self.toasts.clone())
            .child(self.tips.clone())
            .child(Help::layer(&self.help, cx))
    }
}
