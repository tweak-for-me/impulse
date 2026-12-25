//! One window, never on the screen, with all the cards. Each goes out as a complete texture, into the game or over it.

use std::{cell::Cell, rc::Rc, time::Duration};

use anyhow::{Context as _, Result};
use gpui_kit::{
    App, AsyncApp, Bounds, Context, DevicePixels, Entity, IntoElement, MirrorFrame, Render, StyleRefinement, Window,
    WindowBackgroundAppearance, WindowHandle, WindowKind, WindowOptions, div, point, prelude::*, size, white,
};
use overlay_window::{Area, HWND, place};

use super::{
    Glance, KINDS, Kind, Route,
    card::{Card, fit},
};

type Crop = Bounds<DevicePixels>;

/// The side of a texture.
const LARGEST: u32 = 16384;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Slot {
    /// In the game's frame.
    pub place: Area,
    /// In the atlas.
    pub crop: Crop,
}

/// Which card is where, in the order of `KINDS`.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Layout {
    slots: [Option<Slot>; 4],
    /// The atlas on the screen.
    pub host: Area,
}

impl Layout {
    /// `places` in a frame of the size `frame`, the atlas at `origin` with `gap` pixels between the cards.
    pub fn pack(places: [Option<Area>; 4], frame: (u32, u32), origin: (i32, i32), gap: u32) -> Option<Self> {
        let mut host = Area { left: origin.0, top: origin.1, width: 0, height: 0 };
        let mut slots = [None; 4];
        for (slot, place) in slots.iter_mut().zip(places) {
            let Some(place) = place else { continue };
            let Area { width, height, .. } = place;
            if width == 0 || height == 0 || width.max(height) > LARGEST {
                return None;
            }
            let top = if host.height == 0 { 0 } else { host.height + gap };
            let pixels = |size: u32| DevicePixels(size as i32);
            let crop = Bounds::new(point(pixels(0), pixels(top)), size(pixels(width), pixels(height)));
            *slot = Some(Slot { place: fit(place, frame), crop });
            host.width = host.width.max(width);
            host.height = top + height;
        }
        (host.width > 0 && host.height <= LARGEST).then_some(Self { slots, host })
    }

    pub fn slots(&self) -> impl Iterator<Item = (usize, Slot)> {
        self.slots.into_iter().enumerate().filter_map(|(at, slot)| Some((at, slot?)))
    }

    fn at(&self) -> Vec<[i32; 2]> {
        self.slots().map(|(_, Slot { place, .. })| [place.left, place.top]).collect()
    }

    /// The cards only move.
    fn same_crops(&self, old: Option<Self>) -> bool {
        let crops = |layout: &Self| layout.slots.map(|slot| slot.map(|slot| slot.crop));
        old.is_some_and(|old| crops(&old) == crops(self))
    }
}

#[derive(Default)]
pub(super) struct Sheet {
    cards: [Option<(Crop, Entity<Card>)>; 4],
}

impl Sheet {
    pub fn set(&mut self, layout: Layout, window: &mut Window, cx: &mut Context<Self>, mut make: impl FnMut(Kind, &mut App) -> Card) {
        for ((slot, wanted), kind) in self.cards.iter_mut().zip(layout.slots).zip(KINDS) {
            if let Some(Slot { crop, .. }) = wanted {
                let (bounds, _) = slot.get_or_insert_with(|| {
                    let card = make(kind, cx);
                    (crop, cx.new(|_| card))
                });
                *bounds = crop;
            } else if let Some((_, card)) = slot.take() {
                card.update(cx, |card, cx| card.hide(window, cx));
            }
        }
        cx.notify();
    }
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let scale = window.scale_factor();
        div().relative().size_full().children(self.cards.iter().zip(KINDS).filter_map(|(slot, kind)| {
            let (rect, card) = slot.as_ref()?;
            let bounds = rect.to_pixels(scale);
            Some(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .overflow_hidden()
                    // The standalone minimap clears opaque white.
                    .when(kind == Kind::Minimap, |tile| tile.bg(white()))
                    .child(card.clone().cached(StyleRefinement::default().size_full())),
            )
        }))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Paused,
    Waiting,
    Copied,
    Sent,
    Failed,
}

pub(super) struct Atlas {
    pub window: WindowHandle<Sheet>,
    pub hwnd: HWND,
    pub route: Route,
    /// `None`: nothing is bound to go anywhere.
    layout: Option<Layout>,
    status: Rc<Cell<Status>>,
}

pub(super) fn options() -> WindowOptions {
    WindowOptions {
        titlebar: None,
        focus: false,
        show: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        // A toast's card is as tall as its tallest, the notes' as three: around them it is clear.
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    }
}

impl Atlas {
    pub async fn open(cx: &mut AsyncApp) -> Result<Self> {
        let window = cx.open_window(options(), |_, cx| cx.new(|_| Sheet::default())).await?;
        let Some(hwnd) = window.update(cx, |_, window, _| crate::hwnd(window))? else {
            window.update(cx, |_, window, _| window.remove_window())?;
            anyhow::bail!("the atlas has no window handle");
        };
        place::passive(hwnd, true);
        // Under Wine it is clear instead.
        if !place::cloak(hwnd, true) && !client::wine() {
            window.update(cx, |_, window, _| window.remove_window())?;
            anyhow::bail!("Windows did not cloak the atlas");
        }
        Ok(Self { window, hwnd, route: Route::Over, layout: None, status: Rc::new(Cell::new(Status::Paused)) })
    }

