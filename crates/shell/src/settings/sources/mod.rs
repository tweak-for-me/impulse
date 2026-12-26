//! The SOURCES page: a tab per engine, with all its source has here. Its switch, the account, the components with their
//! folders and the tables imported.

mod account;
mod engines;
mod folders;

use std::sync::Arc;

use client::Registry;
use gpui_kit::{
    AnyElement, AnyView, App, Axis, Context, Div, Entity, IntoElement, Render, Window,
    component::{input::InputState, v_flex},
    prelude::*,
};
use model::SourceId;
use tweak_ui::{
    Role, tokens,
    widgets::{Anchor, anchor, badge, eyebrow, pages, rows, tabs},
};

use super::{
    Folders, Shown,
    search::{Named, row_of},
};
use crate::{
    account::Account,
    engines::Engines,
    setup::{self, Setup},
    ui::{
        Run, key, redraw_on,
        text::{app_text, t, text},
    },
};

/// A component's row, by its id.
const PART: Anchor = Anchor::new("sources-part");

/// What the page shows, each its owner's.
pub struct Owned {
    pub registry: Arc<Registry>,
    pub engines: Entity<Engines>,
    pub setup: Entity<Setup>,
    pub folders: Entity<Folders>,
    pub account: Entity<Account>,
    /// Opens the sign-in over Settings.
    pub sign_in: Run,
    /// The tables imported, on the tab of the engine that runs them.
    pub tables: AnyView,
}

pub struct SourcesView {
    owned: Owned,
    /// The tab shown: its engine's place in their list, which never changes.
    at: usize,
    // The folder rows' path fields, one per row of `folders`.
    fields: Vec<Entity<InputState>>,
    /// The folder whose picks are open.
    picking: Option<usize>,
}

impl SourcesView {
    pub fn new(owned: Owned, window: &mut Window, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&owned.engines, &owned.setup, &owned.folders, &owned.account], cx);
        cx.subscribe_in(&owned.folders, window, |view, folders, &Shown(at), window, cx| view.folder_shown(folders, at, window, cx))
            .detach();
        Self { owned, at: 0, fields: Vec::new(), picking: None }
    }

    /// The page comes up: what is on this PC is read again.
    pub(super) fn refresh(&self, cx: &mut Context<Self>) {
        self.owned.setup.update(cx, |setup, cx| setup.refresh(cx));
    }

    /// Settings opens: an update may have installed a newer version since the last look.
    pub(super) fn opened(&self, cx: &mut Context<Self>) {
        self.owned.folders.update(cx, |folders, cx| folders.scan(cx));
    }

    /// An open list would stay over what comes next.
    pub(super) fn close_list(&mut self, cx: &mut Context<Self>) {
        if self.picking.take().is_some() {
            cx.notify();
        }
    }

    /// Whether another tab shows now.
    pub(super) fn show(&mut self, at: usize, cx: &mut Context<Self>) -> bool {
        let turned = self.at != at;
        self.at = at;
        self.close_list(cx);
        cx.notify();
        turned
    }

    /// The tab of the engine `source` brings trainers for.
    pub(super) fn tab_of(&self, source: &SourceId, cx: &App) -> Option<usize> {
        self.owned.engines.read(cx).list().iter().position(|(engine, _)| engine.source == *source)
    }

    /// The strip over the page, which does not scroll with it.
    pub(super) fn strip(&self, on_pick: impl Fn(usize, &mut Window, &mut App) + 'static, cx: &App) -> AnyElement {
        let list = self.owned.engines.read(cx).list();
        let names = list.iter().map(|(engine, _)| text(cx, &engine.provider));
        let strip = tabs("sources-tabs", t(cx, key::SETTINGS_SOURCES), names, self.at, on_pick);
        let off = t(cx, key::OFF);
        (list.iter().enumerate().filter(|(_, (_, on))| !on))
            .fold(strip, |strip, (at, _)| strip.badge(at, off.clone(), badge(off.clone(), Role::Neutral).small()))
            .into_any_element()
    }

    /// Every row the search finds, with the tab it is on; what an engine off does not draw is left out.
    pub(super) fn named(&self, cx: &App) -> Vec<(usize, Named)> {
        let list = self.owned.engines.read(cx).list().iter().enumerate();
        list.flat_map(|(at, (engine, on))| {
            let mut found = vec![Named::new(row_of(engines::ENGINE, &engine.id), &engine.name, &engine.hint, cx)];
            if *on {
                if self.has_account(engine) {
                    let title = app_text(key::SOURCES_ACCOUNT);
                    found.push(Named::new(row_of(account::ACCOUNT, &engine.source), &title, &engine.provider, cx));
                }
                let parts = self.owned.setup.read(cx).parts().iter().filter(|part| part.id.source() == &engine.source);
                found.extend(parts.map(|part| Named::new(row_of(PART, &part.id), &part.name, &part.about, cx)));
                found.extend(self.folders_named(&engine.source, cx));
            }
            found.into_iter().map(move |named| (at, named))
        })
        .collect()
    }

    /// The source's components, each with the folder it is read from under it.
    fn components(&self, source: &SourceId, cx: &mut Context<Self>) -> Option<Div> {
        let setup = self.owned.setup.clone();
        let ids: Vec<_> = setup.read(cx).parts().iter().map(|part| part.id.clone()).filter(|id| id.source() == source).collect();
        if ids.is_empty() {
            return None;
        }
        let drawn = setup::rows(&setup, |part| part.id.source() == source, cx);
        let parts: Vec<_> = (ids.iter().zip(drawn))
            .map(|(id, row)| v_flex().child(anchor(row_of(PART, id), row)).children(self.folder_rows(id, cx)))
            .collect();
        let tk = tokens(cx);
        let head = eyebrow(t(cx, key::SETUP_TITLE), cx).flex_1();
        let head = gpui_kit::component::h_flex().min_h(tk.u(7.)).child(head).children(setup::updates(&setup, cx));
        let section = v_flex().pt(tk.u(3.)).pb(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1);
        Some(section.child(head).child(rows().flush().rows(parts)))
    }
}

impl Render for SourcesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some((engine, on)) = self.owned.engines.read(cx).list().get(self.at).cloned() else { return v_flex().into_any_element() };
        let body = v_flex().w_full().child(self.engine_row(self.at, cx));
        let body = match on {
            true => {
                let tables = self.owned.registry.import_kinds().iter().any(|(source, _)| *source == engine.source);
                body.children(self.account(&engine, cx))
                    .children(self.components(&engine.source, cx))
                    .children(tables.then(|| self.owned.tables.clone()))
            }
            false => body.child(self.kept(cx)),
        };
        pages("sources-pages", self.at, Axis::Horizontal, body).into_any_element()
    }
}
