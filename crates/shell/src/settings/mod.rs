//! The user's preferences in `settings.json` and the look in `theme.json`, kept here alone, and the Settings dialog.

mod app;
mod appearance;
mod choices;
mod folders;
mod index;
mod language;
mod look;
mod pins;
mod proxy;
mod rows;
mod search;
mod sources;
#[cfg(test)]
mod tests;
mod view;

use std::{
    collections::{BTreeMap, BTreeSet},
    net::Ipv4Addr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use blocking::unblock;
use gpui_kit::{App, Context, Entity, Task};
use i18n::Language;
pub(super) use model::automation::Switch;
use serde::{Deserialize, Serialize};
use sound::Cue;
use tweak_theme::Patch;
use tweak_ui::{Words, motion::set_glide, set_words};

use client::{
    Registry,
    library::GameId,
    map::{nearby, world},
    profile::{OverlayChoice, OverlayMode},
    storage::{Paths, Stored},
};
use folders::Shown;
pub(super) use folders::{FolderSet, Folders};
pub(super) use index::{ExtraTab, Setting, Tab as SettingsTab, Tabs, setting, setting_about};
pub(super) use rows::{entry, entry_with, label, row, row_in_full, row_with};
pub(super) use sources::{Owned as SourcesOwned, SourcesView};
pub(super) use view::{Destination as SettingsLink, Looked, SettingsView};

use super::{
    sources::{Sources, SourcesChanged},
    ui::{
        Look as Drawn, key,
        text::{Texts, t},
    },
};
pub use choices::{Badges, Lead, ModsChoices, Owed, Panels, SHOW_FOR, Sort, SyncChoices, ToastChoices};
use look::Look;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Sounds {
    on: BTreeSet<Cue>,
    files: BTreeMap<Cue, PathBuf>,
    /// Older preferences with every cue off stay silent.
    #[serde(skip_serializing_if = "Option::is_none")]
    rejected: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rejected_file: Option<PathBuf>,
}

impl Default for Sounds {
    fn default() -> Self {
        let on = BTreeSet::from([Cue::ToggleOn, Cue::ToggleOff, Cue::Button, Cue::Selection]);
        Self { on, files: BTreeMap::new(), rejected: None, rejected_file: None }
    }
}

impl Sounds {
    pub fn plays(&self, cue: Cue) -> bool {
        if cue == Cue::Rejected { self.rejected.unwrap_or(!self.on.is_empty()) } else { self.on.contains(&cue) }
    }

    pub fn set(&mut self, cue: Cue, on: bool) {
        self.rejected.get_or_insert(!self.on.is_empty());
        if cue == Cue::Rejected {
            self.rejected = Some(on);
        } else if on {
            self.on.insert(cue);
        } else {
            self.on.remove(&cue);
        }
    }

    pub fn file(&self, cue: Cue) -> Option<&Path> {
        if cue == Cue::Rejected { self.rejected_file.as_deref() } else { self.files.get(&cue).map(PathBuf::as_path) }
    }

    pub fn set_file(&mut self, cue: Cue, file: Option<PathBuf>) {
        if cue == Cue::Rejected {
            self.rejected_file = file;
            return;
        }
        match file {
            Some(file) => self.files.insert(cue, file),
            None => self.files.remove(&cue),
        };
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// The accent an older build kept by name, until it is in `theme.json`.
    #[serde(skip_serializing_if = "String::is_empty")]
    accent: String,
    pub lead: Lead,
    pub badges: Badges,
    pub sort: Sort,
    /// The game list leaves out games no engine on has a trainer for, but the starred ones.
    with_trainer_only: bool,
    /// The game list shows the hidden games too, in a section of their own.
    pub show_hidden: bool,
    /// The game list's width as the user dragged it: 0 hides it, the rail's shows thumbnails only; `None` the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidebar: Option<f32>,
    pub panels: Panels,
    /// Off, the default: the game's art shows behind its title.
    no_banner: bool,
    pub game: Option<GameId>,
    /// Off, the default: the close button hides Impulse in the tray.
    pub quit_on_close: bool,
    /// Screenshots, recordings and streams show no Impulse window.
    pub hide_from_capture: bool,
    /// A shipped language's tag; `None` or an unknown one means the system's.
    pub language: Option<String>,
    /// The remote panel's server listens; off by default.
    pub remote: bool,
    /// Include user and pack attachments in paired devices' map cards.
    pub remote_map_media: bool,
    /// The address it listens on, of the user's choice; `None` the one the route picks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_address: Option<Ipv4Addr>,
    /// The risk of trainers, everyone's to agree to. Its old name on disk: an older build reads it as accepted.
    #[serde(rename = "disclaimer_seen")]
    pub risk_agreed: bool,
    /// The account sources whose terms the user agreed to, by name. `None` with `risk_agreed`: an older build's
    /// acceptance, of every account source there then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts_agreed: Option<BTreeSet<String>>,
    /// The map's tour ran once by itself.
    pub map_tour_seen: bool,
    /// The overlay no longer asks about an exclusive fullscreen game.
    pub skip_exclusive_warning: bool,
    /// LAUNCH no longer asks about a build newer than the trainer's.
    pub skip_unconfirmed_warning: bool,
    #[serde(flatten)]
    overlay: OverlayChoice,
    /// What the HUD's Nearby toast shows and when it goes.
    pub nearby: nearby::Settings,
    /// Which pins stand in the game's own world.
    pub world: world::Settings,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_style: Option<String>,
    /// Which notes the overlay shows over the game, and how long.
    pub toasts: ToastChoices,
    /// Keeping the maps the same on the user's PCs.
    pub sync: SyncChoices,
    pub mods: ModsChoices,
    /// On, Impulse does not look for a new version by itself; CHECK NOW still does.
    pub no_update_check: bool,
    pub update_channel: updater::Channel,
    /// A release feed in place of the project's own: whoever runs it publishes what Impulse installs.
    pub update_feed: Option<String>,
    pub cues: Sounds,
    /// The proxy downloads and Drive take (`fetch::set_proxy`); empty follows the system's. `Settings::set_proxy` alone
    /// changes it: it puts it in force.
    #[serde(skip_serializing_if = "String::is_empty")]
    proxy: String,
    /// The wheel's glide, 0 to 100 at 2 ms a step; `None` the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    smooth_scroll: Option<u32>,
    /// How far the wheel goes, in percent of what Windows asks for; `None` is as Windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    scroll_speed: Option<u32>,
}

const MAX_GLIDE: u32 = 100;
/// The least and the most, by `SPEED_STEP`.
const SPEED: (u32, u32) = (50, 400);
const SPEED_STEP: u32 = 25;

impl Prefs {
    pub fn is_on(&self, setting: Switch) -> bool {
        match setting {
            Switch::WithTrainerOnly => self.with_trainer_only,
            Switch::Banner => !self.no_banner,
        }
    }

    pub fn set_switch(&mut self, setting: Switch, on: bool) {
        match setting {
            Switch::WithTrainerOnly => self.with_trainer_only = on,
            Switch::Banner => self.no_banner = !on,
        }
    }

    fn smooth_scroll(&self) -> u32 {
        self.smooth_scroll.unwrap_or(35).min(MAX_GLIDE)
    }

    fn scroll_speed(&self) -> u32 {
        self.scroll_speed.unwrap_or(100).clamp(SPEED.0, SPEED.1)
    }

    /// The overlay of a game with no mode of its own: IN-GAME until chosen.
    pub fn overlay(&self) -> OverlayMode {
        self.overlay.get().unwrap_or(OverlayMode::InGame)
    }

    pub fn set_overlay(&mut self, mode: OverlayMode) {
        self.overlay = Some(mode).into();
    }

    /// The language the user picked, if it ships.
    pub fn chosen(&self) -> Option<Language> {
        self.language.as_deref().and_then(Language::find)
    }

    pub fn language(&self) -> Language {
        self.chosen().unwrap_or_else(Language::system)
    }
}

/// The settings file as loaded before the window: `app` composes the engines on its answer, `Settings` takes it.
pub struct PrefsFile(Stored<Prefs>);

impl PrefsFile {
    /// Loads the file and puts its proxy in force before anything is downloaded.
    pub fn open(paths: &Paths) -> Self {
        let prefs = Stored::<Prefs>::load(paths.settings());
        proxy::use_proxy(&prefs.proxy);
        Self(prefs)
    }

    /// Nothing was ever agreed to: the first run shows, and no engine is built before its choice.
    pub fn first_start(&self) -> bool {
        !self.0.risk_agreed
    }
}

pub struct Settings {
    prefs: Stored<Prefs>,
    /// Read once, as loaded.
    first_start: bool,
    look: Look,
    pins: pins::Packs,
    preview: Arc<dyn model::OverlayDll>,
    /// The sources' catalogs, for each language's `Texts`.
    registry: Arc<Registry>,
    plugin_texts: Vec<(model::SourceId, Option<model::Files>)>,
    locales_dir: PathBuf,
    /// The user's file for the language shown.
    overrides: Option<String>,
    request_id: u64,
    _load: Task<()>,
    _scrolling: Task<()>,
}

impl Settings {
    pub fn new(
        file: PrefsFile,
        paths: &Paths,
        registry: Arc<Registry>,
        sources: &Entity<Sources>,
        preview: Arc<dyn model::OverlayDll>,
        cx: &mut Context<Self>,
    ) -> Self {
        // A source's catalogs come and go with it; the language and its overrides stay.
        cx.subscribe(sources, |settings, _, _: &SourcesChanged, cx| settings.commit(cx)).detach();
        let first_start = file.first_start();
        let PrefsFile(mut prefs) = file;
        let (look, moved) = Look::open(paths, &prefs.accent, cx);
        if moved && !prefs.accent.is_empty() {
            prefs.edit(|prefs| prefs.accent.clear());
        }
        let mut settings = Self {
            prefs,
            first_start,
            look,
            registry,
            pins: pins::Packs::default(),
            preview,
            plugin_texts: vec![],
            locales_dir: paths.locales(),
            overrides: None,
            request_id: 0,
            _load: Task::ready(()),
            _scrolling: Task::ready(()),
        };
        settings.take_older_acceptance();
        settings.commit(cx);
        settings.apply_scrolling(cx);
        // Closing the last window can release Settings before the app quits. Tray quit skips drops.
        cx.on_release(|settings, _| settings.prefs.flush()).detach();
        cx.on_app_quit(|settings, _| {
            settings.prefs.flush();
            async {}
        })
        .detach();
        settings.reload(cx);
        settings
    }

    pub fn prefs(&self) -> &Prefs {
        &self.prefs
    }

    /// This run is the first start (`PrefsFile::first_start`), whatever was agreed since.
    pub fn first_start(&self) -> bool {
        self.first_start
    }

    pub fn has_override(&self) -> bool {
        self.overrides.is_some()
    }

    /// Changes the prefs and saves them.
    pub fn edit(&mut self, change: impl FnOnce(&mut Prefs), cx: &mut Context<Self>) {
        let before = self.prefs.language();
        self.prefs.edit(change);
        self.load_pins(cx);
        if self.prefs.language() != before {
            self.overrides = None;
            self.reload(cx);
        }
        cx.notify();
    }

    /// Reloads the active language's disk overrides off the UI thread.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.request_id += 1;
        let id = self.request_id;
        let dir = self.locales_dir.clone();
        let language = self.prefs.language();
        self._load = cx.spawn(async move |settings, cx| {
            let overrides = unblock(move || load_language(&dir, language)).await;
            settings
                .update(cx, |settings, cx| {
                    if settings.request_id != id || settings.prefs.language() != language {
                        return;
                    }
                    settings.overrides = overrides;
                    settings.commit(cx);
                })
                .ok();
        });
    }

    /// Creates the locales folder off the UI thread and opens it in Explorer.
    pub fn open_locales(&self, cx: &mut App) {
        let dir = self.locales_dir.clone();
        cx.spawn(async move |cx| {
            if let Err(error) = unblock({
                let dir = dir.clone();
                move || std::fs::create_dir_all(&dir)
            })
            .await
            {
                log::warn!("locales folder create: {error:#}");
                return;
            }
            cx.update(|cx| cx.open_with_system(&dir));
        })
        .detach();
    }

    /// Writes the active language's file, what it lacks as comments, into the locales folder off the UI thread without
    /// overwriting an existing file.
    pub fn export_language(&self, cx: &mut App) {
        let (dir, tag) = (self.locales_dir.clone(), self.prefs.language().tag);
        cx.spawn(async move |_cx| {
            let write = move || {
                let (english, ours) = (i18n::bundled("en").unwrap_or_default(), i18n::bundled(tag).unwrap_or_default());
                client::locales::export(&dir, tag, &i18n::sync(&english, &ours, &Default::default()))
            };
            match unblock(write).await {
                Ok(true) => log::info!("exported {tag}.ftl to locales folder"),
                Ok(false) => log::info!("locales/{tag}.ftl already exists, kept"),
                Err(error) => log::warn!("export {tag}.ftl failed: {error:#}"),
            }
        })
        .detach();
    }

    /// Apply each drag sample without publishing a new theme or writing on every tick.
    fn set_scrolling(&mut self, set: impl FnOnce(&mut Prefs), cx: &mut Context<Self>) {
        set(self.prefs.get_mut());
        self.apply_scrolling(cx);
        self._scrolling = cx.spawn(async move |settings, cx| {
            cx.background_executor().timer(look::SETTLE).await;
            settings.update(cx, |settings, _| settings.prefs.flush()).ok();
        });
    }

    fn apply_scrolling(&self, cx: &mut App) {
        set_glide(Duration::from_millis(u64::from(self.prefs.smooth_scroll()) * 2), cx);
        cx.set_wheel_speed(self.prefs.scroll_speed() as f32 / 100.);
    }

    pub fn plugin_texts(&mut self, active: &[Arc<model::extensions::Active>], cx: &mut Context<Self>) {
        let texts = active
            .iter()
            .filter(|a| !a.texts.is_empty() && !self.registry.has(&a.id))
            .map(|a| (a.id.clone(), Some(a.texts.clone())))
            .collect::<Vec<_>>();
        if self.plugin_texts != texts {
            self.plugin_texts = texts;
            self.commit(cx);
        }
    }

    /// The one UI-thread commit for language, overrides and source catalogs.
    fn commit(&mut self, cx: &mut Context<Self>) {
        let language = self.prefs.language();
        let mut catalogs = self.registry.texts();
        catalogs.extend(self.plugin_texts.iter().cloned());
        cx.set_global(Texts::new(language, self.overrides.as_deref().as_slice(), &catalogs));
        gpui_kit::component::set_locale(language.tag);
        let words = Words {
            off: t(cx, key::OFF),
            on: t(cx, key::ON),
            decrease: t(cx, key::DECREASE),
            increase: t(cx, key::INCREASE),
            reveal: t(cx, key::REVEAL),
            previous: t(cx, key::PREVIOUS),
            next: t(cx, key::NEXT),
        };
        set_words(cx, words);
        self.name_pins(cx);
        tweak_ui::look::set_defaults(cx, fonts(language));
        cx.set_global(Drawn);
        // Cached views draw again only when refreshed.
        cx.refresh_windows();
        cx.notify();
    }
}

fn load_language(dir: &Path, language: Language) -> Option<String> {
    let source = client::locales::read(dir, language.tag);
    if let Some(source) = &source {
        let english = i18n::bundled("en").unwrap_or_default();
        for problem in i18n::coverage(&english, source).problems.iter().take(5) {
            log::warn!("{}.ftl: {problem}", language.tag);
        }
    }
    // The language list shows each percent: made here, off the UI thread, not at its first draw.
    i18n::percent(language.tag);
    source
}

/// The language's fallbacks, and its font where the presets' fonts lack its script: a font the user chose still wins.
fn fonts(language: Language) -> Patch {
    let mut patch = Patch::new();
    patch.insert("fallbacks".into(), language.fallbacks.to_vec().into());
    if let Some(font) = language.fonts.first().filter(|_| language.needs_font()) {
        patch.insert("font".into(), (*font).into());
    }
    patch
}