    pub fn failed(&self) -> bool {
        self.status.get() == Status::Failed
    }

    /// Where it goes was made anew: its frames have to be bound to that.
    pub fn unbind(&mut self) {
        self.layout = None;
    }

    #[cfg(test)]
    pub fn layout(&self) -> Option<Layout> {
        self.layout
    }

    /// Its first frame went out.
    pub fn sent(&self) -> bool {
        self.status.get() == Status::Sent
    }

    pub fn close(self, cx: &mut App) {
        self.window.update(cx, |_, window, _| window.remove_window()).ok();
    }
}

pub(super) async fn open(glance: &gpui_kit::WeakEntity<Glance>, cx: &mut AsyncApp) -> Result<()> {
    let atlas = match Atlas::open(cx).await {
        Ok(atlas) => atlas,
        Err(error) => return glance.update(cx, |glance, cx| glance.refuse(&error, cx)),
    };
    let window = atlas.window;
    let kept = glance.update(cx, |glance, _| glance.atlas = Some(atlas));
    if kept.is_err() {
        window.update(cx, |_, window, _| window.remove_window()).ok();
    }
    kept
}

impl Glance {
    /// Nothing shows, and the minimap's tiles stay warm: while the interactive HUD is up, or between two canvases.
    pub(super) fn pause_atlas(&mut self, cx: &mut App) -> Option<super::Call> {
        let atlas = self.atlas.as_ref()?;
        if atlas.status.get() == Status::Paused {
            return None;
        }
        self.withdraw(atlas, cx);
        let atlas = self.atlas.as_mut()?;
        atlas.layout = None;
        atlas.status.set(Status::Paused);
        atlas
            .window
            .update(cx, |sheet, window, cx| {
                for slot in &mut sheet.cards[1..] {
                    if let Some((_, card)) = slot.take() {
                        card.update(cx, |card, cx| card.hide(window, cx));
                    }
                }
            })
            .ok();
        Some(super::Call::Hide(atlas.hwnd))
    }

    pub(super) fn stop_atlas(&mut self, cx: &mut App) {
        if let Some(atlas) = self.atlas.take() {
            self.withdraw(&atlas, cx);
            atlas.close(cx);
        }
        self.over = None;
    }

    fn withdraw(&self, atlas: &Atlas, cx: &mut App) {
        atlas.window.update(cx, |_, window, _| window.mirror_frames(None)).ok();
        if let Some(over) = &self.over {
            over.borrow_mut().hide();
        }
        if let Some(layers) = self.in_game.read(cx).layers() {
            for (at, ..) in atlas.layout.iter().flat_map(Layout::slots) {
                layers.hide(KINDS[at].layer());
            }
        }
    }

    /// The next call to have `layout` shown on `route`.
    pub(super) fn next_atlas(&mut self, game: HWND, layout: Layout, route: Route, cx: &mut Context<Self>) -> Option<super::Call> {
        let Some(atlas) = &self.atlas else { return Some(super::Call::Open) };
        if route == Route::Over && self.over.as_ref().is_none_or(|over| over.borrow().game != game) {
            return match atlas.window.update(cx, |_, window, _| window.d3d11_device()).ok().flatten() {
                Some(device) => Some(super::Call::Cover { game, device }),
                None => {
                    self.refuse(&anyhow::anyhow!("the atlas has no GPU"), cx);
                    None
                }
            };
        }
        if (atlas.route, atlas.layout) != (route, Some(layout)) {
            return Some(super::Call::Pack { game, hwnd: atlas.hwnd, layout, route });
        }
        // The panes stay over the game until they are in it.
        if route == Route::Game && atlas.sent() {
            self.over = None;
        }
        None
    }

