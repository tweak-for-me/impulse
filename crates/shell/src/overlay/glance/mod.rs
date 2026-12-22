//! The HUD over the game while Impulse is behind it: the minimap, the Nearby toast and the notes, each in a small window
//! of its own at its dock's place on the game's monitor. Shown while the game is in front: the minimap while its live
//! map is up, the toast while a pin is near, the notes while there are some (the first, once per run, that the overlay
//! is ready); gone with the run, the toast's and the notes' windows with them.
//!
//! In the IN-GAME mode, drawn inside the game's own frame when its canvas (`InGame`) is ready: each frame a window draws
//! is mirrored into the game as its layer, and once one got there the window cloaks. Otherwise a topmost window that
//! never takes the input.

mod popup;

use std::mem;

use anyhow::Result;
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{App, AsyncApp, Context, Entity, WeakEntity, px, size};
use model::CanvasEvent;
use popup::{Popup, fit, open};
use topmost::Area;

use super::{
    Layer, Playing,
    docks::{self, Docks, Spec},
    in_game::{GLANCE_LAYER, InGame, InGameEvent, NEARBY_LAYER, TOASTS_LAYER, TRACKING_LAYER},
    layout::{MINIMAP_DOCK, NEARBY_DOCK, TOASTS_DOCK, TRACKING_DOCK},
    notes::Notes,
};
use crate::{
    map::{LiveMap, Maps, Nearby},
    settings::Settings,
};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// A topmost window over the game.
    Topmost,
    /// Cloaked and out of the topmost band: its frames are drawn inside the game.
    InGame,
}

/// What a pane shows, at its dock's place, in a window and a layer of its own.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Minimap,
    Nearby,
    Tracking,
    Toasts,
}

impl Kind {
    fn dock(self) -> &'static Spec {
        match self {
            Kind::Minimap => &MINIMAP_DOCK,
            Kind::Nearby => &NEARBY_DOCK,
            Kind::Tracking => &TRACKING_DOCK,
            Kind::Toasts => &TOASTS_DOCK,
        }
    }

    /// It shows the live map: while its dock shows, the map follows the player.
    fn mapped(self) -> bool {
        matches!(self, Kind::Minimap | Kind::Nearby | Kind::Tracking)
    }

    fn layer(self) -> u32 {
        match self {
            Kind::Minimap => GLANCE_LAYER,
            Kind::Nearby => NEARBY_LAYER,
            Kind::Tracking => TRACKING_LAYER,
            Kind::Toasts => TOASTS_LAYER,
        }
    }
}

/// A window call to make between updates: on our own window it runs GPUI's callbacks at once.
enum Call {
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

struct Pane {
    kind: Kind,
    popup: Option<Popup>,
    // The game's client area may have moved or changed size: place the layer again.
    refit: bool,
}

impl Pane {
    fn new(kind: Kind) -> Self {
        Self { kind, popup: None, refit: false }
    }
}

pub(super) struct Glance {
    docks: Entity<Docks>,
    maps: Entity<Maps>,
    live: Entity<LiveMap>,
    nearby: Entity<Nearby>,
    notes: Entity<Notes>,
    // The toast's MARK FOUND key.
    layer: Entity<Layer>,
    playing: Playing,
    // The live map follows the player while the HUD could show, so it shows once they are placed again.
    following: bool,
    // From screen capture.
    hidden: bool,
    // The run is live and the overlay has not opened: the note that it is ready shows once the game is in front and the
    // overlay can go in as it would.
    greet: bool,
    panes: [Pane; 4],
    in_game: Entity<InGame>,
    wake: mpsc::UnboundedSender<()>,
}

impl Glance {
    pub fn new(
        layer: &Entity<Layer>,
        in_game: Entity<InGame>,
        docks: Entity<Docks>,
        maps: Entity<Maps>,
        notes: Entity<Notes>,
        settings: &Entity<Settings>,
        cx: &mut Context<Self>,
    ) -> Self {
        let live = maps.read(cx).live_map().clone();
        let nearby = live.read(cx).nearby().clone();
        cx.observe(settings, |glance, settings, cx| {
            let hidden = settings.read(cx).prefs().hide_from_capture;
            if hidden != glance.hidden {
                glance.set_hidden(hidden);
            }
        })
        .detach();
        let hidden = settings.read(cx).prefs().hide_from_capture;
        let (wake, woken) = mpsc::unbounded();
        cx.subscribe(layer, |glance, _, playing: &Playing, _| {
            match (glance.playing, playing) {
                (Playing::Idle, Playing::Away | Playing::Front(_)) => glance.greet = true,
                (_, Playing::Idle) => glance.greet = false,
                _ => {}
            }
            glance.playing = *playing;
            glance.refit();
            glance.wake();
        })
        .detach();
        // Opened, the overlay needs no note.
        cx.observe(layer, |glance, layer, cx| {
            if layer.read(cx).is_over() {
                glance.greet = false;
            }
            glance.wake();
        })
        .detach();
        // The live map comes up or goes after the game is in front; a toast, a dock or a note comes or goes.
        fn wakes<T: 'static>(entity: &Entity<T>, cx: &mut Context<Glance>) {
            cx.observe(entity, |glance, _, _| glance.wake()).detach();
        }
        let rail = notes.read(cx).rail().clone();
        wakes(&live, cx);
        wakes(&nearby, cx);
        wakes(&docks, cx);
        wakes(&rail, cx);
        cx.subscribe(&in_game, |glance, _, event: &InGameEvent, cx| {
            match event {
                // A new canvas mirrors anew; a gone one's frame callback draws nothing.
                InGameEvent::Gone => {
                    for at in 0..glance.panes.len() {
                        if let Some(popup) = &glance.panes[at].popup {
                            popup.delivered.set(false);
                        }
                        glance.unmirror(at, cx);
                    }
                }
                InGameEvent::Canvas(CanvasEvent::Ready) | InGameEvent::Off | InGameEvent::Stalled => {}
                InGameEvent::Canvas(CanvasEvent::Resized { .. }) => glance.refit(),
                InGameEvent::Canvas(CanvasEvent::Input { .. }) => return,
            }
            glance.wake();
        })
        .detach();
        // The app quits once its last window closes.
        cx.on_release(|glance, cx| glance.close(cx)).detach();
        // Detached: a window still opening when the glance goes is removed, and the loop ends with `wake`.
        cx.spawn(async move |glance, cx| {
            let _ = calls(glance, woken, cx).await;
        })
        .detach();
        Self {
            docks,
            maps,
            live,
            nearby,
            notes,
            layer: layer.clone(),
            playing: Playing::Idle,
            following: false,
            hidden,
            greet: false,
            panes: [Pane::new(Kind::Minimap), Pane::new(Kind::Nearby), Pane::new(Kind::Tracking), Pane::new(Kind::Toasts)],
            in_game,
            wake,
        }
    }

