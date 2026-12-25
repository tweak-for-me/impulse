//! The overlay under Wine: only in the game's frame. A window over the game gets no input and no transparency there.

use anyhow::Result;
use gpui_kit::{AsyncWindowContext, WeakEntity};
use overlay_window::{HWND, place};

use crate::overlay::{Layer, update_layer};

/// Asked before the canvas is ready: it enters once it is, a second ask drops the wait. A canvas that will not come
/// (a Vulkan game: the overlay hooks D3D) is said in Impulse's window, brought forward.
pub(super) async fn enter(layer: &WeakEntity<Layer>, hwnd: HWND, cx: &mut AsyncWindowContext) -> Result<()> {
    if layer.read_with(cx, |layer, cx| layer.in_game.read(cx).stalled())? {
        update_layer(layer, cx, |layer, window, cx| {
            layer.waiting = false;
            layer.unavailable.update(cx, |unavailable, cx| unavailable.show(window, cx));
        })?;
        topmost::open(hwnd);
        place::focus(hwnd);
        return Ok(());
    }
    let waiting = layer.update(cx, |layer, _| {
        layer.waiting = !layer.waiting;
        layer.waiting
    })?;
    log::debug!("overlay: the in-game canvas is not ready, waiting for it: {waiting}");
    Ok(())
}
