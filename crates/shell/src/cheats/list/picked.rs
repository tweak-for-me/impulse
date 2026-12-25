//! The rows picked: one by a press or the arrows, several with Ctrl and Shift.

use std::collections::BTreeSet;

use client::trainer::Line;
use gpui_kit::{Context, Modifiers, SharedString, Window};

use crate::cheats::CheatList;

pub(in crate::cheats) struct Picked {
    /// Where the arrows go on from; it has the focus.
    pub cursor: usize,
    pub trail: SharedString,
    /// Where a range starts.
    anchor: usize,
    rows: BTreeSet<usize>,
}

impl Picked {
    /// Without the rows no longer shown; none of it without its cursor.
    pub fn keep(&mut self, shown: impl Fn(usize) -> bool) -> bool {
        self.rows.retain(|&row| shown(row));
        if !shown(self.anchor) {
            self.anchor = self.cursor;
        }
        shown(self.cursor)
    }

    fn press(&mut self, index: usize, toggles: bool, range: impl FnOnce(usize) -> BTreeSet<usize>) {
        if toggles {
            if !self.rows.remove(&index) {
                self.rows.insert(index);
            }
            self.anchor = index;
        } else {
            self.rows = range(self.anchor);
        }
        self.cursor = index;
    }
}

impl CheatList {
    pub(in crate::cheats) fn cursor(&self) -> Option<usize> {
        self.picked.as_ref().map(|picked| picked.cursor)
    }

    pub(in crate::cheats) fn is_picked(&self, index: usize) -> bool {
        self.picked.as_ref().is_some_and(|picked| picked.rows.contains(&index))
    }

    /// The rows a command on `index` is about, in the sheet's order.
    pub(in crate::cheats) fn picked_rows(&self, index: usize) -> Vec<usize> {
        match &self.picked {
            Some(picked) if picked.rows.contains(&index) => picked.rows.iter().copied().collect(),
            _ => vec![index],
        }
    }

    /// Picks `index` alone.
    fn pick(&mut self, index: usize, cx: &mut Context<Self>) {
        let (Some(printed), Some(sheet)) = (&self.printed, self.sheet(cx)) else { return };
        self.picked = Some(Picked { cursor: index, trail: printed.trail(sheet, index), anchor: index, rows: [index].into() });
        cx.notify();
    }

    /// A right press on a row that is not picked picks it alone.
    pub(in crate::cheats) fn aim(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.is_picked(index) {
            self.pick(index, cx);
        }
    }

    pub(super) fn select_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.pick(index, cx);
        self.reveal = Some(index);
        self.tree_focus.focus(window, cx);
    }

    /// Ctrl takes the row in or out, Shift picks all from the last one to it.
    pub(super) fn extend(&mut self, index: usize, keys: Modifiers, window: &mut Window, cx: &mut Context<Self>) {
        if !keys.shift && !keys.control || self.picked.is_none() {
            return self.select_row(index, window, cx);
        }
        let (Some(printed), Some(sheet), Some(shown)) = (&self.printed, self.sheet(cx), &self.shown) else { return };
        let (trail, picked) = (printed.trail(sheet, index), self.picked.as_mut().expect("checked above"));
        picked.trail = trail;
        picked.press(index, !keys.shift, |anchor| {
            let place = |row: usize| shown.positions[row].unwrap_or_default();
            let (from, to) = (place(anchor).min(place(index)), place(anchor).max(place(index)));
            shown.listing.lines[from..=to].iter().filter_map(Line::row).collect()
        });
        self.reveal = Some(index);
        self.tree_focus.focus(window, cx);
        cx.notify();
    }

    /// Escape: several let go to the last one; `false` when one or none is picked.
    pub(in crate::cheats) fn let_go(&mut self, cx: &mut Context<Self>) -> bool {
        let several = self.picked.as_ref().is_some_and(|picked| picked.rows.len() > 1);
        if several && let Some(cursor) = self.cursor() {
            self.pick(cursor, cx);
        }
        several
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(picked: &Picked) -> Vec<usize> {
        picked.rows.iter().copied().collect()
    }

    #[test]
    fn ctrl_moves_the_start_of_a_range_and_shift_does_not() {
        let mut picked = Picked { cursor: 2, trail: "".into(), anchor: 2, rows: [2].into() };
        let range = |to: usize| move |from: usize| (from.min(to)..=from.max(to)).collect();
        picked.press(5, false, range(5));
        assert_eq!(rows(&picked), [2, 3, 4, 5]);
        picked.press(1, false, range(1));
        assert_eq!(rows(&picked), [1, 2], "from where it started");
        picked.press(7, true, range(7));
        assert_eq!(rows(&picked), [1, 2, 7]);
        picked.press(1, true, range(1));
        assert_eq!(rows(&picked), [2, 7]);
        picked.press(0, false, range(0));
        assert_eq!((rows(&picked), picked.cursor), (vec![0, 1], 0));
    }

    #[test]
    fn rows_no_longer_shown_are_not_picked() {
        let mut picked = Picked { cursor: 3, trail: "".into(), anchor: 1, rows: [1, 2, 3].into() };
        assert!(picked.keep(|row| row > 1));
        assert_eq!((rows(&picked), picked.anchor), (vec![2, 3], 3));
        assert!(!picked.keep(|row| row < 3));
    }
}
