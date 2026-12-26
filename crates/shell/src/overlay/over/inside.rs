//! The HUD inside the game's frame (the IN-GAME mode): Impulse's window, cloaked and never in front, takes the size the
//! overlay draws in and is mirrored into the canvas as its input layer. The game keeps the focus: the mouse the overlay
//! takes over it is posted to the window, the keys come from our hook (`Input`) as keystrokes.

use anyhow::Result;
use foreground::Away;
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{AsyncWindowContext, Modifiers, WeakEntity};
use model::CanvasEvent;
use overlay_window::{Area, HWND, place};

use crate::{
    input::HudKey,
    overlay::{
        Ask, Layer, Mode, fullscreen,
        in_game::{HUD_LAYER, InGameEvent},
        update_layer,
    },
    placement::{fill, put_back},
};

impl Layer {
    pub(in crate::overlay) fn is_inside(&self) -> bool {
        matches!(self.mode, Mode::Over { inside: true, .. })
    }

    /// The game the HUD takes keys in, while it is inside and ready.
    fn typing_into(&self) -> Option<HWND> {
        match self.mode {
            Mode::Over { game, inside: true, .. } if self.typing => Some(game),
            _ => None,
        }
    }

    /// While inside: the HUD layer's mouse goes to the window; a new size or the canvas's end is an ask.
    pub(in crate::overlay) fn in_game_event(&mut self, event: InGameEvent) {
        if self.waiting {
            match event {
                // The size comes after `Ready`, maybe later: only with it can the overlay go in.
                InGameEvent::Canvas(CanvasEvent::Resized { .. }) => self.ask(Ask::Enter),
                // Asked before: it says why the overlay will not come.
                InGameEvent::Stalled => self.ask(Ask::Enter),
                InGameEvent::Gone | InGameEvent::Off => self.waiting = false,
                InGameEvent::Canvas(_) => {}
            }
        }
        if !self.is_inside() {
            return;
        }
        match event {
            InGameEvent::Canvas(CanvasEvent::Input { layer: HUD_LAYER, message, wparam, lparam }) => {
                if let Some(hwnd) = self.hwnd {
                    foreground::post_input(hwnd, message, wparam, lparam);
                }
            }
            InGameEvent::Canvas(CanvasEvent::Resized { .. }) => self.ask(Ask::Refit),
            InGameEvent::Gone => self.ask(Ask::Lost),
            InGameEvent::Canvas(_) | InGameEvent::Off | InGameEvent::Stalled => {}
        }
    }
}

pub(in crate::overlay) fn mirror(window: &gpui_kit::Window, mut send: Box<dyn FnMut(gpui_kit::MirrorFrame)>) {
    window.mirror_regions(
        Vec::new(),
        Box::new(move |frames| {
            if let [frame] = frames {
                send(*frame);
            }
        }),
    );
}

pub(super) async fn enter(layer: &WeakEntity<Layer>, hwnd: HWND, game: HWND, size: (u32, u32), cx: &mut AsyncWindowContext) -> Result<()> {
    place::cloak(hwnd, true);
    // Impulse's window is the HUD now, and its preview would show it.
    foreground::icon_in_previews(hwnd, true);
    // A hidden or minimized window neither draws nor turns fullscreen; it is put back on the way out.
    let away = foreground::restore(hwnd);
    update_layer(layer, cx, |layer, window, cx| {
        layer.exclusive = false;
        layer.turn(Mode::Over { game, inside: true, away }, window, cx);
    })?;
    // Frameless first: GPUI's switch saves the window's rect for the way back.
    fullscreen(true, cx).await?;
    fit(hwnd, game, Some(size));
    let drawn = update_layer(layer, cx, |layer, window, cx| {
        let in_game = layer.in_game.read(cx);
        let Some(layers) = in_game.layers() else { return false };
        // Before the first frame, so the layer is described with the input; the block waits for the layer.
        layers.interact(HUD_LAYER, true);
        layers.block(true);
        if let Some(frames) = in_game.frames(HUD_LAYER, (0, 0), || {}) {
            mirror(window, frames);
        }
        window.mirror_cursor(in_game.cursors(HUD_LAYER));
        window.refresh();
        layer.typing = true;
        layer.publish(cx);
        true
    })?;
    // The canvas went before the mode was set: nothing asks to leave.
    if !drawn {
        return leave(layer, hwnd, game, Some(away), cx).await;
    }
    // Outside the layer's update: its own observer hears this. GPUI's inputs draw the caret in an active window only.
    cx.update(|window, cx| window.hold_active(true, cx))
}

