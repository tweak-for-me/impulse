//! A pin's clip: downloaded once (or on disk already), decoded on a thread of its own onto the window's GPU, each frame drawn when due.
//! A view of its own, paced by the clip's frames: a frame repaints the clip, not the map.

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use blocking::unblock;
use client::media;
use gpui_kit::{
    AnyElement, App, Bounds, Context, IntoElement, Pixels, Render, Task, Window, canvas, component::v_flex, div, prelude::*, px, size,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, text},
};
use video::{Frame, ID3D11Device, NoAv1Decoder, Playback};

use crate::ui::{art::Router, key, text::t};

// A stall is not caught up: the clip goes on from where it stopped.
const STEP: Duration = Duration::from_millis(100);
// The shortest wait between frames, and the wait while the decoder has none ready.
const POLL: Duration = Duration::from_millis(8);
// Microsoft's AV1 Video Extension in the Store: it adds the decoder `NoAv1Decoder` misses.
const AV1_EXTENSION: &str = "https://apps.microsoft.com/detail/9mvzqvxjbq9v";

pub struct ClipView {
    // The frame drawn, and the one taken to draw next. A frame dropped gives its texture back to the decoder.
    shown: Option<Frame>,
    next: Option<Frame>,
    // An AV1 clip Windows has no decoder for: it says which extension adds one.
    no_av1: bool,
    _play: Task<()>,
}

/// Where a clip is: a map pin's, through its cache folder, or a file on disk.
pub enum Source {
    Cached { dir: PathBuf, url: String },
    File(PathBuf),
}

impl ClipView {
    /// Plays `source`, decoded on `device`, the window's.
    pub fn new(source: Source, device: ID3D11Device, cx: &mut Context<Self>) -> Self {
        let registry = Router::registry(cx);
        let play = cx.spawn(async move |clip, cx| {
            let file = move || match source {
                Source::Cached { dir, url } => media::path(&dir, &url, &registry),
                Source::File(file) => Ok(file),
            };
            let mut playback = match unblock(move || Playback::start(&file()?, &device)).await {
                Ok(playback) => playback,
                Err(e) => {
                    log::warn!("pin clip not played: {e:#}");
                    if e.downcast_ref::<NoAv1Decoder>().is_some() {
                        let _ = clip.update(cx, |clip, cx| {
                            clip.no_av1 = true;
                            cx.notify();
                        });
                    }
                    return;
                }
            };
            let (mut played, mut last) = (Duration::ZERO, Instant::now());
            loop {
                let now = Instant::now();
                let elapsed = (now - last).min(STEP);
                last = now;
                if clip.update(cx, |clip, cx| clip.advance(&mut playback, &mut played, elapsed, cx)).is_err() {
                    return;
                }
                let wait = playback.next_due().map_or(POLL, |due| due.saturating_sub(played).max(POLL));
                cx.background_executor().timer(wait).await;
            }
        });
        Self { shown: None, next: None, no_av1: false, _play: play }
    }

    /// Plays on by `elapsed` and takes the frame due then, unless the last one taken is still to be drawn.
    fn advance(&mut self, playback: &mut Playback, played: &mut Duration, elapsed: Duration, cx: &mut Context<Self>) {
        if self.next.is_some() {
            return;
        }
        *played += elapsed;
        if let Some(frame) = playback.frame(*played) {
            self.next = Some(frame);
            cx.notify();
        }
    }
}

/// In the clip's place, over its preview: the extension that adds Windows' AV1 decoder, a press away.
fn no_av1(cx: &App) -> AnyElement {
    let tk = tokens(cx);
    // Occluded, the picture under it never takes a press begun here: it opens or closes the lightbox.
    let get = button("clip-get-av1", t(cx, key::MAP_VIDEO_GET_AV1), Variant::Soft, Role::Accent, Size::Sm, cx)
        .occlude()
        .on_press(|_, _, cx| cx.open_url(AV1_EXTENSION));
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap(tk.u(2.))
        .px(tk.u(6.))
        .bg(tk.color.sunken)
        .child(text(Text::Meta, t(cx, key::MAP_VIDEO_NO_AV1), cx).text_center().text_color(tk.color.text_2))
        .child(get)
        .into_any_element()
}

fn cover(bounds: Bounds<Pixels>, (width, height): (u32, u32)) -> Bounds<Pixels> {
    let (width, height) = (width as f32, height as f32);
    let scale = (f32::from(bounds.size.width) / width).max(f32::from(bounds.size.height) / height);
    Bounds::centered_at(bounds.center(), size(px(width * scale), px(height * scale)))
}

impl Render for ClipView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.no_av1 {
            return no_av1(cx);
        }
        if let Some(next) = self.next.take() {
            self.shown = Some(next);
        }
        let Some(frame) = &self.shown else { return div().into_any_element() };
        let (texture, frame_size) = (frame.texture.get().clone(), (frame.width, frame.height));
        // The box around clips it to its own bounds.
        canvas(|_, _, _| {}, move |bounds, _, window, _| window.paint_surface(cover(bounds, frame_size), texture))
            .size_full()
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::point;

    use super::*;

    #[test]
    fn a_frame_covers_its_box_centred() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(340.), px(190.)));
        let covered = cover(bounds, (1920, 1080));
        assert_eq!(covered.center(), bounds.center());
        assert_eq!(covered.size.width, px(340.));
        assert!(covered.size.height >= px(190.));
        let tall = cover(bounds, (100, 400));
        assert_eq!(tall.size.width, px(340.));
        assert_eq!(tall.size.height, px(1360.));
    }
}
