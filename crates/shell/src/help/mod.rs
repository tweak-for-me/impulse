//! HELP: the wiki and the tours the kit's runner plays over the window, in one dialog; the onboarding tour runs by
//! itself once on a fresh install, the map's from the map.

mod buttons;
mod guide;
mod manual;
mod search;
mod tours;

use gpui_kit::{App, AppContext, Context, Deferred, Entity, WeakEntity, Window};
use tweak_ui::{
    tour::{Tour, Tours},
    widgets::{DialogHandle, Dialogs},
};

use wiki::{Page, Place};

use crate::{
    search::Provider,
    settings::{Settings, SettingsTab},
    ui::{
        dialog::{Kept, paged, show},
        key, redraw_on,
        text::Texts,
    },
};
pub use guide::Bridge;
use manual::Manual;

/// Opens a page of Settings over HELP: `Page`'s to do.
pub type OpenSettings = Box<dyn Fn(SettingsTab, &mut Window, &mut App)>;

/// The wiki in the user's language.
fn pages(cx: &App) -> &'static [Page] {
    wiki::pages(cx.global::<Texts>().language().tag)
}

pub struct Help {
    tours: Entity<Tours>,
    settings: Entity<Settings>,
    /// A fresh install whose onboarding has not run.
    onboard: bool,
    manual: Entity<Manual>,
    dialog: Option<DialogHandle>,
}

impl Help {
    pub fn new(bridge: Bridge, open: OpenSettings, settings: Entity<Settings>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tours = cx.new(|cx| Tours::new(bridge, window, cx));
        // Whoever reads `touring` observes HELP.
        redraw_on(&[&tours], cx);
        let onboard = settings.read(cx).first_start();
        let help = cx.weak_entity();
        let manual = cx.new(|cx| Manual::new(help, open, window, cx));
        cx.observe_global::<Texts>(|help, cx| {
            if help.dialog.is_open(cx) {
                help.manual.update(cx, Manual::relist);
            }
        })
        .detach();
        Self { tours, settings, onboard, manual, dialog: None }
    }

    /// The runner, over everything the window draws.
    pub fn layer(help: &Entity<Self>, cx: &App) -> Deferred {
        Tours::layer(&help.read(cx).tours)
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx) {
            return;
        }
        self.dialog = show(paged(key::HELP, self.manual.clone(), cx), window, cx);
        self.manual.update(cx, |manual, cx| manual.begin(window, cx));
    }

    fn open_at(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        self.open(window, cx);
        self.manual.update(cx, |manual, cx| manual.show(place, window, cx));
    }

    /// Its share of the search everywhere.
    pub fn finds(help: WeakEntity<Self>) -> Box<dyn Provider> {
        Box::new(search::Finds(help))
    }

    /// The startup notices are gone: a fresh install's onboarding runs, once, with no way out but its end.
    pub fn onboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.onboard) {
            self.close(window, cx);
            self.tours.update(cx, |runner, cx| runner.start_required(&tours::ONBOARDING, cx));
        }
    }

    /// The map's tour, over the big map shown. Not `asked`, it runs once (`Prefs::map_tour_seen`) and waits while the
    /// onboarding is due, a tour runs or a dialog is up.
    pub fn map_tour(&mut self, asked: bool, window: &mut Window, cx: &mut Context<Self>) {
        let seen = self.settings.read(cx).prefs().map_tour_seen;
        let busy = self.onboard || self.touring(cx) || Dialogs::of(window, cx).is_some_and(|dialogs| dialogs.any_open(cx));
        if !asked && (seen || busy) {
            return;
        }
        self.start(&tours::MAP_TOUR, window, cx);
        if !seen {
            self.settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.map_tour_seen = true, cx));
        }
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(dialog) = &self.dialog {
            dialog.close(window, cx);
        }
    }

    /// A tour covers the page: the page's shortcuts stay shut.
    pub fn touring(&self, cx: &App) -> bool {
        self.tours.read(cx).is_running()
    }

    /// The user went where no tour follows: over the game.
    pub fn exit(&mut self, cx: &mut Context<Self>) {
        self.tours.update(cx, |tours, cx| tours.exit(cx));
    }

    fn start(&mut self, tour: &'static Tour, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        self.tours.update(cx, |tours, cx| tours.start(tour, cx));
    }
}
