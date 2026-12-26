//! SAVE VIEW: a name for the filters as they are, what they keep, and the layers when ticked. RENAME VIEW: a name only.

use client::map::state::Look;
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, Role as Aria, SharedString, Subscription, Window,
    component::{h_flex, input::InputState},
    prelude::*,
    px,
};
use i18n::Key;
use model::Ref;
use tweak_ui::{
    Text, tokens,
    widgets::{DialogHandle, Press, checkbox, clipped, control, text, text_field},
};

use super::{found, groups, regions};
use crate::{
    Load,
    map::board::Board,
    ui::{
        dialog::{Kept, captioned, form, form_buttons, show_at, titled},
        input::{form_input, trimmed},
        key,
        text::t,
    },
};

const WIDTH: f32 = 380.;
const LABEL: f32 = 128.;

pub struct ViewEditor {
    board: Entity<Board>,
    // The map it opened on: one chosen meanwhile is left as it is.
    map: Option<Ref>,
    /// The view renamed; `None` saves a new one.
    rename: Option<String>,
    name: Entity<InputState>,
    look: bool,
    dialog: Option<DialogHandle>,
    _typed: Subscription,
}

impl ViewEditor {
    pub fn new(board: Entity<Board>, rename: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (name, typed) = form_input(key::MAP_VIEW_NAME, Self::keep, window, cx);
        let shown = board.read(cx);
        let old = rename.as_ref().and_then(|id| shown.saved.views().iter().find(|view| view.id == *id)).map(|view| view.name.clone());
        let map = shown.id().cloned();
        if let Some(old) = old {
            name.update(cx, |name, cx| name.set_value(old, window, cx));
        }
        Self { board, map, rename, name, look: false, dialog: None, _typed: typed }
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = if self.rename.is_some() { key::MAP_VIEW_RENAME_TITLE } else { key::MAP_VIEW_SAVE };
        self.dialog = show_at(&self.name, titled(title, Some(WIDTH), cx.entity(), cx), window, cx);
    }

    /// Saves or renames on the map it opened on; while that map loads again, it waits open.
    fn keep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = trimmed(&self.name, cx) else { return };
        let (map, rename, look) = (self.map.clone(), self.rename.clone(), self.look);
        let done = self.board.update(cx, |board, cx| {
            if board.id() != map.as_ref() {
                return true;
            }
            if !matches!(board.map, Load::Ready(_)) {
                return false;
            }
            board.views(
                |saved, _| match rename {
                    Some(id) => saved.rename_view(&id, name),
                    None => saved.save_view(name, look),
                },
                cx,
            );
            true
        });
        if done {
            self.dialog.close(window, cx);
        }
    }

    /// WHAT IT KEEPS: a line each, LAYERS with its box.
    fn keeps(&self, cx: &Context<Self>) -> Option<Div> {
        let tk = tokens(cx);
        let board = self.board.read(cx);
        let Load::Ready(map) = &board.map else { return None };
        let view = board.saved.view();
        let line = |id: &'static str, label: Key, value: SharedString| {
            h_flex()
                .gap(tk.u(2.))
                .child(text(Text::Meta, t(cx, label), cx).w(px(LABEL)).flex_none().text_color(tk.color.text_3))
                .child(clipped(id, Text::Name, value).flex_1().min_w_0())
        };
        let name = t(cx, key::MAP_LAYERS);
        let ticked = h_flex()
            .id("map-view-look-row")
            .w(px(LABEL))
            .flex_none()
            .gap(tk.u(2.))
            .child(checkbox("map-view-look-box", name.clone(), self.look, cx))
            .child(text(Text::Meta, name.clone(), cx).text_color(tk.color.text_3));
        let ticked = control(ticked, Aria::CheckBox, name, cx).aria_toggled(self.look.into()).on_press(cx.listener(|editor, _, _, cx| {
            editor.look ^= true;
            cx.notify();
        }));
        let layers =
            h_flex().gap(tk.u(2.)).child(ticked).child(clipped("map-view-look", Text::Name, layers(view.look, cx)).flex_1().min_w_0());
        Some(
            captioned(key::MAP_VIEW_KEEPS, cx)
                .child(line("map-view-groups", key::MAP_VIEW_GROUPS, groups(&view.filters, &board.layers, cx)))
                .children(regions(&view.filters, map, cx).map(|regions| line("map-view-regions", key::MAP_REGIONS, regions)))
                .child(line("map-view-found", key::MAP_VIEW_FOUND, found(&view.filters, cx)))
                .child(layers)
                .child(text(Text::Hint, t(cx, key::MAP_VIEW_KEPT), cx).pt(tk.u(1.)).text_color(tk.color.text_3)),
        )
    }
}

/// The layers on, by name.
fn layers(look: Look, cx: &App) -> SharedString {
    let on = [
        (look.labels, key::MAP_LAYER_LABELS),
        (look.regions, key::MAP_LAYER_REGIONS),
        (look.clusters, key::MAP_LAYER_CLUSTERS),
        (look.clusters && look.mini_clusters, key::MAP_LAYER_MINI_CLUSTERS),
        (look.rises, key::MAP_LAYER_RISES),
    ];
    let on: Vec<SharedString> = on.into_iter().filter(|(on, _)| *on).map(|(_, name)| t(cx, name)).collect();
    if on.is_empty() { t(cx, key::MAP_VIEW_NONE) } else { on.join(", ").into() }
}

impl Render for ViewEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let save = if self.rename.is_some() { key::MAP_VIEW_RENAME } else { key::MAP_VIEW_SAVE };
        form(cx)
            .child(captioned(key::MAP_VIEW_NAME, cx).child(text_field(&self.name, t(cx, key::MAP_VIEW_NAME))))
            .children(self.rename.is_none().then(|| self.keeps(cx)).flatten())
            .child(form_buttons(&self.dialog, key::MAP_VIEW_CANCEL, save, Self::keep, trimmed(&self.name, cx).is_some(), cx))
    }
}