/// Out of the game's frame: put back as it was, behind the game, or in front where the user asked for it (`away`: `None`).
pub(in crate::overlay) async fn leave(
    layer: &WeakEntity<Layer>,
    hwnd: HWND,
    game: HWND,
    away: Option<Away>,
    cx: &mut AsyncWindowContext,
) -> Result<()> {
    update_layer(layer, cx, |layer, window, cx| {
        // First, so no key typed from now on lands in the window on its way out.
        layer.typing = false;
        window.mirror_frames(None);
        window.mirror_cursor(None);
        if let Some(layers) = layer.in_game.read(cx).layers() {
            layers.hide(HUD_LAYER);
            layers.block(false);
        }
        layer.turn(Mode::Window { armed: None }, window, cx);
        // The game keeps the focus unless the window was asked for: the HUD's minimap is due as the layer goes.
        if away.is_some() {
            layer.seen(Some(game), window, cx);
        }
    })?;
    // A capture or a question made inside ends here, as with any window going inactive.
    cx.update(|window, cx| window.hold_active(false, cx))?;
    fullscreen(false, cx).await?;
    foreground::icon_in_previews(hwnd, false);
    if away.is_some() {
        place::behind(hwnd, Some(game));
    }
    put_back(hwnd, away.unwrap_or(Away::Shown), cx).await
}

/// The keys our hook takes for the HUD, as keystrokes in the game's layout. Dispatched outside any entity's update:
/// the HUD's handlers read the layer.
pub(in crate::overlay) async fn type_keys(
    layer: WeakEntity<Layer>,
    mut keys: mpsc::UnboundedReceiver<HudKey>,
    cx: &mut AsyncWindowContext,
) -> Result<()> {
    while let Some(HudKey { vk, scan, held }) = keys.next().await {
        // A key queued before the HUD was ready or after it began to leave goes nowhere.
        let Some(game) = layer.read_with(cx, |layer, _| layer.typing_into())? else { continue };
        let modifiers = Modifiers { control: held.control, alt: held.alt, shift: held.shift, ..Modifiers::default() };
        let keystroke =
            gpui_platform_windows::keystroke_in(vk.into(), scan, modifiers, foreground::key_state(held), foreground::layout(game));
        let Some(keystroke) = keystroke else { continue };
        cx.update(|window, cx| window.dispatch_keystroke(keystroke, cx))?;
    }
    Ok(())
}

/// The game's client area on the screen, with the size the overlay draws in once known: a game may draw another than its
/// window's.
pub(in crate::overlay) fn frame(game: HWND, size: Option<(u32, u32)>) -> Option<Area> {
    let area = place::area(game)?;
    Some(size.map_or(area, |(width, height)| Area { width, height, ..area }))
}

/// The window at the game's frame, right behind the game.
pub(in crate::overlay) fn fit(hwnd: HWND, game: HWND, size: Option<(u32, u32)>) {
    let Some(area) = frame(game, size) else { return };
    place::behind(hwnd, Some(game));
    fill(hwnd, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_typed_in_the_game_is_named_as_gpui_names_it_and_a_modifier_is_no_key() {
        let key = |vk: u16| {
            gpui_platform_windows::keystroke_in(vk, 0, Modifiers::default(), [0; 256], foreground::layout(HWND::default()))
                .map(|stroke| stroke.key)
        };
        assert_eq!((key(0x0D).as_deref(), key(0x7B).as_deref()), (Some("enter"), Some("f12")));
        // Sided too: the hook reports them so.
        for vk in [0x10, 0xA0, 0xA1, 0x11, 0xA2, 0xA3, 0x12, 0xA4, 0xA5, 0x5B, 0x5C, 0x14, 0xE7] {
            assert_eq!(key(vk), None, "{vk:#x}");
        }
    }
}
