//! The open pin's picture or clip full size, over the whole map.

use std::mem;

use gpui_kit::{AnyElement, App, Context, Div, FocusHandle, Hsla, IntoElement, Pixels, SharedString, Window, img, prelude::*};
use model::Map;
use tweak_ui::tokens;

use super::{Card, pages};
use crate::{
    map::{
        board::Board,
        pictures::{ASPECT, fill, picture, stand_in},
    },
    ui::{key, text::t},
};

const PADDING: f32 = 24.;

pub(super) struct Lightbox {
    pub(super) open: bool,
    /// Open, it has the keys (its pager's arrows), and gives them back to what had them.
    focus: FocusHandle,
    back: Option<FocusHandle>,
}

impl Lightbox {
    pub(super) fn new(cx: &App) -> Self {
        Self { open: false, focus: cx.focus_handle(), back: None }
    }
}

impl Card {
    pub(super) fn open_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.lightbox.back = window.focused(cx);
        self.lightbox.open = true;
        window.focus(&self.lightbox.focus, cx);
        cx.notify();
    }

    /// Shuts the lightbox and gives the keys back; false when it was not open.
    pub(super) fn close_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let open = mem::take(&mut self.lightbox.open);
        if open {
            if let Some(back) = self.lightbox.back.take() {
                window.focus(&back, cx);
            }
            cx.notify();
        }
        open
    }

    pub(super) fn lightbox_size(&self) -> (f32, f32) {
        let area = |side: Pixels| (f32::from(side) - PADDING * 2.).max(1.);
        let width = area(self.bounds.size.width).min(area(self.bounds.size.height) * ASPECT);
        (width, width / ASPECT)
    }

    /// The map's pin's clip or picture over the whole map, paged when it has both; a click anywhere but an arrow closes it.
    pub(super) fn pin_lightbox(&mut self, map: &Map, board: &Board, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let index = self.media_pin(board).filter(|&index| self.lightbox.open && pages(&map.pins[index]) > 0)?;
        let pin = &map.pins[index];
        let clip = self.clip.as_ref().map(|clip| clip.view.clone().into_any_element());
        // The preview is on disk already: it holds the place while the full size loads, or under the clip.
        let preview = pin.image.as_ref().map(|image| fill(img(image.preview.clone()), ("pin-media", index)));
        let top = clip.or_else(|| pin.image.as_ref().map(|image| fill(img(image.full.clone()), ("pin-full", index))));
        let under = stand_in(pin.group, map, board, &mut self.images, window, cx);
        let shown = picture(("pin-pictures", index), under, preview.into_iter().chain(top), self.lightbox_size());
        let count = pages(pin);
        let label = (count == 2).then(|| t(cx, if self.photo { key::MAP_PHOTO } else { key::MAP_VIDEO }));
        Some(self.lightbox_frame(shown, self.page_of(pin), count, label, |card, at| card.photo = at == 1, cx))
    }

    /// A picture or clip over the whole map, its pager's arrows at the sides; a click anywhere but an arrow closes it.
    pub(super) fn lightbox_frame(
        &self,
        shown: Div,
        at: usize,
        count: usize,
        label: Option<SharedString>,
        set: impl Fn(&mut Self, usize) + 'static,
        cx: &Context<Self>,
    ) -> AnyElement {
        let shut = cx.listener(|card, _, window, cx| {
            card.close_lightbox(window, cx);
        });
        self.pages("pin-lightbox", at, count, set, cx)
            .when_some(label, |pager, label| pager.label(label))
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(Hsla { a: 0.94, ..tokens(cx).stage.base })
            .cursor_pointer()
            .track_focus(&self.lightbox.focus)
            .child(shown)
            .on_click(shut)
            .into_any_element()
    }
}
