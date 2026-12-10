//! The runner's side of the app: what holds, the way to the page, the texts.

use gpui_kit::{App, Entity, SharedString, Window};
use tweak_ui::tour::{Fact, Guide, Route, Says};

use super::tours::{self, MAIN, MAP, MODS, NO_MODS, NO_PIN_HERE, NO_REMOTE};
use crate::{
    library::Library,
    map::MapView,
    trainer::Trainers,
    ui::{key, text::t},
};

type Clear = Box<dyn Fn(&mut Window, &mut App)>;

/// What the tours read and where they take the user, given by `Page`.
pub struct Bridge {
    pub library: Entity<Library>,
    pub trainers: Entity<Trainers>,
    pub map: Entity<MapView>,
    /// The build has the remote panel.
    pub remote: bool,
    /// Closes what lies over the page: `Page`'s to know.
    pub clear: Clear,
}

impl Bridge {
    fn mods(&self, cx: &App) -> bool {
        let game = self.library.read(cx).opened();
        game.and_then(|game| self.trainers.read(cx).sheet(&game.id)).is_some_and(|sheet| !sheet.cheats().is_empty())
    }
}

impl Guide for Bridge {
    fn holds(&self, fact: Fact, cx: &App) -> bool {
        match fact {
            MODS => self.mods(cx),
            NO_MODS => !self.mods(cx),
            NO_REMOTE => !self.remote,
            NO_PIN_HERE => !self.map.read(cx).offers_pin_here(cx),
            _ => false,
        }
    }

    fn go(&self, route: Route, window: &mut Window, cx: &mut App) {
        match route {
            MAIN => {
                (self.clear)(window, cx);
                self.map.update(cx, |map, cx| map.hide(window, cx));
            }
            MAP => self.map.update(cx, |map, cx| map.make_room(window, cx)),
            _ => {}
        }
    }

    fn says(&self, says: Says, cx: &App) -> SharedString {
        let key = match says {
            Says::Title(tour) => tours::title(tour),
            Says::Step(tour, step) => tours::step(tour, step),
            Says::Next => Some(key::TOUR_NEXT),
            Says::Done => Some(key::TOUR_DONE),
            Says::Back => Some(key::TOUR_BACK),
            Says::Skip => Some(key::TOUR_SKIP),
            Says::Exit => Some(key::TOUR_EXIT),
            Says::Missing => Some(key::TOUR_MISSING),
        };
        key.map(|key| t(cx, key)).unwrap_or_default()
    }
}
