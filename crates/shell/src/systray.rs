//! Impulse in the notification area. With close to tray on (the default) the close button hides the window
//! there; the icon opens it, and its menu also stops the running trainer, toggles the overlay and quits,
//! stopping a live trainer first.

use std::time::Duration;

use futures::{StreamExt, channel::mpsc};
use gpui_kit::{App, Context, Entity, Task, Window, WindowVisibility, component::Theme};
use i18n::Key;
use serde::{Deserialize, Serialize};
use tray::{Event, Menu, Tray, WindowIcon, Words};
use tweak_ui::look;

use super::{
    hwnd,
    library::Library,
    overlay::Layer,
    run::{RunEvent, Runs},
    settings::Settings,
    ui::{
        key,
        text::{Texts, t},
    },
};

// Quitting waits this long at most for a live trainer to stop.
const STOP_WAIT: Duration = Duration::from_secs(5);

/// Experimental: how long hidden in the tray before the GPU's memory is freed; a shown window gets it back.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum TrayRelease {
    #[default]
    Off,
    Now,
    After5,
    After15,
    After30,
}

impl TrayRelease {
    pub const CHOICES: [(Key, Self); 5] = [
        (key::TRAY_RELEASE_OFF, Self::Off),
        (key::TRAY_RELEASE_NOW, Self::Now),
        (key::TRAY_RELEASE_5, Self::After5),
        (key::TRAY_RELEASE_15, Self::After15),
        (key::TRAY_RELEASE_30, Self::After30),
    ];

    fn delay(self) -> Option<Duration> {
        let minutes = match self {
            Self::Off => return None,
            Self::Now => 0,
            Self::After5 => 5,
            Self::After15 => 15,
            Self::After30 => 30,
        };
        Some(Duration::from_secs(minutes * 60))
    }
}

pub struct TrayIcon {
    /// `None` when the notification area refused it.
    tray: Option<Tray>,
    library: Entity<Library>,
    runs: Entity<Runs>,
    layer: Entity<Layer>,
    settings: Entity<Settings>,
    // The accent the icons were drawn in, and the window's, kept while it shows them.
    accent: Option<u32>,
    window_icon: Option<WindowIcon>,
    // Impulse ends once the trainer is stopped.
    quitting: bool,
    // Hidden by the close button, until opened from the tray.
    parked: bool,
    // The wait before the GPU's memory is freed; dropped, it frees nothing.
    release: Option<Task<()>>,
}