    /// The calls' task places the panes again.
    fn wake(&self) {
        let _ = self.wake.unbounded_send(());
    }

    fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
        for popup in self.panes.iter().filter_map(|pane| pane.popup.as_ref()) {
            topmost::exclude_from_capture(popup.hwnd, hidden);
        }
    }

    fn refit(&mut self) {
        for pane in &mut self.panes {
            pane.refit = true;
        }
    }

    /// Settles what an update can; the rest is the next window call. The mirror first, then the mode, the rect and the
    /// visibility together: a mode switch at the same rect goes through. A window stays topmost until a frame of it
    /// reached the game.
    fn next(&mut self, cx: &mut Context<Self>) -> Option<Call> {
        let game = match self.playing {
            Playing::Idle => {
                self.close(cx);
                return None;
            }
            Playing::Front(game) => Some(game),
            Playing::Away => None,
        };
        let (off, coming) = (self.in_game.read(cx).off(), self.in_game.read(cx).coming());
        if self.greet && game.is_some() && !off && !coming {
            self.greet = false;
            self.notes.update(cx, |notes, cx| notes.ready(cx));
        }
        let ready = self.live.read(cx).ready(cx) && !off;
        let docks = self.docks.read(cx);
        let due = self.panes.each_ref().map(|pane| match pane.kind.mapped() {
            true => ready && docks.is_shown(pane.kind.dock()),
            false => !off,
        });
        let follow = self.panes.iter().zip(due).any(|(pane, due)| due && pane.kind.mapped());
        // The open overlay shows the same docks.
        let shown = game.is_some() || self.layer.read(cx).is_over();
        self.follow(shown && follow, cx);
        (0..self.panes.len()).find_map(|at| self.next_of(at, game.filter(|_| due[at]), due[at], cx))
    }

    fn next_of(&mut self, at: usize, game: Option<isize>, due: bool, cx: &mut App) -> Option<Call> {
        let kind = self.panes[at].kind;
        let shows = match kind {
            Kind::Minimap => self.live.read(cx).placed(),
            Kind::Nearby => self.nearby.read(cx).popup().is_some(),
            Kind::Tracking => self.live.read(cx).tracks(cx),
            Kind::Toasts => !self.notes.read(cx).rail().read(cx).is_empty(),
        };
        let want = game.filter(|_| shows).and_then(|game| {
            let monitor = topmost::monitor_of(game)?;
            let screen = size(px(monitor.size.0 as f32 / monitor.scale), px(monitor.size.1 as f32 / monitor.scale));
            let bounds = docks::below_header(self.docks.read(cx).bounds(kind.dock(), screen)).to_device_pixels(monitor.scale);
            let (left, top) = (monitor.origin.0 + bounds.origin.x.0, monitor.origin.1 + bounds.origin.y.0);
            Some((Area { left, top, width: bounds.size.width.0, height: bounds.size.height.0 }, game))
        });
        let refit = mem::take(&mut self.panes[at].refit);
        let Some(popup) = &self.panes[at].popup else { return want.map(|_| Call::Open(at)) };
        // A toast's or the notes' window goes with them.
        if want.is_none() && kind != Kind::Minimap {
            self.close_pane(at, cx);
            return None;
        }
        let (window, hwnd, was, mirrored, delivered) = (popup.window, popup.hwnd, popup.placed, popup.mirrored, popup.delivered.get());
        let inside = want.filter(|_| self.in_game.read(cx).ready());
        match inside {
            Some((rect, game)) if refit || mirrored != Some(rect) => {
                if let Some(popup) = &mut self.panes[at].popup {
                    popup.mirrored = Some(rect);
                }
                return Some(Call::Mirror { pane: at, game, rect });
            }
            None if mirrored.is_some() => self.unmirror(at, cx),
            _ => {}
        }
        let mode = if inside.is_some() && delivered { Mode::InGame } else { Mode::Topmost };
        let now = want.map(|(rect, _)| (mode, rect));
        if was == now {
            return None;
        }
        if let Some(popup) = &mut self.panes[at].popup {
            popup.placed = now;
        }
        let uncloak = matches!(was, Some((Mode::InGame, _))) && mode != Mode::InGame;
        let Some((mode, rect)) = now else {
            // Its few tiles stay while the minimap is due again (the overlay closing): drawn from scratch, it blinks.
            if !(due && shows) {
                window.update(cx, |card, window, cx| card.hide(window, cx)).ok();
            }
            return Some(Call::Hide { hwnd, uncloak });
        };
        Some(match mode {
            Mode::InGame => Call::Embed { hwnd, rect },
            Mode::Topmost => Call::Place { hwnd, rect, uncloak },
        })
    }

    /// The pane's window's frames go into the game at `place`, a place in its client area.
    fn mirror(&mut self, at: usize, place: (i32, i32), cx: &mut App) {
        let Some(popup) = &self.panes[at].popup else { return };
        let (delivered, wake) = (popup.delivered.clone(), self.wake.clone());
        let first = move || {
            delivered.set(true);
            let _ = wake.unbounded_send(());
        };
        let Some(frames) = self.in_game.read(cx).frames(self.panes[at].kind.layer(), place, first) else { return };
        popup
            .window
            .update(cx, |_, window, _| {
                window.mirror_frames(Some(frames));
                // A first frame, so the layer shows or moves even when nothing else redraws.
                window.refresh();
            })
            .ok();
    }

    fn unmirror(&mut self, at: usize, cx: &mut App) {
        let pane = &mut self.panes[at];
        if let Some(popup) = &mut pane.popup {
            popup.mirrored = None;
            popup.window.update(cx, |_, window, _| window.mirror_frames(None)).ok();
        }
        if let Some(layers) = self.in_game.read(cx).layers() {
            layers.hide(pane.kind.layer());
        }
    }

    fn follow(&mut self, follow: bool, cx: &mut App) {
        if follow != self.following {
            self.following = follow;
            self.live.update(cx, |live, cx| live.set_shown(follow, cx));
        }
    }

    fn close(&mut self, cx: &mut App) {
        self.follow(false, cx);
        for at in 0..self.panes.len() {
            self.close_pane(at, cx);
        }
    }

    fn close_pane(&mut self, at: usize, cx: &mut App) {
        if self.panes[at].popup.is_none() {
            return;
        }
        self.unmirror(at, cx);
        if let Some(popup) = self.panes[at].popup.take() {
            popup.window.update(cx, |_, window, _| window.remove_window()).ok();
        }
    }
}

