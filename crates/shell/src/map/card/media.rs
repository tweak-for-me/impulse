//! The open mark's pictures and clips on its card: the one shown, a strip to pick another (a right click drops it), ADD
//! MEDIA, a paste of a picture or files, and the shown one full size.

use std::{rc::Rc, sync::Arc};

use client::map::{media, state::UserPin};
use gpui_kit::{
    AnyElement, App, ClipboardEntry, ClipboardItem, Context, Div, Entity, IntoElement, RenderImage, Role as Aria, Stateful, Window,
    component::h_flex, div, img, prelude::*, px,
};
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{ContextMenu, Item as MenuItem, Pager, Press, Size, Variant, control, icon, pressable, text},
};

use super::{Card, PICTURE, Playing};
use crate::{
    map::{
        CARD_WIDTH,
        board::{Attach, Board},
        pictures::{fill, picture},
    },
    ui::{
        assets::Icon,
        input::{Pick, ask_paths},
        key,
        text::t,
    },
};

const THUMB: (f32, f32) = (56., 32.);

/// The open mark's media as the card draws them, made again when its list changes (the card redraws with each frame
/// of its clip); its pictures' small copies are `KeptPictures`'.
#[derive(Default)]
pub(super) struct Kept {
    mark: Option<Rc<str>>,
    items: Vec<Item>,
}

struct Item {
    name: Rc<str>,
    clip: bool,
}

/// The clipboard's pictures and files go to the open mark; text still goes into the field.
pub(super) fn paste_into(board: Entity<Board>) -> impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static {
    move |item, _, cx| {
        let mut text = false;
        let mut items = Vec::new();
        for entry in item.entries() {
            match entry {
                ClipboardEntry::Image(image) => items.push(Attach::Bytes(image.bytes.clone())),
                ClipboardEntry::ExternalPaths(paths) => items.extend(paths.paths().iter().cloned().map(Attach::File)),
                ClipboardEntry::String(_) => text = true,
            }
        }
        let Some(target) = board.read(cx).mark_target().filter(|_| !items.is_empty()) else { return false };
        board.update(cx, |board, cx| board.attach(target, items, cx));
        !text
    }
}

impl Card {
    /// Whether the projection is the open `mark`'s list as it is.
    pub(super) fn kept_follows(&self, mark: Option<&UserPin>) -> bool {
        match mark {
            Some(mark) => {
                self.kept.mark.as_deref() == Some(&*mark.id)
                    && self.kept.items.iter().map(|item| &*item.name).eq(mark.media.iter().map(String::as_str))
            }
            None => self.kept.mark.is_none(),
        }
    }

    /// Made again for the open mark (its id and list), `None` for none: its pictures are wanted, and those the window
    /// draws no more leave it.
    pub(super) fn follow_kept(&mut self, mark: Option<(Rc<str>, Vec<String>)>, window: &Window, cx: &mut Context<Self>) {
        self.kept = mark.map_or_else(Kept::default, |(id, names)| {
            let items = names.iter().map(|name| Item { name: name.as_str().into(), clip: media::is_clip(name) });
            Kept { mark: Some(id), items: items.collect() }
        });
        let (view, at) = (cx.entity_id(), window.window_handle().window_id());
        let names = self.kept.items.iter().map(|item| item.name.clone()).collect();
        let gone = self.pictures.update(cx, |pictures, cx| pictures.want(view, at, names, cx));
        self.stale.extend(gone);
    }

    fn small(&self, item: &Item, cx: &App) -> Option<Arc<RenderImage>> {
        self.pictures.read(cx).get(&item.name)
    }

    /// The page of the open mark's media that shows: the one picked, else the first.
    pub(super) fn mark_page(&self) -> usize {
        self.kept.items.iter().position(|item| Some(&item.name) == self.mark_shown.as_ref()).unwrap_or(0)
    }

    pub(super) fn show_media(&mut self, at: usize) {
        self.mark_shown = self.kept.items.get(at).map(|item| item.name.clone());
    }

    fn shown_item(&self) -> Option<&Item> {
        self.kept.items.get(self.mark_page())
    }

    pub(super) fn media_count(&self) -> usize {
        self.kept.items.len()
    }

    /// The open mark's clip due on its card, by its name.
    pub(super) fn mark_clip(&self) -> Option<Rc<str>> {
        self.shown_item().filter(|item| item.clip).map(|item| item.name.clone())
    }

    /// The shown picture or clip across the card's top, paged through the media; a right click on it offers REMOVE when
    /// `editable`.
    pub(super) fn mark_picture(&self, mark: &UserPin, editable: bool, cx: &Context<Self>) -> Option<Pager> {
        let item = self.shown_item()?;
        let layer = self.layer(item, !self.lightbox.open, || self.small(item, cx).map(|small| fill(img(small), "mark-small")));
        let picture = div().id("mark-picture").h(px(PICTURE)).flex_none().cursor_pointer().child(framed(
            ("mark-pictures", mark.created as usize),
            layer,
            (CARD_WIDTH - 2., PICTURE),
            cx,
        ));
        let open = control(picture, Aria::Button, t(cx, key::MAP_MEDIA), cx)
            .on_press(cx.listener(|card, _, window, cx| card.open_lightbox(window, cx)));
        let open = match editable {
            true => self.removable(mark, item.name.clone(), open, cx).into_any_element(),
            false => open.into_any_element(),
        };
        Some(self.pages("mark-pages", self.mark_page(), self.media_count(), Self::show_media, cx).child(open))
    }

