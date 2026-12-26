//! The kit draws the active patch of `theme.json`. Edits settle here; named copies go to `looks.json`.

pub(super) mod seasons;

use std::{cell::RefCell, env, rc::Rc, time::Duration};

use chrono::NaiveDate;
use client::{
    looks::{self, Looks, Patch, Refused},
    storage::{Paths, Stored},
};
use gpui_kit::{App, Context, Task};
use serde_json::Value;
use tweak_theme::{BASE, Knobs, Overrides, base, extending, read, resolve, stored};
use tweak_ui::look;

use super::Settings;
use crate::ui::Look as Drawn;

/// A slider's drag saves once it stops.
pub(super) const SETTLE: Duration = Duration::from_millis(300);
/// Accents older builds kept by name in the prefs, over their one look, `hud`; lime was its own.
const LEGACY: [(&str, u32); 3] = [("AMBER", 0xFFB020), ("CYAN", 0x4DE2FF), ("WHITE", 0xF2F2F2)];

struct Offer {
    season: &'static seasons::Season,
    year: i32,
    automatic: bool,
}

struct Theme {
    file: Stored<looks::Theme>,
    offer: Option<Offer>,
    write: Task<()>,
}

impl Theme {
    fn open(file: Stored<looks::Theme>, date: NaiveDate) -> Self {
        let offer = seasons::current(date).map(|(season, year)| Offer { season, year, automatic: is_default(file.patch(None)) });
        Self { file, offer, write: Task::ready(()) }
    }

    /// The destination of edits is not `extends`: a saved copy of a seasonal look is the user's own.
    fn active(&self) -> Option<&'static str> {
        let offer = self.offer.as_ref()?;
        let id = offer.season.preset;
        self.file.choice(id, offer.year).unwrap_or(offer.automatic).then_some(id)
    }

    fn preset(&self) -> Patch {
        extending(self.active().unwrap_or(BASE))
    }

    fn on_screen(&self) -> Patch {
        self.file.patch(self.active()).cloned().unwrap_or_else(|| self.preset())
    }

    fn keep(&mut self, patch: Patch) {
        let active = self.active();
        self.file.get_mut().keep(active, patch);
    }

    fn turn(&mut self, on: bool) {
        if let Some(offer) = &self.offer {
            self.file.get_mut().choose(offer.season.preset, offer.year, on);
        }
    }
}

pub(super) struct Look {
    theme: Rc<RefCell<Theme>>,
    looks: Stored<Looks>,
}

impl Look {
    /// Publishes the saved look. An accent an older build kept by name moves into a theme never saved; false when that
    /// move failed, so the prefs keep it.
    pub fn open(paths: &Paths, legacy: &str, cx: &mut App) -> (Self, bool) {
        let mut file = Stored::<looks::Theme>::load(paths.theme());
        let moved = migrate(&mut file, legacy);
        let theme = Rc::new(RefCell::new(Theme::open(file, chrono::Local::now().date_naive())));
        let text = serde_json::to_string(&theme.borrow().on_screen()).ok();
        let saver = theme.clone();
        look::open(cx, text.as_deref(), session().as_deref(), move |json, cx| changed(&saver, &json, cx));
        // The app's, not the window's: the last change is written however the window went.
        let last = theme.clone();
        cx.on_app_quit(move |_| {
            last.borrow_mut().file.flush();
            async {}
        })
        .detach();
        (Self { theme, looks: Stored::load(paths.looks()) }, moved)
    }
}

impl Settings {
    /// A knob changed: drawn at once, written once it settles.
    pub fn tweak(&mut self, edit: impl FnOnce(&mut Knobs), cx: &mut Context<Self>) {
        look::tweak(cx, edit);
        looked(cx);
    }

    /// A built-in preset, the user's keys dropped.
    pub fn pick(&mut self, preset: &str, cx: &mut Context<Self>) {
        self.replace(&extending(preset), cx);
    }

    /// A theme file pasted; anything but one changes nothing.
    pub fn paste(&mut self, json: &str, cx: &mut Context<Self>) {
        if let Some(file) = stored(json) {
            self.replace(&file, cx);
        }
    }

    pub fn load_look(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(file) = self.look.looks.get(id).cloned() {
            self.replace(&file, cx);
        }
    }

    /// Picking a look replaces the user's own and declines this occurrence, even when picking the default.
    fn replace(&mut self, file: &Patch, cx: &mut Context<Self>) {
        self.look.theme.borrow_mut().turn(false);
        show(file, cx);
    }

