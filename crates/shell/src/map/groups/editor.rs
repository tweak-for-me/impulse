//! NEW GROUP and EDIT GROUP: a group of the user's, in a category that takes one or a new category, of the category's
//! color or its own, in an icon. A new one takes the pin whose card asked for it, if any.

use std::rc::Rc;

use client::map::state::{IconRef, Link, OwnGroup, PALETTE, palette};
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Subscription, Window,
    component::{h_flex, input::InputState},
    prelude::*,
    rgb,
};
use tweak_ui::{
    tokens,
    widgets::{DialogHandle, Dropdown, MenuEvent, Popover, Press, swatch, text_field},
};

use super::{
    icon_picker::{IconPicker, named},
    swatches, worn,
};
use crate::{
    map::{
        board::{Board, GroupEdit, Home, Target},
        markers::{Images, legible},
    },
    ui::{
        art::drop_images,
        dialog::{Kept, captioned, form, form_buttons, show_at, titled},
        input::{filter_input, form_input, trimmed},
        key,
        select::select_face,
        text::t,
    },
};

const WIDTH: f32 = 360.;

pub struct GroupEditor {
    board: Entity<Board>,
    target: Target,
    /// My map's group it changes; `None`, it makes one.
    group: Option<Rc<str>>,
    name: Entity<InputState>,
    category_name: Entity<InputState>,
    /// The categories a group can go in, as the dialog opened: their link, name and color.
    homes: Vec<(Link, SharedString, u32)>,
    /// In `homes`; past its end, a new category.
    home: usize,
    /// The group's own, or the new category's; `None` follows the category.
    color: Option<u32>,
    icon: Option<IconRef>,
    icons: Entity<IconPicker>,
    // The picked icon as shown, dropped from the atlas with the editor: the dialog's exit still draws it.
    images: Images,
    choosing: bool,
    dialog: Option<DialogHandle>,
    _typed: Subscription,
}

impl GroupEditor {
    /// In `category`; `None`, a new one.
    pub fn new(board: Entity<Board>, target: Target, category: Option<Link>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let layers = board.read(cx).layers.clone();
        let homes: Vec<_> = layers
            .categories
            .iter()
            .filter(|category| category.takes_groups())
            .map(|category| (category.id.clone(), category.name.clone().into(), category.color))
            .collect();
        let home = category.and_then(|category| homes.iter().position(|(id, ..)| *id == category)).unwrap_or(homes.len());
        let (name, named) = form_input(key::MAP_GROUP_NAME, Self::keep, window, cx);
        let (category_name, category_named) = filter_input(key::MAP_CATEGORY_NAME, window, cx);
        let typed = Subscription::join(named, category_named);
        // A new category takes a color of its own.
        let color = (home == homes.len()).then(|| palette(layers.categories.len()));
        let (chosen, shown, aimed) = (cx.weak_entity(), cx.weak_entity(), target.clone());
        let icons = cx.new(|cx| {
            let aim = move |_: &Board| Some(aimed.clone());
            let choose = move |_: &Target, icon, cx: &mut App| {
                _ = chosen.update(cx, |editor, cx| {
                    editor.icon = icon;
                    cx.notify();
                })
            };
            let shown = move |_: &Target, cx: &App| shown.upgrade().and_then(|editor| editor.read(cx).icon.clone());
            IconPicker::new(board.clone(), aim, choose, shown, window, cx)
        });
        cx.on_release_in(window, |editor: &mut Self, window, _| drop_images(editor.images.clear(), window)).detach();
        let (images, dialog, group) = (Images::default(), None, None);
        let choosing = false;
        Self { board, target, group, name, category_name, homes, home, color, icon: None, icons, images, choosing, dialog, _typed: typed }
    }

