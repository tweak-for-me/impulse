//! The panes' window calls, made between updates: on our own window they run GPUI's callbacks at once.

use anyhow::Result;
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{AsyncApp, WeakEntity};
use topmost::Area;

use super::{
    Glance,
    popup::{fit, open},
};

pub(super) enum Call {
    Open(usize),
    /// The pane's window's frames go into `game` at the dock's screen `rect`, as a place in its client area.
    Mirror {
        pane: usize,
        game: isize,
        rect: Area,
    },
    /// Cloaked at `rect`, out of the topmost band: its frames reach the game.
    Embed {
        hwnd: isize,
        rect: Area,
    },
    Place {
        hwnd: isize,
        rect: Area,
        uncloak: bool,
    },
    Hide {
        hwnd: isize,
        uncloak: bool,
    },
}

pub(super) async fn calls(glance: WeakEntity<Glance>, mut woken: mpsc::UnboundedReceiver<()>, cx: &mut AsyncApp) -> Result<()> {
    while woken.next().await.is_some() {
        while woken.try_recv().is_ok() {}
        while let Some(call) = glance.update(cx, |glance, cx| glance.next(cx))? {
            make(&glance, call, cx).await?;
        }
    }
    Ok(())
}

async fn make(glance: &WeakEntity<Glance>, call: Call, cx: &mut AsyncApp) -> Result<()> {
    match call {
        Call::Open(pane) => return open_pane(glance, pane, cx).await,
        Call::Mirror { pane, game, rect } => {
            // The game is gone: the window stays topmost until the next change of what plays.
            let Some(area) = topmost::client_area(game) else { return Ok(()) };
            glance.update(cx, |glance, cx| glance.mirror(pane, fit(rect, area), cx))?;
        }
        Call::Embed { hwnd, rect } => {
            topmost::cloak(hwnd, true);
            topmost::show(hwnd, rect);
        }
        Call::Place { hwnd, rect, uncloak } => {
            topmost::place(hwnd, rect);
            if uncloak {
                topmost::cloak(hwnd, false);
            }
        }
        Call::Hide { hwnd, uncloak } => {
            topmost::hide(hwnd);
            if uncloak {
                topmost::cloak(hwnd, false);
            }
        }
    }
    Ok(())
}

async fn open_pane(glance: &WeakEntity<Glance>, pane: usize, cx: &mut AsyncApp) -> Result<()> {
    let (kind, maps, layer, rail) = glance.read_with(cx, |glance, cx| {
        let rail = glance.notes.read(cx).rail().clone();
        (glance.panes[pane].kind, glance.maps.clone(), glance.layer.clone(), rail)
    })?;
    let popup = open(kind, maps, layer, rail, cx).await?;
    let (hwnd, window) = (popup.hwnd, popup.window);
    // Before the first show, so it never takes the input.
    topmost::pass_through(hwnd);
    // The window opens a tick later: capture is read now, and the next pass closes it if no longer due.
    let hidden = glance.read_with(cx, |glance, _| glance.hidden);
    let kept = hidden.and_then(|hidden| {
        topmost::exclude_from_capture(hwnd, hidden);
        glance.update(cx, |glance, _| glance.panes[pane].popup = Some(popup))
    });
    if kept.is_err() {
        window.update(cx, |_, window, _| window.remove_window()).ok();
    }
    kept
}
