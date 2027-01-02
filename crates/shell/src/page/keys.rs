//! The page's own keys, seen whatever has the focus, and what covers the page from them.

use gpui_kit::{App, Context, KeystrokeEvent, Modifiers, Window};
use tweak_ui::widgets::Dialogs;

use super::Page;

impl Page {
    /// Something over the page has the input: the game, a dialog, a tour, the log or the map.
    pub(super) fn covered(&self, window: &Window, cx: &App) -> bool {
        Dialogs::of(window, cx).is_some_and(|dialogs| dialogs.any_open(cx))
            || self.owners.first_run.read(cx).is_up()
            || self.help.read(cx).touring(cx)
            || self.log.read(cx).is_open()
            || self.owners.layer.read(cx).is_over()
            || self.map_modal(cx)
    }

    /// Closes what lies over the page: its menus, dialogs and the log.
    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hero.update(cx, |hero, cx| hero.close(cx));
        self.sidebar.update(cx, |sidebar, cx| sidebar.close(cx));
        self.help.update(cx, |help, cx| help.close(window, cx));
        self.owners.picker.update(cx, |picker, cx| picker.dismiss(window, cx));
        self.search.update(cx, |search, cx| search.dismiss(window, cx));
        self.settings_view.update(cx, |view, cx| view.close(window, cx));
        if let Some(remote) = &self.remote_view {
            remote.update(cx, |view, cx| view.close(window, cx));
        }
        self.log.update(cx, |log, cx| log.close(cx));
        cx.notify();
    }

    /// Ctrl+K (the search), Ctrl+F (the mods' filter, or Settings' search while it is on top) and F1 (HELP), seen
    /// whatever has the focus (a key nobody binds reaches no element then); else not over the game, a dialog or a tour.
    pub(super) fn keys(&mut self, event: &KeystrokeEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        // One that closed a dialog comes here after the dialog is gone, with the action it was.
        let escape = keystroke.key == "escape" && !keystroke.modifiers.modified() && event.action.is_none();
        if escape && !self.covered(window, cx) && self.home.update(cx, |home, cx| home.escape(window, cx)) {
            return;
        }
        let control = keystroke.modifiers == Modifiers::control();
        let help = keystroke.key == "f1" && !keystroke.modifiers.modified();
        let (search, filter) = (control && keystroke.key == "k", control && keystroke.key == "f");
        if filter && self.settings_view.read(cx).on_top(cx) {
            return self.settings_view.update(cx, |view, cx| view.find(window, cx));
        }
        if !(search || filter || help) || self.covered(window, cx) || filter && self.home.read(cx).up(cx).is_some() {
            return;
        }
        if search {
            // Providers can read this page once its keystroke callback releases it.
            let palette = self.search.clone();
            window.defer(cx, move |window, cx| palette.update(cx, |search, cx| search.open(window, cx)));
        } else if filter {
            self.cheat_list.update(cx, |list, cx| list.find(window, cx));
        } else {
            self.help.update(cx, |help, cx| help.open(window, cx));
        }
    }
}
