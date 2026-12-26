//! A reveal mounts just the target in addition to the viewport. The row requests scroll after layout.

use client::trainer::Line;
use gpui_kit::{Context, Focusable, KeyDownEvent, Modifiers, Window};

use crate::cheats::{CheatList, view::Scope};

impl CheatList {
    pub(in crate::cheats) fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_text(window, cx);
        if self.edited(cx).is_none() {
            self.set_scope(Scope::All, cx);
        }
    }

    pub(in crate::cheats) fn clear_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shown = None;
        self.filter.update(cx, |field, cx| field.set_value("", window, cx));
        cx.notify();
    }

    pub(in crate::cheats) fn show_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_filters(window, cx);
        self.to_trainer(cx, |trainers, game, cx| trainers.reveal(game, index, cx));
        self.select_row(index, window, cx);
    }

    /// Neither a tab nor Show them leaves rows out.
    fn is_whole(&self) -> bool {
        !self.only_refused && self.shown.as_ref().is_none_or(|shown| shown.scope == Scope::All || shown.editing)
    }

    /// A found row without the typed text: on its tab, or in its place in the whole list.
    fn land(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_whole() {
            return self.show_row(index, window, cx);
        }
        self.clear_text(window, cx);
        self.select_row(index, window, cx);
    }

    /// A press on the row beside its controls: while a collection is edited it goes in or out.
    pub(in crate::cheats) fn press_row(&mut self, index: usize, keys: Modifiers, window: &mut Window, cx: &mut Context<Self>) {
        self.extend(index, keys, window, cx);
        if self.edited(cx).is_some() && !keys.modified() {
            self.toggle_member(index, cx);
        }
    }

    pub(in crate::cheats) fn toggle_member(&mut self, index: usize, cx: &mut Context<Self>) {
        self.to_edited(cx, |sheet, collection| sheet.toggle_members(&[index], collection));
    }

    /// A press on its name: it is shown in its place, or its branch folds.
    pub(in crate::cheats) fn press_name(&mut self, index: usize, keys: Modifiers, window: &mut Window, cx: &mut Context<Self>) {
        if keys.modified() || self.edited(cx).is_some() {
            return self.press_row(index, keys, window, cx);
        }
        self.pick_row(index, window, cx);
    }

    pub(in crate::cheats) fn pick_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown.as_ref().is_some_and(|s| s.filtering) {
            return self.land(index, window, cx);
        }
        self.select_row(index, window, cx);
        if let Some(id) = self.sheet(cx).and_then(|sheet| sheet.branch(index)).map(str::to_owned) {
            self.toggle_fold(&id, cx);
        }
    }

    pub(super) fn navigate(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (keys, key) = (event.keystroke.modifiers, event.keystroke.key.as_str());
        let ranges = matches!(key, "down" | "up" | "home" | "end") && keys == Modifiers::shift();
        if keys.modified() && !ranges || self.menu.is_some() || self.hotkeys.read(cx).active_cap().is_some() {
            return;
        }
        let acted = if self.filter.read(cx).focus_handle(cx).is_focused(window) {
            !ranges && self.key_in_filter(key, window, cx)
        } else if self.tree_focus.is_focused(window) {
            self.key_on_rows(key, keys, window, cx)
        } else {
            // The strip and the members' fields too.
            let left = key == "escape" && self.leave_edit(cx);
            if left {
                self.tree_focus.focus(window, cx);
            }
            left
        };
        if acted {
            cx.stop_propagation();
        }
    }

    fn key_in_filter(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match key {
            "escape" => return self.escape(window, cx),
            "down" | "enter" => {}
            _ => return false,
        }
        let Some(shown) = &self.shown else { return false };
        match shown.listing.lines.iter().find_map(Line::row) {
            Some(first) if key == "enter" => self.land(first, window, cx),
            Some(first) => self.extend(first, Modifiers::none(), window, cx),
            None => {}
        }
        true
    }

    fn key_on_rows(&mut self, key: &str, keys: Modifiers, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if key == "escape" {
            return self.escape(window, cx);
        }
        let Some(shown) = &self.shown else { return false };
        let lines = &shown.listing.lines;
        let at = self.cursor().and_then(|row| shown.positions[row]);
        let next = match key {
            "up" => lines[..at.unwrap_or(lines.len())].iter().rev().find_map(Line::row),
            "down" => lines[at.map_or(0, |at| at + 1)..].iter().find_map(Line::row),
            "home" => lines.iter().find_map(Line::row),
            "end" => lines.iter().rev().find_map(Line::row),
            _ => return self.key_on_row(key, window, cx),
        };
        if let Some(row) = next {
            self.extend(row, keys, window, cx);
        }
        true
    }

    /// What `key` does to the row the cursor is on.
    fn key_on_row(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(row) = self.cursor() else { return false };
        let (Some(shown), Some(sheet)) = (&self.shown, self.sheet(cx)) else { return false };
        let folded = sheet.branch(row).map(|id| sheet.folded.contains(id));
        let waits = !sheet.unsupported(row) && sheet.waits(row);
        match (key, sheet.parent(row)) {
            ("enter" | "space", _) if shown.editing => self.toggle_member(row, cx),
            ("enter", _) if shown.filtering => self.land(row, window, cx),
            ("enter", Some(parent)) if waits => self.show_row(parent, window, cx),
            ("left" | "right", _) if !shown.filtering && folded == Some(key == "right") => self.pick_row(row, window, cx),
            ("left", Some(parent)) if self.is_whole() || shown.contains(parent) => self.land(parent, window, cx),
            ("enter", _) if folded.is_some() => self.pick_row(row, window, cx),
            _ => return false,
        }
        true
    }

    /// Takes back one thing: the typed text, else Show them, else the picked rows, else the edit.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.shown.as_ref().is_some_and(|shown| shown.typed) {
            self.clear_text(window, cx);
        } else if self.only_refused {
            (self.only_refused, self.shown) = (false, None);
            cx.notify();
        } else {
            return self.let_go(cx) || self.leave_edit(cx);
        }
        true
    }
}