    pub(super) fn bind(&mut self, layout: Layout, route: Route, cx: &mut Context<Self>) -> Result<()> {
        let atlas = self.atlas.as_mut().context("the atlas closed")?;
        let was = std::mem::replace(&mut atlas.route, route);
        let old = atlas.layout.replace(layout);
        if was == route && layout.same_crops(old) {
            return match (route, &self.over) {
                (Route::Over, Some(over)) => over.borrow_mut().place(layout.at()),
                _ => {
                    let canvas = self.in_game.read(cx);
                    layout.slots().for_each(|(at, Slot { place, .. })| canvas.place(KINDS[at].layer(), (place.left, place.top)));
                    Ok(())
                }
            };
        }
        let status = Rc::new(Cell::new(Status::Waiting));
        atlas.status = status.clone();
        let regions: Vec<_> = layout.slots().map(|(_, slot)| slot.crop).collect();
        let mut send = self.sender(&layout, route, old, &status, cx)?;
        let atlas = self.atlas.as_ref().context("the atlas closed")?;
        let (maps, layer, rail) = (self.maps.clone(), self.layer.clone(), self.notes.read(cx).rail().clone());
        let (wake, count) = (self.wake.clone(), regions.len());
        let timeout = Rc::downgrade(&status);
        let supported = atlas.window.update(cx, |sheet, window, cx| {
            sheet.set(layout, window, cx, |kind, cx| Card::new(kind, maps.clone(), layer.clone(), rail.clone(), cx));
            window.mirror_regions(
                regions,
                Box::new(move |frames| {
                    if status.get() == Status::Failed {
                        return;
                    }
                    if status.get() == Status::Waiting {
                        status.set(Status::Copied);
                    }
                    let sent = if frames.len() == count { send(frames) } else { Err(anyhow::anyhow!("no copy of the cards")) };
                    if let Err(error) = sent {
                        log::warn!("the panes: {error}");
                        status.set(Status::Failed);
                        let _ = wake.unbounded_send(());
                    }
                }),
            )
        })?;
        if !supported {
            anyhow::bail!("the window cannot mirror regions");
        }
        cx.spawn(async move |glance, cx| {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            if let Some(status) = timeout.upgrade().filter(|status| status.get() == Status::Waiting) {
                status.set(Status::Failed);
                glance.read_with(cx, |glance, _| glance.wake()).ok();
            }
        })
        .detach();
        Ok(())
    }

    /// Takes a frame of every card to where `route` shows them. `old`: the layers of before.
    fn sender(&self, layout: &Layout, route: Route, old: Option<Layout>, status: &Rc<Cell<Status>>, cx: &App) -> Result<Send> {
        let (status, wake) = (status.clone(), self.wake.clone());
        // All layers share one veil. The call task resumes after the whole batch or replay.
        let first = move || {
            if status.get() == Status::Copied {
                status.set(Status::Sent);
                let _ = wake.unbounded_send(());
            }
        };
        if route == Route::Over {
            let over = self.over.as_ref().context("no window over the game")?;
            over.borrow_mut().aim(layout.at());
            let over = Rc::downgrade(over);
            return Ok(Box::new(move |frames| {
                if let Some(over) = over.upgrade() {
                    over.borrow_mut().show(frames)?;
                    first();
                }
                Ok(())
            }));
        }
        let canvas = self.in_game.read(cx);
        let layers = canvas.layers().context("the canvas closed")?;
        for (at, ..) in old.iter().flat_map(Layout::slots) {
            if layout.slots[at].is_none() {
                layers.hide(KINDS[at].layer());
            }
        }
        let outputs = layout.slots().map(|(at, Slot { place, .. })| {
            canvas.frames(KINDS[at].layer(), (place.left, place.top), first.clone()).context("the canvas closed")
        });
        let mut outputs = outputs.collect::<Result<Vec<_>>>()?;
        Ok(Box::new(move |frames| {
            outputs.iter_mut().zip(frames).for_each(|(send, frame)| send(*frame));
            Ok(())
        }))
    }
}

type Send = Box<dyn FnMut(&[MirrorFrame]) -> Result<()>>;

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: (u32, u32) = (1920, 1080);

    fn place(width: u32, height: u32) -> Area {
        Area { left: 20, top: 80, width, height }
    }

    #[test]
    fn crops_keep_layer_order_across_gaps_and_do_not_move_with_the_cards() {
        let mut places = [Some(place(401, 353)), None, Some(place(400, 161)), Some(place(410, 262))];
        let pack = |places, gap| Layout::pack(places, FRAME, (-1920, 0), gap).unwrap();
        let layout = pack(places, 0);
        assert_eq!(layout.host, Area { left: -1920, top: 0, width: 410, height: 776 });
        assert_eq!(layout.slots().map(|(at, _)| at).collect::<Vec<_>>(), [0, 2, 3]);
        for ((_, Slot { place, crop }), y) in layout.slots().zip([0, 353, 514]) {
            assert_eq!(crop.origin, point(0.into(), y.into()));
            assert_eq!(crop.size, size(DevicePixels(place.width as i32), DevicePixels(place.height as i32)));
            assert_eq!(crop.to_pixels(1.25).to_device_pixels(1.25), crop);
        }
        places[0].as_mut().unwrap().top += 31;
        assert!(pack(places, 0).same_crops(Some(layout)) && pack(places, 0) != layout);
        places[0] = None;
        assert!(!pack(places, 0).same_crops(Some(layout)));
        let tops = |gap| pack(places, gap).slots().map(|(_, slot)| slot.crop.origin.y.0).collect::<Vec<_>>();
        assert_eq!((tops(0), tops(10)), (vec![0, 161], vec![0, 171]));
    }

    #[test]
    fn empty_invalid_and_oversized_layouts_do_not_request_a_whole_frame() {
        assert!(Layout::pack([None; 4], FRAME, (0, 0), 0).is_none());
        for bad in [place(0, 5), place(4, 0), place(16385, 1), place(10, 4097), place(1, u32::MAX)] {
            assert!(Layout::pack([Some(bad); 4], FRAME, (0, 0), 0).is_none());
        }
    }
}
