//! Passive HUD panes while the game is in front: one window of ours off the screen draws them all, and they are shown in the game's
//! frame, or in a window over it where they cannot be.

mod atlas;
mod card;
mod over;
#[cfg(test)]
mod tests;

use std::{cell::RefCell, mem, pin::pin, rc::Rc, time::Duration};

use anyhow::Result;
use foreground::Away;
use futures::{
    StreamExt,
    channel::mpsc,
    future::{Either, select},
};
use gpui_kit::{App, AsyncApp, Bounds, Context, Entity, WeakEntity, point, px, size};
use model::CanvasEvent;
use overlay_window::{Area, HWND, ID3D11Device, place};

use super::{
    Layer, Playing,
    camera::{GameCamera, MenuChanged},
    cards::notes::Notes,
    docks::{self, Docks, Spec},
    in_game::{GLANCE_LAYER, InGame, InGameEvent, KEYS_LAYER, NEARBY_LAYER, TOASTS_LAYER, TRACKING_LAYER, WHEEL_LAYER},
    layout::{KEYS_DOCK, MINIMAP_DOCK, NEARBY_DOCK, TOASTS_DOCK, TRACKING_DOCK},
    over::inside,
    wheel_layout,
    world::WorldPins,
};
use crate::{
    map::{LiveMap, Maps, Nearby},
    placement::fill,
    settings::Settings,
};
use over::Over;

/// Where the panes are shown.
#[derive(Clone, Copy, PartialEq)]
enum Route {
    /// In the game's own frame.
    Game,
    Over,
}

const RETRY: Duration = Duration::from_secs(10);

const KINDS: [Kind; 6] = [Kind::Minimap, Kind::Nearby, Kind::Tracking, Kind::Toasts, Kind::Keys, Kind::Wheel];
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Minimap,
    Nearby,
    Tracking,
    Toasts,
    Keys,
    Wheel,
}

impl Kind {
    /// `None`: it stands at the crosshair.
    fn dock(self) -> Option<&'static Spec> {
        Some(match self {
            Kind::Minimap => &MINIMAP_DOCK,
            Kind::Nearby => &NEARBY_DOCK,
            Kind::Tracking => &TRACKING_DOCK,
            Kind::Toasts => &TOASTS_DOCK,
            Kind::Keys => &KEYS_DOCK,
            Kind::Wheel => return None,
        })
    }

    /// It shows the live map: while its dock shows, the map follows the player.
    fn mapped(self) -> bool {
        matches!(self, Kind::Minimap | Kind::Nearby | Kind::Tracking)
    }

    /// A note may be of what the user has to know.
    fn stays_in_menus(self) -> bool {
        self == Kind::Toasts
    }

    fn layer(self) -> u32 {
        match self {
            Kind::Minimap => GLANCE_LAYER,
            Kind::Nearby => NEARBY_LAYER,
            Kind::Tracking => TRACKING_LAYER,
            Kind::Toasts => TOASTS_LAYER,
            Kind::Keys => KEYS_LAYER,
            Kind::Wheel => WHEEL_LAYER,
        }
    }
}

/// A window call to make between updates: on our own window it runs GPUI's callbacks at once.
enum Call {
    /// The atlas.
    Open,
    /// The window over the game.
    Cover {
        game: HWND,
        device: ID3D11Device,
    },
    Capture(Rc<RefCell<Over>>),
    Pack {
        game: HWND,
        hwnd: HWND,
        layout: Box<atlas::Layout>,
        route: Route,
    },
    Hide(HWND),
}

pub(super) struct Glance {
    docks: Entity<Docks>,
    maps: Entity<Maps>,
    live: Entity<LiveMap>,
    nearby: Entity<Nearby>,
    notes: Entity<Notes>,
    world: Entity<WorldPins>,
    camera: Entity<GameCamera>,
    // The toast's MARK FOUND key.
    layer: Entity<Layer>,
    playing: Playing,
    // The live map follows the player while the HUD could show, so it shows once they are placed again.
    following: bool,
    // From screen capture.
    hidden: bool,
    capture_changed: bool,
    // The run is live and the overlay has not opened: the note that it is ready shows once the game is in front and the
    // overlay can go in as it would.
    greet: bool,
    atlas: Option<atlas::Atlas>,
    over: Option<Rc<RefCell<Over>>>,
    // The canvas got no frames in time: over the game until the next one, or until the game is in front again.
    fallback: bool,
    // They could not be shown at all: not tried again before `RETRY`.
    refused: bool,
    in_game: Entity<InGame>,
    wake: mpsc::UnboundedSender<()>,
}

