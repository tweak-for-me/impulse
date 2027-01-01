//! The user's own pins on the board, by id: added, changed, moved, deleted; and the map's pins they stand in for.

use std::rc::Rc;

use client::map::state::{Imported, PinEdit, pack_of};
use gpui_kit::Context;
use i18n::Arg;
use model::{AccountMap, Frame, Places, Point, Ref};

use super::{Attach, Board, BoardEvent, Target};
use crate::{
    Load,
    run::Fix,
    ui::{key, text::tf},
};

// A saved trainer-map position becomes an exact teleport destination.
fn position(fix: Fix, places: Places) -> Option<[f64; 3]> {
    (fix.height && (!fix.camera || places == Places::Camera)).then_some(fix.position)
}

impl Board {
    /// PIN HERE while the board still holds the same frame.
    pub fn pin_player(&mut self, map: &Ref, frame: &Frame, fix: Fix, picture: Option<Vec<u8>>, cx: &mut Context<Self>) -> Option<Target> {
        let Load::Ready(shown) = &self.map else { return None };
        if self.id.as_ref() != Some(map) || shown.frame.as_ref() != Some(frame) {
            return None;
        }
        let id = self.add_mark(frame.to_map(fix.position), position(fix, shown.places), true, cx);
        let target = self.target(id)?;
        if let Some(picture) = picture {
            self.attach(target.clone(), vec![Attach::Bytes(picture)], cx);
        }
        Some(target)
    }

    /// A new mark's card, its name to type over; `bring` moves the camera to it.
    fn show_new(&mut self, id: Rc<str>, bring: bool, cx: &mut Context<Self>) {
        self.select_mark(id, bring, cx);
        cx.emit(BoardEvent::MarkAdded);
    }

    /// MY PIN N, after the user's pins there are, in the group a new pin goes to, which shows; its card opens only on
    /// screen.
    pub fn add_mark(&mut self, at: Point, position: Option<[f64; 3]>, bring: bool, cx: &mut Context<Self>) -> Rc<str> {
        let name = tf(cx, key::MAP_PIN_NAME_NEW, &[("number", Arg::Num(self.saved.next_pin_number() as f64))]);
        let group = self.new_pin_group();
        let map = self.map.ready().cloned();
        let saved = self.content_mut(cx);
        if let Some(group) = &group {
            saved.view_mut().hide(group, false);
        }
        let id = saved.add_pin(at, map.as_deref().zip(position), name.into(), group);
        self.edited(cx);
        if self.open {
            self.show_new(id.clone(), bring, cx);
        }
        id
    }

    /// A copy's original stays hidden, out of the counts.
    pub fn delete_mark(&mut self, id: &str, cx: &mut Context<Self>) {
        // A second press before the card goes.
        if self.saved.pin(id).is_none() {
            return;
        }
        self.content_mut(cx).delete_pin(id);
        self.mark_deleted(id, cx);
    }

    pub(in crate::map) fn finish_mark(&mut self, id: &str, position: Option<[f64; 3]>, cx: &mut Context<Self>) -> bool {
        let Some(map) = self.map.ready().filter(|_| self.saves) else { return false };
        let next = match self.saved.finish_pin(id, map, position) {
            Ok(next) => next,
            Err(error) => {
                log::warn!("pin not saved: {error:#}");
                return false;
            }
        };
        self.saved = Rc::new(next);
        cx.emit(super::MapChange::Content);
        cx.emit(BoardEvent::Edited);
        if position.is_some() {
            self.mark_moved(cx);
        } else {
            self.mark_deleted(id, cx);
        }
        true
    }

    fn mark_deleted(&mut self, id: &str, cx: &mut Context<Self>) {
        // Another pin's card, the sidebar's menu deleting this one, stays.
        if self.selected_mark().is_some_and(|open| **open == *id) {
            self.deselect(cx);
        }
        self.edited(cx);
        cx.emit(BoardEvent::MarkDeleted);
    }

    /// HIDE: the map's pin `pin` is gone from the game, and its card closes; again, it shows.
    pub fn toggle_hidden(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let id = map.pins[pin].id.clone();
        self.content_mut(cx).toggle_hidden(&id);
        self.edited(cx);
        if self.layers.hides(pin) && self.selected() == Some(pin) {
            self.deselect(cx);
        }
    }

    /// SHOW ANYWAY: the map's pin `pin` shows, whoever hides it.
    pub fn show_anyway(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let id = map.pins[pin].id.clone();
        self.content_mut(cx).show_anyway(&id);
        self.edited(cx);
    }

    /// MAKE MY OWN COPY of a pack's pin `id`, opened.
    pub fn adopt_mark(&mut self, id: &str, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let (map, layers) = (map.clone(), self.layers.clone());
        let Some(copy) = self.content_mut(cx).adopt(&map, &layers, id) else { return };
        self.edited(cx);
        self.select_mark(copy, false, cx);
    }

