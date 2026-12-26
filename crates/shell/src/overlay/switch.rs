//! The one task that takes the window over the game and back: the asks run here, one at a time and in order. Window calls
//! on our own window run GPUI's callbacks at once, so they are made here, between updates.

use anyhow::Result;
use client::bindings::Global;
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{AsyncWindowContext, WeakEntity};
use overlay_window::{HWND, place};

use super::{
    Layer, Mode, Pressed,
    over::{enter, inside, leave, update_layer, window_of},
};

/// What the window is asked to do.
#[derive(Clone, Copy)]
pub(super) enum Ask {
    Toggle,
    /// Over the live game; nothing while over it.
    Enter,
    Leave,
    Foreground,
    /// The game went live, or the foreground watch started.
    Recheck,
    /// The game left: an overlay over it or armed for it goes, without the focus going to its window.
    Left,
    Extra(Global),
    /// Inside: Impulse's window was asked for (the taskbar, the tray).
    Shown,
    /// Inside: the game's frame has a new size.
    Refit,
    /// Inside: the canvas is gone.
    Lost,
}

pub(super) async fn switch(
    layer: WeakEntity<Layer>,
    hwnd: HWND,
    mut asked: mpsc::UnboundedReceiver<Ask>,
    cx: &mut AsyncWindowContext,
) -> Result<()> {
    while let Some(ask) = asked.next().await {
        answer(&layer, hwnd, ask, cx).await?;
        let front = foreground::window();
        update_layer(&layer, cx, |layer, window, cx| layer.seen(front, window, cx))?;
    }
    Ok(())
}

async fn answer(layer: &WeakEntity<Layer>, hwnd: HWND, ask: Ask, cx: &mut AsyncWindowContext) -> Result<()> {
    let (mode, live, size, off) = layer.read_with(cx, |layer, cx| {
        let in_game = layer.in_game.read(cx);
        (layer.mode, layer.live(cx), in_game.size(), in_game.off())
    })?;
    // Read here, not told by the ask: a foreground event may be late.
    let front = foreground::window();
    // The overlay goes over the live game only, never the desktop or another app.
    let of_live = |window: HWND| live.is_some_and(|pid| foreground::owner(window) == pid);
    match (mode, ask) {
        (_, Ask::Extra(global)) => layer.update(cx, |_, cx| cx.emit(Pressed(global))),
        // OFF: no ask brings the overlay, the tray's neither.
        (Mode::Window { .. }, Ask::Toggle | Ask::Enter) if off => Ok(()),
        (Mode::Window { armed }, Ask::Toggle | Ask::Enter) => {
            let in_front = front.filter(|&front| of_live(front));
            let armed = armed.filter(|&game| foreground::is_window(game) && of_live(game));
            let Some(game) = in_front.or(armed).or_else(|| live.and_then(window_of)) else { return Ok(()) };
            // From Impulse or the tray: the game comes forward under the layer.
            if in_front.is_none() {
                place::give_back(game);
            }
            enter(layer, hwnd, game, size, cx).await
        }
        (Mode::Window { armed: Some(_) }, Ask::Left) => disarm(layer, cx),
        (Mode::Window { armed: Some(game) }, Ask::Foreground) if !foreground::is_window(game) || !of_live(game) => disarm(layer, cx),
        (Mode::Window { armed: Some(game) }, Ask::Foreground) if front == Some(game) => enter(layer, hwnd, game, size, cx).await,
        // A loss asked before an earlier leave finds another mode and is dropped.
        (Mode::Over { game, inside: true, away }, Ask::Toggle | Ask::Leave | Ask::Lost | Ask::Left) => {
            inside::leave(layer, hwnd, game, Some(away), cx).await
        }
        // A focus taken by our own calls is no ask.
        (Mode::Over { game, inside: true, .. }, Ask::Shown) if front == Some(hwnd) => inside::leave(layer, hwnd, game, None, cx).await,
        (Mode::Over { game, inside: true, .. }, Ask::Refit) => {
            inside::fit(hwnd, game, size);
            Ok(())
        }
        (Mode::Over { game, inside: false, away }, Ask::Toggle | Ask::Leave) => {
            leave(layer, hwnd, of_live(game).then_some(game), None, away, cx).await
        }
        (Mode::Over { inside: false, away, .. }, Ask::Left) => leave(layer, hwnd, None, None, away, cx).await,
        (Mode::Over { game, inside: false, away }, Ask::Foreground) => {
            let Some(front) = front.filter(|&front| front != hwnd) else { return Ok(()) };
            let (below, armed) = match front {
                _ if !of_live(game) => (None, None),
                // Alt-Tab to the game itself: back to it, as with the hotkey.
                front if front == game => (Some(game), None),
                front => (Some(front), Some(game)),
            };
            leave(layer, hwnd, below, armed, away, cx).await
        }
        _ => Ok(()),
    }
}

fn disarm(layer: &WeakEntity<Layer>, cx: &mut AsyncWindowContext) -> Result<()> {
    layer.update(cx, |layer, cx| layer.set(Mode::Window { armed: None }, cx))
}