impl Glance {
    pub fn new(
        layer: &Entity<Layer>,
        docks: Entity<Docks>,
        maps: Entity<Maps>,
        notes: Entity<Notes>,
        (camera, world): (&Entity<GameCamera>, &Entity<WorldPins>),
        settings: &Entity<Settings>,
        cx: &mut Context<Self>,
    ) -> Self {
        let in_game = layer.read(cx).in_game.clone();
        let live = maps.read(cx).live_map().clone();
        let nearby = live.read(cx).nearby().clone();
        cx.observe(settings, |glance, settings, cx| {
            let hidden = settings.read(cx).prefs().hide_from_capture;
            if hidden != glance.hidden {
                glance.hidden = hidden;
                glance.capture_changed = true;
            }
            glance.wake();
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
            glance.fallback = false;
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
        wakes(world, cx);
        cx.subscribe(camera, |glance, _, _: &MenuChanged, _| glance.wake()).detach();
        cx.subscribe(&in_game, |glance, _, event: &InGameEvent, _| {
            match event {
                // A new canvas is bound anew; a gone one's frame callback draws nothing.
                InGameEvent::Gone => {
                    glance.fallback = false;
                    if let Some(atlas) = glance.atlas.as_mut().filter(|atlas| atlas.route == Route::Game) {
                        atlas.unbind();
                    }
                }
                InGameEvent::Canvas(CanvasEvent::Ready | CanvasEvent::Resized { .. } | CanvasEvent::OtherGpu)
                | InGameEvent::Off
                | InGameEvent::Stalled => {}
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
            world: world.clone(),
            camera: camera.clone(),
            layer: layer.clone(),
            playing: Playing::Idle,
            following: false,
            hidden,
            capture_changed: false,
            greet: false,
            atlas: None,
            over: None,
            fallback: false,
            refused: false,
            in_game,
            wake,
        }
    }

    /// The calls' task places the panes again.
    fn wake(&self) {
        let _ = self.wake.unbounded_send(());
    }

    /// The panes cannot be shown now: the GPU was lost, say.
    fn refuse(&mut self, error: &anyhow::Error, cx: &mut Context<Self>) {
        log::warn!("no panes: {error:#}");
        self.refused = true;
        cx.spawn(async move |glance, cx| {
            cx.background_executor().timer(RETRY).await;
            let _ = glance.update(cx, |glance, _| {
                glance.refused = false;
                glance.wake();
            });
        })
        .detach();
    }

    /// Settles what an update can; the rest is the next window call.
    fn next(&mut self, cx: &mut Context<Self>) -> Option<Call> {
        if mem::take(&mut self.capture_changed)
            && let Some(over) = &self.over
        {
            return Some(Call::Capture(over.clone()));
        }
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
        let due = KINDS.map(|kind| match kind.mapped() {
            true => ready && kind.dock().is_some_and(|dock| docks.is_shown(dock)),
            false => !off,
        });
        let follow = KINDS.into_iter().zip(due).any(|(kind, due)| due && kind.mapped());
        // The open overlay shows the same docks.
        let shown = game.is_some() || self.layer.read(cx).is_over();
        self.follow(shown && follow, cx);
        let in_menu = self.camera.read(cx).in_menu(cx);
        let visible = std::array::from_fn::<_, { KINDS.len() }, _>(|at| {
            due[at]
                && (!in_menu || KINDS[at].stays_in_menus())
                && match KINDS[at] {
                    Kind::Minimap => self.live.read(cx).placed(),
                    Kind::Nearby => self.nearby.read(cx).popup().is_some(),
                    Kind::Tracking => self.live.read(cx).tracks(cx),
                    Kind::Toasts => !self.notes.read(cx).rail().read(cx).is_empty(),
                    Kind::Keys => self.world.read(cx).tells_keys(cx),
                    Kind::Wheel => self.world.read(cx).wheel().is_some(),
                }
        });
        if self.atlas.as_ref().is_some_and(atlas::Atlas::failed) {
            match self.atlas.as_ref().map(|atlas| atlas.route) {
                Some(Route::Game) => self.fallback = true,
                _ => self.refuse(&anyhow::anyhow!("no frame of them"), cx),
            }
            self.stop_atlas(cx);
        }
        let frame_size = self.in_game.read(cx).size().filter(|_| !self.fallback);
        let route = if frame_size.is_some() { Route::Game } else { Route::Over };
        // Under Wine nothing goes over the game.
        let allowed = !self.refused && (route == Route::Game || !client::wine());
        if let Some(game) = game.filter(|_| allowed && visible.contains(&true)) {
            // A window without a place is followed until it has one.
            let layout = self.layout(game, frame_size, visible, cx)?;
            return self.next_atlas(game, layout, route, cx);
        }
        // The other panes come back as the menu closes.
        if in_menu || game.is_none() && visible[0] {
            return self.pause_atlas(cx);
        }
        // A new window would keep the keys waiting.
        if allowed && game.is_some() && self.world.read(cx).may_tell_keys(cx) {
            return if self.atlas.is_some() { self.pause_atlas(cx) } else { Some(Call::Open) };
        }
        self.stop_atlas(cx);
        None
    }

    /// The panes lie in the game's frame as the HUD does.
    fn layout(&self, game: HWND, size_in_game: Option<(u32, u32)>, visible: [bool; KINDS.len()], cx: &App) -> Option<atlas::Layout> {
        let (frame, monitor) = (inside::frame(game, size_in_game)?, place::monitor(game)?);
        let screen = size(px(frame.width as f32 / monitor.scale), px(frame.height as f32 / monitor.scale));
        let places = std::array::from_fn(|at| {
            let bounds = match KINDS[at].dock().filter(|_| visible[at]) {
                Some(dock) => docks::below_header(self.docks.read(cx).bounds(dock, screen)),
                None if visible[at] => {
                    let [x, y] = self.world.read(cx).aimed(cx)?.map(|at| px(at as f32 / monitor.scale));
                    Bounds::centered_at(point(x, y), size(px(wheel_layout::SIDE), px(wheel_layout::SIDE)))
                }
                None => return None,
            };
            let bounds = bounds.to_device_pixels(monitor.scale);
            let (left, top) = (bounds.origin.x.0, bounds.origin.y.0);
            Some(Area { left, top, width: bounds.size.width.0.max(0) as u32, height: bounds.size.height.0.max(0) as u32 })
        });
        // Liquid glass bends in what lies beyond a card's edge, which must not be the next card.
        let material = &tweak_ui::tokens(cx).material;
        let reach = [&material.panel, &material.pop].map(|face| {
            let bends = face.backdrop.filter(|filter| filter.refraction > px(0.));
            bends.map_or(0., |filter| f32::from(filter.blur * 3. + filter.refraction * 2.))
        });
        let gap = (reach[0].max(reach[1]) * monitor.scale).ceil() as u32;
        // Under Wine it is clear, not cloaked, and a fullscreen game ends the compositing that hides a clear window: left of every screen.
        let origin = if client::wine() { (-(atlas::LARGEST as i32), 0) } else { (monitor.area.left, monitor.area.top) };
        atlas::Layout::pack(places, (frame.width, frame.height), origin, gap)
    }

    fn follow(&mut self, follow: bool, cx: &mut App) {
        if follow != self.following {
            self.following = follow;
            self.live.update(cx, |live, cx| live.set_shown(follow, cx));
        }
    }

    fn close(&mut self, cx: &mut App) {
        self.follow(false, cx);
        self.stop_atlas(cx);
    }
}

async fn calls(glance: WeakEntity<Glance>, mut woken: mpsc::UnboundedReceiver<()>, cx: &mut AsyncApp) -> Result<()> {
    let mut beat = None;
    while wait(&mut woken, beat, cx).await {
        while let Some(call) = glance.update(cx, |glance, cx| glance.next(cx))? {
            match call {
                Call::Open => atlas::open(&glance, cx).await?,
                Call::Cover { game, device } => {
                    let over = Over::open(game, &device, glance.read_with(cx, |glance, _| glance.hidden)?);
                    glance.update(cx, |glance, cx| match over {
                        Ok(over) => {
                            glance.over = Some(Rc::new(RefCell::new(over)));
                            if let Some(atlas) = &mut glance.atlas {
                                atlas.unbind();
                            }
                        }
                        Err(error) => glance.refuse(&error, cx),
                    })?;
                }
                Call::Capture(over) => over.borrow().hide_from_capture(glance.read_with(cx, |glance, _| glance.hidden)?),
                Call::Pack { game, hwnd, layout, route } => {
                    foreground::restore(hwnd);
                    let scale = |window| place::monitor(window).map(|monitor| monitor.scale);
                    let fits = fill(hwnd, layout.host) && scale(hwnd) == scale(game);
                    glance.update(cx, |glance, cx| {
                        let bound = if fits { glance.bind(*layout, route, cx) } else { Err(anyhow::anyhow!("the atlas has another size")) };
                        if let Err(error) = bound {
                            glance.stop_atlas(cx);
                            match route {
                                Route::Game => glance.fallback = true,
                                Route::Over => glance.refuse(&error, cx),
                            }
                        }
                    })?;
                }
                Call::Hide(hwnd) => foreground::put_away(hwnd, Away::Hidden),
            }
        }
        let over = glance.read_with(cx, |glance, _| glance.over.clone())?;
        beat = over.and_then(|over| over.borrow_mut().follow());
    }
    Ok(())
}

/// Until a wake, or for `beat`: nothing tells that the game moved its window. `false`: the glance is gone.
async fn wait(woken: &mut mpsc::UnboundedReceiver<()>, beat: Option<Duration>, cx: &AsyncApp) -> bool {
    let wake = woken.next();
    let known = match beat {
        None => wake.await.is_some(),
        Some(beat) => match select(wake, pin!(cx.background_executor().timer(beat))).await {
            Either::Left((wake, _)) => wake.is_some(),
            Either::Right(_) => true,
        },
    };
    while woken.try_recv().is_ok() {}
    known
}