async fn calls(glance: WeakEntity<Glance>, mut woken: mpsc::UnboundedReceiver<()>, cx: &mut AsyncApp) -> Result<()> {
    while woken.next().await.is_some() {
        while woken.try_recv().is_ok() {}
        while let Some(call) = glance.update(cx, |glance, cx| glance.next(cx))? {
            match call {
                Call::Open(at) => {
                    let (kind, maps, layer, rail) = glance.read_with(cx, |glance, cx| {
                        let rail = glance.notes.read(cx).rail().clone();
                        (glance.panes[at].kind, glance.maps.clone(), glance.layer.clone(), rail)
                    })?;
                    let popup = open(kind, maps, layer, rail, cx).await?;
                    let (hwnd, window) = (popup.hwnd, popup.window);
                    // Before the first show, so it never takes the input.
                    topmost::pass_through(hwnd);
                    // The window opens a tick later: capture is read now, and the next pass closes it if no longer due.
                    let hidden = glance.read_with(cx, |glance, _| glance.hidden);
                    let kept = hidden.and_then(|hidden| {
                        topmost::exclude_from_capture(hwnd, hidden);
                        glance.update(cx, |glance, _| glance.panes[at].popup = Some(popup))
                    });
                    if kept.is_err() {
                        window.update(cx, |_, window, _| window.remove_window()).ok();
                    }
                    kept?;
                }
                Call::Mirror { pane, game, rect } => {
                    // The game is gone: the window stays topmost until the next change of what plays.
                    let Some(area) = topmost::client_area(game) else { continue };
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
        }
    }
    Ok(())
}
