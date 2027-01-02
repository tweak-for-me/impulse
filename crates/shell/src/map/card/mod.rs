//! Over the map: the selected pin's card or the user's own pin's, and the pin's picture or clip full size.
//! A view of its own: what moves on the map does not rebuild it.

mod clip;
mod lightbox;
mod mark;
mod media;
mod parts;
mod pin;

use std::{mem, path::PathBuf, rc::Rc, sync::Arc};

use gpui_kit::{
    Bounds, Context, Entity, IntoElement, Pixels, Render, RenderImage, Task, Window, WindowVisibility, canvas, div, prelude::*,
};
use model::Pin;
use tweak_ui::widgets::{Pager, pager};
use video::ID3D11Device;

use super::{
    board::{Board, BoardEvent},
    markers::Images,
    pictures::KeptPictures,
};
use crate::{
    Load,
    ui::{
        Look,
        art::drop_images,
        key, redraw_on,
        text::{Texts, t},
    },
};
use clip::{ClipView, Source};
use lightbox::Lightbox;
use mark::Form;
use parts::Confirm;
use pin::Details;

// The card's picture, 16:9 across it.
const PICTURE: f32 = 190.;

/// The selected pin's clip or the open mark's, on the card or in the lightbox, with what it was started for.
struct Clip {
    playing: Playing,
    // The window's GPU: after the device is lost and made again, the clip starts again on the new one.
    device: ID3D11Device,
    view: Entity<ClipView>,
}

#[derive(PartialEq)]
enum Playing {
    Pin(usize),
    /// A `map::media` name.
    Kept(Rc<str>),
}

pub struct Card {
    board: Entity<Board>,
    video_dir: PathBuf,
    media_dir: PathBuf,
    pictures: Entity<KeptPictures>,
    // Which of the open mark's media the card shows, by name; else its first.
    mark_shown: Option<Rc<str>>,
    kept: media::Kept,
    lightbox: Lightbox,
    // A map pin with both: the card and the lightbox show its picture, not its clip.
    photo: bool,
    // An action pressed once that waits for the second press.
    confirm: Option<Confirm>,
    near_open: bool,
    copied: Option<Task<()>>,
    form: Form,
    clip: Option<Clip>,
    details: Details,
    images: Images,
    // Images to drop from the atlas when the card is next drawn.
    stale: Vec<Arc<RenderImage>>,
    // As last laid out: the map's, which the card spans and the lightbox fills.
    bounds: Bounds<Pixels>,
}

impl Card {
    pub fn new(
        board: Entity<Board>,
        pictures: Entity<KeptPictures>,
        video_dir: PathBuf,
        media_dir: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let form = Form::new(&board, window, cx);
        redraw_on(&[&board, &pictures], cx);
        cx.observe_window_visibility(window, Self::visibility_changed).detach();
        let view = cx.entity_id();
        cx.on_release(move |card: &mut Self, cx| card.pictures.update(cx, |pictures, cx| pictures.release(view, cx))).detach();
        cx.observe_global::<Look>(|card, _| card.stale.extend(card.images.clear())).detach();
        cx.observe_global::<Texts>(|card, cx| {
            card.details = Details::of(card.board.read(cx), cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&board, window, Self::board_event).detach();
        Self {
            board,
            video_dir,
            media_dir,
            pictures,
            mark_shown: None,
            kept: media::Kept::default(),
            lightbox: Lightbox::new(cx),
            photo: false,
            confirm: None,
            near_open: false,
            copied: None,
            form,
            clip: None,
            details: Details::default(),
            images: Images::default(),
            stale: Vec::new(),
            bounds: Bounds::default(),
        }
    }

    /// Hidden, the clip would keep the GPU and wake for frames nothing draws; shown, `render` starts it again.
    fn visibility_changed(&mut self, visibility: WindowVisibility, _: &mut Window, cx: &mut Context<Self>) {
        match visibility {
            WindowVisibility::Hidden => self.clip = None,
            WindowVisibility::Visible => cx.notify(),
        }
    }

    fn board_event(&mut self, board: &Entity<Board>, event: &BoardEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event, BoardEvent::Selected | BoardEvent::Installed { .. }) {
            self.copied = None;
        }
        match event {
            // Pin indexes may point elsewhere in a fresher copy; the open pin stays, found by id.
            BoardEvent::Installed { .. } => {
                self.form.dismiss(window, cx);
                self.close_lightbox(window, cx);
                (self.confirm, self.clip) = (None, None);
                self.details = Details::of(board.read(cx), cx);
                self.stale.extend(self.images.clear());
                // A mended tie changes a drawn pin's coordinates: the old ones, left here, would move it as the card closes.
                self.fill_axes(window, cx);
            }
            BoardEvent::Selected => {
                self.form.dismiss(window, cx);
                self.close_lightbox(window, cx);
                (self.confirm, self.mark_shown, self.photo) = (None, None, false);
                self.details = Details::of(board.read(cx), cx);
                self.fill_mark(board, window, cx);
            }
            BoardEvent::MarkAdded => self.form.rename(window, cx),
            BoardEvent::MarkMoved => self.refill_mark(window, cx),
            BoardEvent::Filtered => self.details = Details::of(board.read(cx), cx),
            _ => {}
        }
    }

    /// Escape: the lightbox; false when it was not open.
    pub fn close_top(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.close_lightbox(window, cx)
    }

    /// The map's key for the next or the previous of the open card's media (a pin's video and picture, a mark's list).
    pub fn turn(&mut self, forward: bool, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let (at, count, of_map) = match (&board.map, self.media_pin(board)) {
            (Load::Ready(map), Some(index)) => (self.page_of(&map.pins[index]), pages(&map.pins[index]), true),
            _ if board.open_mark().is_some() => (self.mark_page(), self.media_count(), false),
            _ => return,
        };
        if count < 2 {
            return;
        }
        let to = if forward { (at + 1) % count } else { (at + count - 1) % count };
        if of_map {
            self.photo = to == 1;
        } else {
            self.show_media(to);
        }
        cx.notify();
    }

    /// The map's pin whose picture and clip the card shows: the open one, or the original of the user's pin with none.
    fn media_pin(&self, board: &Board) -> Option<usize> {
        board.selected().or_else(|| self.details.original.filter(|_| board.open_mark().is_some_and(|mark| mark.media_from().is_some())))
    }

    /// The page of a map pin that shows: its video (0) or, when it has both and the picture is asked for, its picture (1).
    fn page_of(&self, pin: &Pin) -> usize {
        usize::from(self.photo && pages(pin) == 2)
    }

    /// A pager over the card's media, page `at` of `count`; `set` shows the page asked for.
    fn pages(&self, id: &'static str, at: usize, count: usize, set: impl Fn(&mut Self, usize) + 'static, cx: &Context<Self>) -> Pager {
        let card = cx.weak_entity();
        pager(id, t(cx, key::MAP_MEDIA), at, count).on_page(move |at, _, cx| {
            card.update(cx, |card, cx| {
                set(card, at);
                cx.notify();
            })
            .ok();
        })
    }

    /// What its fields hold goes to the map.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.form.dismiss(window, cx);
        self.place_mark(window, cx);
        self.close_lightbox(window, cx);
        self.confirm = None;
    }