    pub(super) fn seasonal(&self) -> Option<(i18n::Key, bool)> {
        let theme = self.look.theme.borrow();
        Some((theme.offer.as_ref()?.season.name, theme.active().is_some()))
    }

    pub(super) fn set_seasonal(&mut self, on: bool, cx: &mut Context<Self>) {
        let mut theme = self.look.theme.borrow_mut();
        theme.turn(on);
        theme.file.flush();
        let file = theme.on_screen();
        drop(theme);
        look::switch(cx, file);
        looked(cx);
    }

    /// The look on screen back to its preset.
    pub fn reset_look(&mut self, cx: &mut Context<Self>) {
        let file = file(cx);
        show(&extending(file.get("extends").and_then(Value::as_str).unwrap_or(BASE)), cx);
    }

    /// The colors set by hand, the preset's under the file's.
    pub fn colors(&self, cx: &App) -> Overrides {
        read(&[&file(cx)]).1
    }

    /// A color set by hand (`overrides`' `slot`), or `None` back to the derived one; through a paste, as `look` edits
    /// knobs only.
    pub fn recolor(&mut self, slot: &str, color: Option<u32>, cx: &mut Context<Self>) {
        let mut file = file(cx);
        let mut set = match file.remove("overrides") {
            Some(Value::Object(set)) => set,
            _ => Patch::new(),
        };
        match color {
            Some(hex) => drop(set.insert(slot.into(), Value::String(format!("#{hex:06X}")))),
            None => drop(set.remove(slot)),
        }
        if !set.is_empty() {
            file.insert("overrides".into(), Value::Object(set));
        }
        show(&file, cx);
    }

    /// `key` dropped from the file, so the preset's or the language's own value shows again.
    pub fn forget(&mut self, key: &str, cx: &mut Context<Self>) {
        let mut file = file(cx);
        if file.remove(key).is_some() {
            show(&file, cx);
        }
    }

    pub fn looks(&self) -> &Looks {
        &self.look.looks
    }

    /// The look on screen saved as `name`.
    pub fn save_look(&mut self, name: &str, cx: &mut Context<Self>) -> Result<(), Refused> {
        let look = file(cx);
        cx.notify();
        self.look.looks.try_edit(|looks| looks.save(name, look)).unwrap_or_else(|error| {
            log::warn!("a look not saved: {error:#}");
            Err(Refused::TooBig)
        })
    }

    pub fn remove_look(&mut self, id: u32, cx: &mut Context<Self>) {
        self.look.looks.edit(|looks| looks.remove(id));
        cx.notify();
    }

    pub fn rename_look(&mut self, id: u32, name: &str, cx: &mut Context<Self>) -> Result<(), Refused> {
        cx.notify();
        self.look.looks.try_edit(|looks| looks.rename(id, name)).unwrap_or_else(|error| {
            log::warn!("a look not renamed: {error:#}");
            Err(Refused::TooBig)
        })
    }
}

fn looked(cx: &mut Context<Settings>) {
    cx.set_global(Drawn);
    cx.notify();
}

/// The theme file as the look holds it.
fn file(cx: &App) -> Patch {
    look::json(cx).and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
}

fn show(file: &Patch, cx: &mut Context<Settings>) {
    if let Ok(json) = serde_json::to_string(file) {
        look::paste(cx, &json);
    }
    looked(cx);
}

/// `IMPULSE_KNOBS` over the file for this run, in a debug build: what a shot of a look needs.
fn session() -> Option<String> {
    cfg!(debug_assertions).then(|| env::var("IMPULSE_KNOBS").ok()).flatten()
}

/// Whether the user's look draws what the default does: a knob its stage or surface has no use for does not count.
fn is_default(look: Option<&Patch>) -> bool {
    let drawn = |look: &Patch| {
        let (knobs, overrides) = read(&[look]);
        resolve(&knobs, &overrides, None)
    };
    look.is_none_or(|look| drawn(&tweak_theme::upgrade(look.clone())) == drawn(&base()))
}

/// Moves a legacy accent into a theme never saved; false only when that write failed.
fn migrate(file: &mut Stored<looks::Theme>, legacy: &str) -> bool {
    match LEGACY.iter().find(|(name, _)| *name == legacy) {
        Some(&(_, hex)) if file.patch(None).is_none() => file
            .try_edit(|theme| theme.keep(None, accented(hex)))
            .inspect_err(|error| log::warn!("the accent stays in the prefs: {error:#}"))
            .is_ok(),
        _ => true,
    }
}