    /// EDIT GROUP of My map's `group`, as it is.
    pub fn edit(board: Entity<Board>, target: Target, group: OwnGroup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut editor = Self::new(board, target, Some(group.category), window, cx);
        editor.name.update(cx, |name, cx| name.set_value(group.name, window, cx));
        (editor.group, editor.color, editor.icon) = (Some(group.id), group.color, group.icon);
        editor
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = if self.group.is_some() { key::MAP_GROUP_EDIT_TITLE } else { key::MAP_GROUP_NEW };
        self.dialog = show_at(&self.name, titled(title, Some(WIDTH), cx.entity(), cx), window, cx);
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    fn new_category(&self) -> bool {
        self.home == self.homes.len()
    }

    fn ready(&self, cx: &App) -> bool {
        trimmed(&self.name, cx).is_some() && (!self.new_category() || trimmed(&self.category_name, cx).is_some())
    }

    fn keep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = trimmed(&self.name, cx).filter(|_| self.ready(cx)) else { return };
        let (home, color) = match self.homes.get(self.home) {
            Some((id, ..)) => (Home::In(id.clone()), self.color),
            None => (Home::New(trimmed(&self.category_name, cx).unwrap_or_default(), self.color.unwrap_or(PALETTE[0])), None),
        };
        let (target, group) = (self.target.clone(), self.group.clone());
        let edit = GroupEdit { name, home, color, icon: self.icon.clone() };
        self.board.update(cx, |board, cx| match group {
            Some(id) => board.edit_group(&target, &id, edit, cx),
            None => board.add_group(&target, edit, cx),
        });
        self.close(window, cx);
    }

    fn category_select(&self, cx: &Context<Self>) -> Dropdown {
        let mut names: Vec<SharedString> = self.homes.iter().map(|(_, name, _)| name.clone()).collect();
        names.push(t(cx, key::MAP_CATEGORY_NEW));
        let shown = names[self.home].clone();
        let editor = cx.weak_entity();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            editor
                .update(cx, |editor, cx| {
                    editor.choosing = matches!(event, MenuEvent::Open(true));
                    if let MenuEvent::Pick(at) = event {
                        editor.home = at;
                        editor.color = editor.new_category().then_some(editor.color.unwrap_or(PALETTE[0]));
                    }
                    cx.notify();
                })
                .ok();
        };
        Dropdown::new(move |_| select_face("map-group-category", shown, cx), t(cx, key::MAP_GROUP_CATEGORY), names, self.home, on_event)
            .open(self.choosing)
    }

    /// The category's color first, unless the category is new, then the palette.
    fn swatches(&self, cx: &Context<Self>) -> Div {
        let follows = self.homes.get(self.home).map(|&(_, _, color)| {
            swatch("map-group-color-follows", t(cx, key::MAP_GROUP_COLOR_FOLLOWS), rgb(color), self.color.is_none(), cx).on_press(
                cx.listener(|editor, _, _, cx| {
                    editor.color = None;
                    cx.notify();
                }),
            )
        });
        let own = swatches(
            "map-group-color",
            self.color,
            |editor: &mut Self, hex, cx| {
                editor.color = Some(hex);
                cx.notify();
            },
            cx,
        );
        h_flex().gap(tokens(cx).u(2.)).children(follows).children(own)
    }

    /// The icon select: the picked icon in the group's color, and its name.
    fn icon_row(&mut self, window: &Window, cx: &Context<Self>) -> Popover {
        let board = self.board.read(cx);
        let face = self.icon.as_ref().and_then(|icon| board.layers.resolve(icon, &board.saved));
        let color = self.color.or(self.homes.get(self.home).map(|&(_, _, color)| color)).unwrap_or(PALETTE[0]);
        let image = self.images.glyph(board.icon(face.as_ref(), cx), legible(color, cx), 16., window, cx);
        IconPicker::popover(&self.icons, worn(image, named(board, self.icon.as_ref(), cx), cx), cx)
    }
}

impl Render for GroupEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let category = captioned(key::MAP_GROUP_CATEGORY, cx)
            .child(self.category_select(cx))
            .when(self.new_category(), |part| part.child(text_field(&self.category_name, t(cx, key::MAP_CATEGORY_NAME))));
        form(cx)
            .child(captioned(key::MAP_GROUP_NAME, cx).child(text_field(&self.name, t(cx, key::MAP_GROUP_NAME))))
            .child(category)
            .child(captioned(key::MAP_GROUP_COLOR, cx).child(self.swatches(cx)))
            .child(captioned(key::MAP_ICON, cx).child(self.icon_row(window, cx)))
            .child(form_buttons(&self.dialog, key::MAP_GROUP_CANCEL, key::MAP_GROUP_SAVE, Self::keep, self.ready(cx), cx))
    }
}