    /// A thumb per picture or clip, to show it (when `editable`, a right click offers REMOVE), then ADD MEDIA.
    pub(super) fn mark_strip(&self, mark: &UserPin, editable: bool, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let add = editable.then(|| self.add_media(self.kept.items.is_empty(), cx));
        let thumbs = self.kept.items.iter().enumerate().map(|(index, item)| self.thumb(mark, index, item, editable, cx));
        h_flex().flex_wrap().gap(tk.u(1.5)).children(thumbs).children(add)
    }

    /// ADD MEDIA: a plus tile as big as a thumb after the thumbs; with none yet, wide and in words.
    fn add_media(&self, empty: bool, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let name = t(cx, key::MAP_ADD_MEDIA);
        let tile = pressable("mark-add-media", name.clone(), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .keeps_focus()
            .gap(tk.u(1.5))
            .child(icon(Icon::Plus.path(), 12., tk.color.text_3))
            .on_press(cx.listener(|card, _, _, cx| card.pick(cx)));
        match empty {
            true => tile.flex_1().child(text(Text::Label, name, cx).whitespace_nowrap()),
            false => tile.w(px(THUMB.0)).h(px(THUMB.1)),
        }
    }

    /// `area` with REMOVE at a right click: the media leaves the pin, its file stays.
    fn removable(&self, mark: &UserPin, name: Rc<str>, area: Stateful<Div>, cx: &Context<Self>) -> ContextMenu {
        let (board, id) = (self.board.downgrade(), mark.id.clone());
        ContextMenu::new(t(cx, key::MAP_MEDIA), area, move |cx: &App| {
            [MenuItem::new(t(cx, key::MAP_MEDIA_REMOVE)).danger().on_pick_in(&board, move |board, _, cx| board.detach(&id, &name, cx))]
        })
    }

    /// The open mark's shown picture full size, or its clip, over the whole map, paged through the media.
    pub(super) fn mark_lightbox(&self, board: &Board, cx: &Context<Self>) -> Option<AnyElement> {
        let mark = board.open_mark().filter(|_| self.lightbox.open)?;
        let item = self.shown_item()?;
        let full = || Some(fill(img(media::path(&self.media_dir, &item.name)), "mark-full"));
        // Its own cache: the full picture goes once the lightbox closes.
        let shown = framed(("mark-full-pictures", mark.created as usize), self.layer(item, true, full), self.lightbox_size(), cx);
        Some(self.lightbox_frame(shown, self.mark_page(), self.media_count(), None, Self::show_media, cx))
    }

    /// A clip while it plays here (`here`), else `picture`'s.
    fn layer(&self, item: &Item, here: bool, picture: impl FnOnce() -> Option<AnyElement>) -> Option<AnyElement> {
        match &self.clip {
            Some(clip) if here && matches!(&clip.playing, Playing::Kept(name) if *name == item.name) => {
                Some(clip.view.clone().into_any_element())
            }
            _ if item.clip => None,
            _ => picture(),
        }
    }

    fn thumb(&self, mark: &UserPin, index: usize, item: &Item, editable: bool, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (name, picked) = (item.name.clone(), self.shown_item().is_some_and(|shown| shown.name == item.name));
        let content = match (self.small(item, cx), item.clip) {
            (_, true) => h_flex().size_full().justify_center().child(icon(Icon::Play.path(), 12., tk.color.text_3)).into_any_element(),
            (Some(small), _) => fill(img(small), ("mark-thumb-media", index)),
            (None, _) => div().into_any_element(),
        };
        let thumb = div()
            .id(("mark-thumb", index))
            .relative()
            .w(px(THUMB.0))
            .h(px(THUMB.1))
            .overflow_hidden()
            .cursor_pointer()
            .rounded(tk.radius(Radius::Sm))
            .bg(tk.color.sunken)
            .border_1()
            .border_color(if picked { tk.color.accent.base } else { tk.color.stroke_2 })
            .child(content);
        let shown = name.clone();
        let thumb = control(thumb, Aria::Button, name.to_string(), cx).on_press(cx.listener(move |card, _, _, cx| {
            card.mark_shown = Some(shown.clone());
            cx.notify();
        }));
        match editable {
            true => self.removable(mark, name, thumb, cx).into_any_element(),
            false => thumb.into_any_element(),
        }
    }

    /// The target is taken before the picker opens: what lands goes to the mark it was asked for.
    fn pick(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.board.read(cx).mark_target() else { return };
        let picked = ask_paths(Pick::Files, key::MAP_ADD_MEDIA, None, cx);
        let board = self.board.downgrade();
        cx.spawn(async move |_, cx| {
            let files = picked.await;
            if files.is_empty() {
                return;
            }
            board.update(cx, |board, cx| board.attach(target, files.into_iter().map(Attach::File).collect(), cx)).ok();
        })
        .detach();
    }
}

/// `layer` cut to `size` over the sunken stand-in; `id` keeps its pictures while drawn.
fn framed(id: (&'static str, usize), layer: Option<AnyElement>, size: (f32, f32), cx: &App) -> Div {
    let under = div().absolute().size_full().bg(tokens(cx).color.sunken).into_any_element();
    picture(id, under, layer, size)
}
