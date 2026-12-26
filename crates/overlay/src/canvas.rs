//! A `Canvas` made of the SDK's overlay.

use std::{
    cell::RefCell,
    collections::BTreeMap,
    mem,
    sync::mpsc::{Sender, channel},
    time::Instant,
};

use anyhow::{Context, Result, anyhow};
use futures::{
    StreamExt,
    channel::mpsc::{UnboundedSender, unbounded},
};
use model::{Canvas, CanvasEvent, Cursor, Failure, FailureKind, Layers, Rect, Texture};
use overlay_sdk::{Dll, Error, Event, Fence, InputEvent, Layer, Overlay, Shared};

/// Blocking. `load` brings the DLL into the game, once the game is ours alone.
pub fn inside(pid: u32, dll: &str, load: impl FnOnce() -> Result<()> + Send + 'static) -> Result<Canvas> {
    let (events, seen) = unbounded();
    let (answer, loaded) = channel();
    let load = {
        let answer = answer.clone();
        move || {
            let result = load();
            let done = result.is_ok();
            let _ = answer.send(result);
            done.then_some(()).ok_or("the DLL did not load")
        }
    };
    let overlay = Overlay::inside(pid, Dll::by(dll, load), teller(pid, events, answer)).context("start the overlay's thread")?;
    loaded.recv().context("the overlay's thread ended")??;
    Ok(Canvas { layers: Box::new(Shown { overlay, layers: RefCell::default() }), events: seen.boxed() })
}

/// Its own end ends `events`; one before the DLL loaded is the `answer`.
fn teller(pid: u32, events: UnboundedSender<CanvasEvent>, answer: Sender<Result<()>>) -> impl FnMut(Event) + Send + 'static {
    let (started, mut ready) = (Instant::now(), false);
    move |event| {
        let tell = |event| drop(events.unbounded_send(event));
        match event {
            Event::Frame { size: (width, height), .. } => {
                if !mem::replace(&mut ready, true) {
                    log::debug!("overlay: ours in process {pid} is ready in {} ms", started.elapsed().as_millis());
                    tell(CanvasEvent::Ready);
                }
                tell(CanvasEvent::Resized { width, height });
            }
            Event::Input { layer, event: InputEvent { message, wparam, lparam }, .. } => {
                tell(CanvasEvent::Input { layer: layer as u32, message, wparam: wparam as usize, lparam: lparam as isize });
            }
            Event::Closed(Err(error)) => {
                log::warn!("overlay: ours in process {pid} ended: {error}");
                let kind = if error == Error::Gone { FailureKind::GameExited } else { FailureKind::Refused };
                let _ = answer.send(Err(anyhow!(error).context(Failure::new(kind))));
            }
            Event::Interactive(_) | Event::Closed(Ok(())) => {}
        }
    }
}

struct Shown {
    overlay: Overlay,
    /// A higher one lies in front.
    layers: RefCell<BTreeMap<u32, Layer>>,
}

impl Shown {
    fn with(&self, layer: u32, act: impl FnOnce(&Layer)) {
        act(self.layers.borrow_mut().entry(layer).or_insert_with(|| {
            let layer = self.overlay.layer(layer as i32);
            layer.input(false);
            layer
        }));
    }
}

impl Layers for Shown {
    fn show(&self, layer: u32, Rect { x, y, .. }: Rect, Texture { handle, width, height, ready, .. }: Texture) {
        let ready = ready.map(|model::Fence { handle, value }| Fence { handle, value });
        let texture = overlay_sdk::Texture { shared: Shared { handle, width, height }, ready };
        self.with(layer, |layer| layer.show([x, y], texture));
    }

    fn hide(&self, layer: u32) {
        if let Some(layer) = self.layers.borrow().get(&layer) {
            layer.hide();
        }
    }

    fn interact(&self, layer: u32, on: bool) {
        self.with(layer, |layer| layer.input(on));
    }

    fn block(&self, on: bool) {
        self.overlay.interactive(on);
    }

    fn cursor(&self, layer: u32, cursor: Cursor) {
        self.with(layer, |layer| layer.cursor(shape(cursor)));
    }
}

fn shape(cursor: Cursor) -> overlay_sdk::Cursor {
    use overlay_sdk::Cursor as Shape;
    match cursor {
        Cursor::Arrow => Shape::Arrow,
        Cursor::Text => Shape::Text,
        Cursor::Cross => Shape::Cross,
        Cursor::Hand => Shape::Hand,
        Cursor::ResizeLeftRight => Shape::ResizeLeftRight,
        Cursor::ResizeUpDown => Shape::ResizeUpDown,
        Cursor::ResizeFalling => Shape::ResizeFalling,
        Cursor::ResizeRising => Shape::ResizeRising,
        Cursor::NotAllowed => Shape::NotAllowed,
    }
}
