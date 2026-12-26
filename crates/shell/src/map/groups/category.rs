//! NEW CATEGORY and EDIT CATEGORY: a category of the user's, its name and color.

use std::rc::Rc;

use client::map::state::{OwnCategory, palette};
use gpui_kit::{
    Context, Entity, IntoElement, Render, Subscription, Window,
    component::{h_flex, input::InputState},
    prelude::*,
};
use tweak_ui::{
    tokens,
    widgets::{DialogHandle, text_field},
};

use super::swatches;
use crate::{
    map::board::{Board, Target},
    ui::{
        dialog::{Kept, captioned, form, form_buttons, show_at, titled},
        input::{form_input, trimmed},
        key,
        text::t,
    },
};

const WIDTH: f32 = 360.;

pub struct CategoryEditor {
    board: Entity<Board>,
    target: Target,
    /// My map's category it changes; `None`, it makes one.
    category: Option<Rc<str>>,
    name: Entity<InputState>,
    color: u32,
    dialog: Option<DialogHandle>,
    _typed: Subscription,
}

impl CategoryEditor {
    pub fn new(board: Entity<Board>, target: Target, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (name, typed) = form_input(key::MAP_GROUP_NAME, Self::keep, window, cx);
        let color = palette(board.read(cx).layers.categories.len());
        Self { board, target, category: None, name, color, dialog: None, _typed: typed }
    }

    /// EDIT CATEGORY of My map's `category`, as it is.
    pub fn edit(board: Entity<Board>, target: Target, category: OwnCategory, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut editor = Self::new(board, target, window, cx);
        editor.name.update(cx, |name, cx| name.set_value(category.name, window, cx));
        (editor.category, editor.color) = (Some(category.id), category.color);
        editor
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = if self.category.is_some() { key::MAP_CATEGORY_EDIT_TITLE } else { key::MAP_CATEGORY_NEW_TITLE };
        self.dialog = show_at(&self.name, titled(title, Some(WIDTH), cx.entity(), cx), window, cx);
    }

    fn keep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = trimmed(&self.name, cx) else { return };
        let (target, category, color) = (self.target.clone(), self.category.clone(), self.color);
        self.board.update(cx, |board, cx| match category {
            Some(id) => board.edit_category(&target, &id, name, color, cx),
            None => board.add_category(&target, name, color, cx),
        });
        self.dialog.close(window, cx);
    }
}

impl Render for CategoryEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let swatches = swatches(
            "map-category-color",
            Some(self.color),
            |editor: &mut Self, hex, cx| {
                editor.color = hex;
                cx.notify();
            },
            cx,
        );
        form(cx)
            .child(captioned(key::MAP_GROUP_NAME, cx).child(text_field(&self.name, t(cx, key::MAP_GROUP_NAME))))
            .child(captioned(key::MAP_GROUP_COLOR, cx).child(h_flex().gap(tokens(cx).u(2.)).children(swatches)))
            .child(form_buttons(
                &self.dialog,
                key::MAP_GROUP_CANCEL,
                key::MAP_CATEGORY_SAVE,
                Self::keep,
                trimmed(&self.name, cx).is_some(),
                cx,
            ))
    }
}