impl TrayIcon {
    /// The icon, and the window's close button wired to it.
    pub fn new(
        library: Entity<Library>,
        runs: Entity<Runs>,
        layer: Entity<Layer>,
        settings: Entity<Settings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut icon = Self {
            tray: None,
            library,
            runs,
            layer,
            settings,
            accent: None,
            window_icon: None,
            quitting: false,
            parked: false,
            release: None,
        };
        let Some(hwnd) = hwnd(window) else { return icon };
        // Without the icon too: a close that quits stops a live trainer first.
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| this.update(cx, |icon, cx| icon.may_close(hwnd, cx)).unwrap_or(true));
        // Quitting skips drops: the icon would stay until a hover.
        cx.on_app_quit(|icon, _| {
            icon.tray = None;
            async {}
        })
        .detach();
        cx.subscribe(&icon.runs, |icon, _, event: &RunEvent, cx| match event {
            // The quit waited for the trainer to stop.
            RunEvent::Ended if icon.quitting => cx.quit(),
            // A run's overlay draws: the GPU first. Once over, the tray's wait starts again.
            RunEvent::Starting => icon.restore(cx),
            RunEvent::Ended | RunEvent::Failed => icon.arm(cx),
            _ => {}
        })
        .detach();
        cx.observe_window_visibility(window, |icon, visibility, _, cx| match visibility {
            WindowVisibility::Hidden => icon.arm(cx),
            WindowVisibility::Visible => icon.restore(cx),
        })
        .detach();
        let (events, mut received) = mpsc::unbounded();
        icon.tray = Tray::new("Impulse", move |event| drop(events.unbounded_send(event))).inspect_err(|e| log::warn!("tray: {e}")).ok();
        // The window's icon follows the accent even when the notification area refused the tray's.
        cx.observe_global::<Theme>(move |icon, cx| icon.tint(hwnd, cx)).detach();
        icon.tint(hwnd, cx);
        if icon.tray.is_none() {
            return icon;
        }
        cx.spawn_in(window, async move |icon, cx| {
            while let Some(event) = received.next().await {
                // Outside an update: showing the window runs GPUI's callbacks at once, and an update refuses them.
                if matches!(event, Event::Open) {
                    // The GPU before it shows, else its first frame is blank.
                    icon.update(cx, |icon, cx| {
                        icon.parked = false;
                        icon.restore(cx);
                    })
                    .ok();
                    tray::show(hwnd);
                    continue;
                }
                icon.update(cx, |icon, cx| icon.clicked(event, hwnd, cx)).ok();
            }
        })
        .detach();
        cx.observe(&icon.runs, |icon, _, cx| icon.set_menu(cx)).detach();
        cx.observe(&icon.library, |icon, _, cx| icon.set_menu(cx)).detach();
        cx.observe(&icon.layer, |icon, _, cx| icon.set_menu(cx)).detach();
        cx.observe_global::<Texts>(|icon, cx| icon.set_menu(cx)).detach();
        icon.set_menu(cx);
        icon
    }

    fn clicked(&mut self, event: Event, hwnd: isize, cx: &mut Context<Self>) {
        match event {
            Event::Open => {}
            Event::Stop => self.runs.update(cx, |runs, cx| runs.stop(cx)),
            Event::Overlay => self.layer.read(cx).toggle(),
            Event::Quit => self.quit(hwnd, cx),
        }
    }

    /// A live trainer is stopped as STOP stops it first, so its mods do not stay on in the game; meanwhile
    /// Impulse is gone from the screen and the tray.
    fn quit(&mut self, hwnd: isize, cx: &mut Context<Self>) {
        // Quitting skips drops: the icon would stay until a hover.
        self.tray = None;
        self.runs.update(cx, |runs, cx| runs.stop(cx));
        if !self.runs.read(cx).is_stopping() {
            return cx.quit();
        }
        self.quitting = true;
        tray::hide(hwnd);
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(STOP_WAIT).await;
            cx.update(|cx| cx.quit());
        })
        .detach();
    }

    /// `false` keeps the window: hidden in the tray, or back from over a game, where the overlay has the input.
    fn may_close(&mut self, hwnd: isize, cx: &mut Context<Self>) -> bool {
        if self.settings.read(cx).prefs().quit_on_close || self.tray.is_none() {
            if !self.runs.read(cx).is_active() {
                return true;
            }
            self.quit(hwnd, cx);
            return false;
        }
        match self.layer.read(cx).is_over() {
            true => self.layer.read(cx).leave(),
            false => {
                self.parked = true;
                tray::hide(hwnd);
            }
        }
        false
    }

    /// Parked in the tray, the GPU's memory goes after the chosen wait, unless a run is on by then.
    fn arm(&mut self, cx: &mut Context<Self>) {
        let delay = self.settings.read(cx).prefs().tray_release.delay().filter(|_| self.parked);
        self.release = delay.map(|delay| {
            cx.spawn(async move |icon, cx| {
                cx.background_executor().timer(delay).await;
                icon.update(cx, |icon, cx| {
                    if icon.runs.read(cx).is_active() {
                        return;
                    }
                    // Refused while a window shows.
                    match cx.release_graphics() {
                        Ok(()) => log::debug!("tray: graphics released"),
                        Err(e) => log::debug!("tray: graphics kept: {e:#}"),
                    }
                })
                .ok();
            })
        });
    }

    /// The GPU back, before a window needs it; a wait still running is dropped.
    fn restore(&mut self, cx: &mut Context<Self>) {
        self.release = None;
        cx.restore_graphics().unwrap_or_else(|e| log::warn!("tray: graphics not restored: {e:#}"));
    }

    /// The tray's icon and the window's in the accent, drawn again only when it changed.
    fn tint(&mut self, hwnd: isize, cx: &App) {
        let rgb = look::accent(cx).hex();
        if self.accent.replace(rgb) == Some(rgb) {
            return;
        }
        let draw = |side| logo::draw(side, rgb);
        if let Some(tray) = &mut self.tray {
            tray.set_icon(&draw).unwrap_or_else(|e| log::warn!("tray icon: {e}"));
        }
        match tray::window_icon(hwnd, &draw) {
            // Set before the old one goes.
            Ok(icon) => self.window_icon = Some(icon),
            Err(e) => log::warn!("window icon: {e}"),
        }
    }

    fn set_menu(&self, cx: &App) {
        let Some(tray) = &self.tray else { return };
        let playing = self.runs.read(cx).live().and_then(|id| self.library.read(cx).game(id)).map(|game| game.name.to_string());
        let word = |key| t(cx, key).to_string();
        let words =
            Words { open: word(key::TRAY_OPEN), stop: word(key::TRAY_STOP), overlay: word(key::TRAY_OVERLAY), quit: word(key::TRAY_QUIT) };
        tray.set_menu(Menu { playing, over: self.layer.read(cx).is_over(), words });
    }
}
