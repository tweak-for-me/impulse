use std::sync::Arc;

use client::{library::GameId, plugins::Event};
use futures::StreamExt;
use gpui_kit::{Context, EventEmitter, SharedString};
use model::{
    SourceId,
    market::{Kind, Place},
};
#[cfg(test)]
use tweak_ui::widgets::Dialogs;

use super::Plugins;
pub enum Request {
    Active,
    CheckApp,
    Resources,
    Extra(String),
    FindTables,
    ChooseTables,
    Installed,
    Repositories,
    Browse(Option<Kind>, Option<SourceId>),
    Present(SourceId, Option<String>),
    /// The order of the parts that share a place.
    Places,
    /// A part, by its qualified id, where it shows.
    Where(String),
    /// Which games have a map with the plugin just added.
    CountMaps,
    OpenMap(GameId),
}
impl EventEmitter<Request> for Plugins {}
pub(super) struct Changed;
impl EventEmitter<Changed> for Plugins {}
pub(super) struct DraftChanged;
impl EventEmitter<DraftChanged> for Plugins {}

impl Plugins {
    /// The plugin just added, if it brings maps.
    pub fn brings_maps(&self) -> Option<&SourceId> {
        let added = self.installed(self.added.as_ref()?)?;
        added.parts.iter().any(|part| part.place == Place::Maps).then_some(&added.id)
    }

    pub fn set_mapped(&mut self, games: Vec<(GameId, SharedString)>, cx: &mut Context<Self>) {
        self.mapped = games;
        // A press on the card as it was drawn is not one on what it says now.
        self.revision += 1;
        cx.notify();
    }

    pub fn present(&mut self, id: &SourceId, part: Option<&str>, cx: &mut Context<Self>) {
        cx.emit(Request::Present(id.clone(), part.map(str::to_owned)));
    }
    pub fn browse(&mut self, kind: impl Into<Option<Kind>>, cx: &mut Context<Self>) {
        cx.emit(Request::Browse(kind.into(), None));
    }
    pub fn listen(&mut self, cx: &mut Context<Self>) {
        let Some(mut events) = self.plugins.listen() else { return };
        self.refresh(cx);
        cx.spawn(async move |owner, cx| {
            while let Some(event) = events.next().await {
                let mut active = event == Event::Active;
                let mut market = event == Event::Market;
                let mut draft = event == Event::Draft;
                while let Ok(event) = events.try_recv() {
                    active |= event == Event::Active;
                    market |= event == Event::Market;
                    draft |= event == Event::Draft;
                }
                if owner
                    .update(cx, |owner, cx| {
                        if draft {
                            owner.end_watch();
                            cx.emit(DraftChanged);
                        }
                        if market {
                            owner.snapshot(cx);
                        }
                        if active {
                            owner.on_stops(cx);
                            cx.emit(Request::Active);
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
    pub(super) fn snapshot(&mut self, cx: &mut Context<Self>) {
        let Some(now) = self.plugins.overview() else { return };
        if Arc::ptr_eq(&self.overview, &now) {
            return;
        }
        if self.overview.plugins.iter().map(|r| &r.plugin.id).ne(now.plugins.iter().map(|r| &r.plugin.id)) {
            self.order += 1;
        }
        self.updates = now.plugins.iter().filter(|r| r.update.is_some()).count();
        self.quiet = now.plugins.iter().filter(|r| r.update.as_ref().is_some_and(|u| u.quiet())).map(|r| r.plugin.id.clone()).collect();
        self.overview = now;
        self.revision += 1;
        cx.emit(Changed);
        cx.notify();
    }
}

#[cfg(test)]
pub(crate) fn test_window() -> (gpui_kit::TestAppContext, gpui_kit::AnyWindowHandle) {
    use gpui_kit::{IntoElement, Render, TestAppContext, Window, div, prelude::*, px, size};
    use tweak_ui::widgets::{bind_keys, navigable};

    struct Root(Dialogs);
    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            navigable(div().size_full()).child(self.0.clone())
        }
    }

    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        gpui_kit::init(cx);
        bind_keys(cx);
        tweak_ui::look::open(cx, None, None, |_, _| {});
        cx.set_global(crate::ui::text::Texts::new(i18n::Language::english(), &[], &[]));
    });
    let window = cx.open_window(size(px(1024.), px(640.)), |w, cx| Root(Dialogs::new(w, cx))).into();
    (cx, window)
}
