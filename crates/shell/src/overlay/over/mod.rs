//! The way over the game and back: in its frame, under Wine, or as Impulse's own window made a see-through layer over it.

pub(super) mod inside;
mod wine;

use std::time::Duration;

use anyhow::Result;
use foreground::Away;
use gpui_kit::{
    App, AsyncWindowContext, Context, Styled, WeakEntity, Window, WindowBackgroundAppearance, base::Root as Surface, transparent_black,
};
use overlay_window::{Area, Game, HWND, place};

use super::{Layer, Mode};
use crate::placement::{fill, put_back, reveal};

// GPUI switches fullscreen in a task of its own, and a game comes back from the taskbar soon: how often and how long to look.
const TICK: Duration = Duration::from_millis(8);
const TRIES: usize = 60;

/// `layer` updated with the task's window, Impulse's own. GPUI's `update_in` takes the window that drew the entity last:
/// `Glance`'s window reads the layer too, and has no `Surface` to see through.
pub(super) fn update_layer<R>(
    layer: &WeakEntity<Layer>,
    cx: &mut AsyncWindowContext,
    update: impl FnOnce(&mut Layer, &mut Window, &mut Context<Layer>) -> R,
) -> Result<R> {
    cx.update(|window, cx| layer.update(cx, |layer, cx| update(layer, window, cx)))?
}

/// Inside the game's frame where its canvas draws (`size`: the frame it draws in), else over the game.
pub(super) async fn enter(
    layer: &WeakEntity<Layer>,
    hwnd: HWND,
    game: HWND,
    size: Option<(u32, u32)>,
    cx: &mut AsyncWindowContext,
) -> Result<()> {
    // Now: it may minimize itself without the focus.
    let area = area(game, cx).await;
    if let Some(size) = size {
        layer.update(cx, |layer, _| layer.waiting = false)?;
        return inside::enter(layer, hwnd, game, size, cx).await;
    }
    if client::wine() {
        return wine::enter(layer, hwnd, cx).await;
    }
    // Asked before our window covers the game: it would change the answer.
    let exclusive = Game::at(game).is_ok_and(|game| game.exclusive() == Some(true));
    // The screen may take another size as it ends.
    let area = area.filter(|_| !exclusive);
    place::cloak(hwnd, true);
    // Fullscreen saves the window's rect for the way back, and a minimized or hidden one has none: put back on the way out.
    let away = foreground::restore(hwnd);
    update_layer(layer, cx, |layer, window, cx| {
        layer.exclusive = exclusive;
        layer.turn(Mode::Over { game, inside: false, away }, window, cx);
    })?;
    // Raised before GPUI's fullscreen, the layer's rect would be saved for the way back.
    fullscreen(true, cx).await?;
    if !owns_window(layer, game, cx)? {
        return leave(layer, hwnd, None, None, away, cx).await;
    }
    // A HUD without the input would look open while the keys go to the game.
    if !cover(hwnd, game, area) {
        log::warn!("the overlay did not get the input");
        return leave(layer, hwnd, Some(game), None, away, cx).await;
    }
    reveal(hwnd, cx).await
}

/// The window at `area` over the game, else over its whole monitor, with the input. `false`: Windows did not give it.
fn cover(hwnd: HWND, game: HWND, area: Option<Area>) -> bool {
    // First: the order goes by the window in front.
    let focused = place::focus(hwnd);
    let area = area.or_else(|| Some(place::monitor(game)?.area));
    if let Some(area) = area.filter(|_| focused) {
        place::over(hwnd, game, area);
        fill(hwnd, area);
    }
    focused
}

// A fullscreen transition yields long enough for the game to close.
fn owns_window(layer: &WeakEntity<Layer>, game: HWND, cx: &mut AsyncWindowContext) -> Result<bool> {
    let live = layer.read_with(cx, |layer, cx| layer.live(cx))?;
    Ok(live.is_some_and(|pid| foreground::owner(game) == pid))
}

/// `below` is the game or the window in front of it. After the game leaves, neither gets focus from us.
pub(super) async fn leave(
    layer: &WeakEntity<Layer>,
    hwnd: HWND,
    below: Option<HWND>,
    armed: Option<HWND>,
    away: Away,
    cx: &mut AsyncWindowContext,
) -> Result<()> {
    place::cloak(hwnd, true);
    place::behind(hwnd, below);
    update_layer(layer, cx, |layer, window, cx| {
        layer.exclusive = false;
        layer.turn(Mode::Window { armed }, window, cx);
        // The minimap needs the new foreground before the window is revealed.
        if armed.is_none() {
            layer.seen(below, window, cx);
        }
    })?;
    fullscreen(false, cx).await?;
    if armed.is_none()
        && let Some(game) = below
        && owns_window(layer, game, cx)?
    {
        place::give_back(game);
    }
    put_back(hwnd, away, cx).await
}

/// Over the game the window draws only the overlay. `Surface` paints the theme's background under the content.
pub(super) fn see_through(on: bool, window: &mut Window, cx: &mut App) {
    window.set_background_appearance(match on {
        true => WindowBackgroundAppearance::Transparent,
        false => WindowBackgroundAppearance::Opaque,
    });
    Surface::update(window, cx, |surface, _, cx| {
        surface.style().background = on.then(|| transparent_black().into());
        cx.notify();
    });
}

async fn area(game: HWND, cx: &AsyncWindowContext) -> Option<Area> {
    for _ in 0..TRIES {
        if let Some(area) = place::area(game) {
            return Some(area);
        }
        cx.background_executor().timer(TICK).await;
    }
    None
}

/// The largest window of the game.
pub(super) fn window_of(pid: u32) -> Option<HWND> {
    Game::of(pid).ok()?.window()
}

pub(super) async fn fullscreen(on: bool, cx: &mut AsyncWindowContext) -> Result<()> {
    for _ in 0..TRIES {
        if cx.update(|window, _| window.is_fullscreen())? == on {
            break;
        }
        cx.background_executor().timer(TICK).await;
    }
    Ok(())
}