    /// MOVE: the map's pin `pin` as one of the user's, opened, which stands in for the original, now hidden.
    pub fn clone_pin(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let map = map.clone();
        let pin = &map.pins[pin];
        let id = self.content_mut(cx).clone_pin(&map, pin);
        self.edited(cx);
        if let Some(target) = self.target(id.clone()) {
            self.attach(target, Attach::of(pin, self), cx);
        }
        self.select_mark(id, false, cx);
    }

    /// What the user's account keeps of map `id`, taken in while it is the one shown.
    pub fn import(&mut self, id: &Ref, account: &AccountMap, cx: &mut Context<Self>) -> Option<Imported> {
        let Load::Ready(map) = &self.map else { return None };
        let map = map.clone();
        if !self.on_screen(id) {
            return None;
        }
        let shown = self.open_mark().map(|mark| mark.updated);
        let imported = self.saved_mut().import(&map, account);
        if imported.added != 0 || imported.updated != 0 {
            cx.emit(super::MapChange::Content);
        } else if imported.found != 0 {
            cx.emit(super::MapChange::Progress);
        }
        self.edited(cx);
        self.settle_mark(shown, cx);
        Some(imported)
    }

    pub fn move_mark(&mut self, id: &str, at: Point, cx: &mut Context<Self>) {
        let (Load::Ready(map), None) = (&self.map, pack_of(id)) else { return };
        let map = map.clone();
        self.content_mut(cx).move_pin(id, at, &map);
        self.mark_moved(cx);
    }

    pub fn place_mark(&mut self, target: &Target, position: [f64; 3], cx: &mut Context<Self>) {
        let Some(map) = self.map.ready().filter(|map| map.frame.is_some()).cloned() else { return };
        let Some(id) = self.target_pin(target).map(|pin| pin.id.clone()) else { return };
        self.content_mut(cx).place_pin(&id, position, &map);
        self.mark_moved(cx);
    }

    fn mark_moved(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        cx.emit(BoardEvent::MarkMoved);
        cx.notify();
    }

    pub fn draft_text(&mut self, edit: PinEdit) {
        let Some(id) = self.selected_mark() else { return };
        self.draft = Some((id.clone(), edit));
    }

    pub fn finish_text(&mut self, cx: &mut Context<Self>) {
        if self.draft.is_some() {
            self.save(cx);
        }
    }

    pub fn recolor_mark(&mut self, color: u32, cx: &mut Context<Self>) {
        let Some(id) = self.selected_mark().cloned() else { return };
        self.content_mut(cx).edit_pin(&id, PinEdit::Color(color));
        self.save(cx);
        cx.notify();
    }

    pub(super) fn commit_text(&mut self) -> Option<super::MapChange> {
        let (id, edit) = self.draft.take()?;
        let pin = self.saved.pin(&id)?;
        let change = match &edit {
            PinEdit::Name(text) if text != &pin.name => super::MapChange::Content,
            PinEdit::Description(text) if text != &pin.description => super::MapChange::Note(id.clone()),
            _ => return None,
        };
        self.saved_mut().edit_pin(&id, edit);
        self.search.match_marks(&self.saved, &self.layers);
        Some(change)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{MapChange, board::Place};
    use client::storage::Paths;

    #[test]
    fn camera_estimates_stay_on_the_plane_of_a_trainers_map() {
        let fix = Fix { position: [1., 2., 3.], bearing: None, height: true, camera: true };
        assert_eq!(position(fix, Places::Trainer), None);
        assert_eq!(position(fix, Places::Camera), Some(fix.position));
        assert_eq!(position(Fix { camera: false, ..fix }, Places::Trainer), Some(fix.position));
    }

    #[test]
    fn typed_text_changes_only_its_own_pin_once_at_commit() {
        let mut board = Board::new(Paths::new(""), Default::default());
        let point = Point { x: 0.1, y: 0.2 };
        let id = board.saved_mut().add_pin(point, None, "Camp".into(), None);
        let other = board.saved_mut().add_pin(point, None, "Gate".into(), None);
        board.card = Some(Place::Mine(id.clone()));
        for text in ["C", "Ca", "Cave"] {
            board.draft_text(PinEdit::Name(text.into()));
            assert_eq!(board.saved.pin(&id).unwrap().name, "Camp");
        }
        board.card = Some(Place::Mine(other.clone()));
        assert_eq!(board.commit_text(), Some(MapChange::Content));
        assert_eq!(board.saved.pin(&id).unwrap().name, "Cave");
        assert_eq!(board.open_mark().unwrap().name, "Gate");
        assert_eq!(board.commit_text(), None);
        board.draft_text(PinEdit::Description("South".into()));
        assert_eq!(board.commit_text(), Some(MapChange::Note(other)));
        board.draft_text(PinEdit::Description("South".into()));
        assert_eq!(board.commit_text(), None);
    }
}