fn accented(hex: u32) -> Patch {
    let mut patch = extending("hud");
    patch.insert("accent".into(), Value::String(format!("#{hex:06X}")));
    patch
}

fn changed(shared: &Rc<RefCell<Theme>>, json: &str, cx: &mut App) {
    let Ok(patch) = serde_json::from_str(json) else { return };
    let (later, mut theme) = (Rc::downgrade(shared), shared.borrow_mut());
    theme.keep(patch);
    theme.write = cx.spawn(async move |cx| {
        cx.background_executor().timer(SETTLE).await;
        if let Some(theme) = later.upgrade() {
            theme.borrow_mut().file.flush();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch(json: &str) -> Patch {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn an_old_accent_moves_only_into_a_theme_never_saved() {
        let temp = tempfile::tempdir().unwrap();
        let mut file = Stored::load(Paths::new(temp.path()).theme());
        assert!(migrate(&mut file, "LIME") && file.patch(None).is_none(), "never picked, so the default look's own");
        assert!(migrate(&mut file, "CYAN"));
        assert_eq!(file.patch(None).unwrap()["accent"], "#4DE2FF");
        assert_eq!(file.patch(None).unwrap()["extends"], "hud");
        assert!(migrate(&mut file, "AMBER"));
        assert_eq!(file.patch(None).unwrap()["accent"], "#4DE2FF", "a saved theme wins over the prefs");
    }

    #[test]
    fn only_looks_that_draw_as_the_default_change_automatically() {
        assert!(is_default(None) && is_default(Some(&base())));
        assert!(!is_default(Some(&patch(r#"{"font":18}"#))), "a legacy file extends the web preset");
        assert!(!is_default(Some(&patch(r#"{"version":1,"decor":"new-year"}"#))));
        assert!(is_default(Some(&patch(r##"{"version":1,"extends":"oled","accent":"#34D399"}"##))), "its own value set by hand");
        assert!(is_default(Some(&patch(r#"{"version":1,"extends":"oled","media":"C:/old.png"}"#))), "a file no stage shows");
        assert!(!is_default(Some(&patch(r#"{"version":1,"extends":"oled","text":16}"#))));
        assert!(!is_default(Some(&patch(r#"{"version":1,"extends":"oled","motion":"reduced"}"#))));
        assert!(!is_default(Some(&patch(r##"{"version":1,"extends":"oled","overrides":{"page":"#101010"}}"##))));
        assert!(!is_default(Some(&extending("hud"))));
    }

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn declining_the_offer_preserves_edits_until_next_year() {
        let mut theme = Theme::open(Stored::default(), day(2026, 12, 15));
        let id = theme.active().unwrap();
        assert_eq!(theme.on_screen(), extending(id));
        let mut edited = theme.preset();
        edited.insert("radius".into(), Value::from(8));
        theme.keep(edited.clone());
        theme.turn(false);
        assert!(theme.file.patch(None).is_none(), "switching back never writes the user's own slot");
        theme.keep(base());
        let january = Theme::open(theme.file, day(2027, 1, 14));
        assert_eq!(january.active(), None);
        let next = Theme::open(january.file, day(2027, 12, 15));
        assert_eq!(next.on_screen(), edited);
        assert_eq!(next.preset(), extending(id));
    }

    #[test]
    fn a_saved_seasonal_copy_stays_the_users_own() {
        let date = day(2026, 12, 22);
        let own = extending(seasons::current(date).unwrap().0.preset);
        let mut file = Stored::<looks::Theme>::default();
        file.get_mut().keep(None, own.clone());
        let mut theme = Theme::open(file, date);
        assert_eq!(theme.active(), None);
        theme.turn(true);
        let mut edited = theme.preset();
        edited.insert("radius".into(), Value::from(6));
        theme.keep(edited.clone());
        let same = Theme::open(theme.file, day(2027, 1, 1));
        assert_eq!(same.on_screen(), edited);
        let later = Theme::open(same.file, day(2027, 1, 15));
        assert!(later.offer.is_none());
        assert_eq!(later.on_screen(), own);
        let next = Theme::open(later.file, day(2027, 12, 22));
        assert_eq!(next.active(), None);
        assert_eq!(next.on_screen(), own);
    }
}