    pub fn release(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clip = None;
        self.stale.extend(self.images.clear());
        self.follow_kept(None, window, cx);
        drop_images(self.stale.drain(..), window);
    }

    /// The clip due on screen, on the card or in the lightbox, and the window's GPU it plays on.
    fn clip_due(&self, board: &Board, window: &Window) -> Option<(Playing, ID3D11Device)> {
        let playing = match (&board.map, self.media_pin(board)) {
            (Load::Ready(map), Some(index)) => {
                let pin = &map.pins[index];
                (pin.video.is_some() && self.page_of(pin) == 0).then_some(Playing::Pin(index))
            }
            _ => board.open_mark().and_then(|_| self.mark_clip()).map(Playing::Kept),
        };
        playing.zip(window.d3d11_device())
    }

    /// Starts the clip `due`; the one it replaces stops.
    fn play(&mut self, due: Option<(Playing, ID3D11Device)>, cx: &mut Context<Self>) {
        self.clip = due.and_then(|(playing, device)| {
            let source = match &playing {
                Playing::Pin(pin) => {
                    let Load::Ready(map) = &self.board.read(cx).map else { return None };
                    Source::Cached { dir: self.video_dir.clone(), url: map.pins[*pin].video.clone()? }
                }
                Playing::Kept(name) => Source::File(client::map::media::path(&self.media_dir, name)),
            };
            let view = cx.new(|cx| ClipView::new(source, device.clone(), cx));
            Some(Clip { playing, device, view })
        });
    }
}

/// How many pages a map pin's media make: its video and its picture.
fn pages(pin: &Pin) -> usize {
    usize::from(pin.video.is_some()) + usize::from(pin.image.is_some())
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let board = self.board.clone();
        let open = board.read(cx).open_mark();
        if !self.kept_follows(open) {
            let mark = open.map(|mark| (mark.id.clone(), mark.media.clone()));
            self.follow_kept(mark, window, cx);
        }
        drop_images(self.stale.drain(..), window);
        let due = self.clip_due(board.read(cx), window);
        if due.as_ref().map(|(playing, device)| (playing, device)) != self.clip.as_ref().map(|clip| (&clip.playing, &clip.device)) {
            self.play(due, cx);
        }
        let board = board.read(cx);
        // Its size is known once laid out: a change takes one more frame.
        let view = cx.entity();
        let measure = canvas(
            move |bounds, window, cx| {
                if view.update(cx, |card, _| mem::replace(&mut card.bounds, bounds) != bounds) {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let root = div().relative().size_full().child(measure);
        let Load::Ready(map) = &board.map else { return root };
        let pin = self.pin_card(map, board, window, cx);
        let lightbox = self.pin_lightbox(map, board, window, cx).or_else(|| self.mark_lightbox(board, cx));
        root.children(pin).children(self.mark_card(map, board, window, cx)).children(lightbox)
    }
}
