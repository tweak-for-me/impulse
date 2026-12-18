//! The user's own pins on the board, by id: added, opened, changed, moved, deleted; and the map's pins they stand in for.

use std::rc::Rc;

use client::map::state::{Imported, PinEdit, UserPin, pack_of};
use gpui_kit::Context;
use i18n::Arg;
use model::{AccountMap, Frame, Point, Ref};

use super::{Attach, Board, BoardEvent, Place, Target, plane};
use crate::{
    Load,
    ui::{key, text::tf},
};

impl Board {
    /// The pin of the user's whose card is open.
    pub fn open_mark(&self) -> Option<&UserPin> {
        self.saved.pin(self.mark.as_deref()?)
    }

    /// Opens a mark's card; `bring` also centers the view on it.
    pub fn select_mark(&mut self, id: Rc<str>, bring: bool, cx: &mut Context<Self>) {
        let Some(mark) = self.saved.pin(&id) else { return };
        if bring {
            cx.emit(BoardEvent::Bring { to: plane(mark.at), close: false });
        }
        (self.mark, self.selected) = (Some(id), None);
        cx.emit(BoardEvent::Selected);
        cx.notify();
    }

    /// One of the user's pins where the player stands, which keeps the player's game position.
    pub fn mark_player(&mut self, cx: &mut Context<Self>) {
        let (Load::Ready(map), Some(player)) = (&self.map, self.player.filter(|_| self.here)) else { return };
        let Some(at) = map.frame.as_ref().map(|frame| frame.to_map(player)) else { return };
        self.add_mark(at, Some(player), true, cx);
    }

    /// A second screen places a loose pin without changing this board's view.
    pub fn pin_player(
        &mut self,
        map: &Ref,
        frame: &Frame,
        fix: crate::run::Fix,
        quiet: bool,
        picture: Option<Vec<u8>>,
        cx: &mut Context<Self>,
    ) -> Option<Target> {
        let Load::Ready(shown) = &self.map else { return None };
        if self.id.as_ref() != Some(map) || shown.frame.as_ref() != Some(frame) {
            return None;
        }
        let id = self.insert_mark(frame.to_map(fix.position), fix.height.then_some(fix.position), (!quiet).then_some(true), cx);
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
        self.insert_mark(at, position, Some(bring), cx)
    }

    fn insert_mark(&mut self, at: Point, position: Option<[f64; 3]>, show: Option<bool>, cx: &mut Context<Self>) -> Rc<str> {
        let name = tf(cx, key::MAP_PIN_NAME_NEW, &[("number", Arg::Num((self.saved.my_pins().count() + 1) as f64))]);
        let id = if show.is_some() {
            let group = self.new_pin_group();
            let saved = self.saved_mut();
            if let Some(group) = &group {
                saved.view_mut().hide(group, false);
            }
            saved.add_pin(at, position, name.into(), group)
        } else {
            self.saved_mut().pin_quietly(at, position, name.into())
        };
        self.recount();
        self.save(cx);
        cx.emit(BoardEvent::Filtered);
        if self.open
            && let Some(bring) = show
        {
            self.show_new(id.clone(), bring, cx);
        }
        cx.notify();
        id
    }

    /// A copy's original stays hidden, out of the counts.
    pub fn delete_mark(&mut self, id: &str, cx: &mut Context<Self>) {
        // A second press before the card goes.
        if self.saved.pin(id).is_none() {
            return;
        }
        self.saved_mut().delete_pin(id);
        // Another pin's card, the sidebar's menu deleting this one, stays.
        if self.mark.as_deref() == Some(id) {
            self.mark = None;
            cx.emit(BoardEvent::Selected);
        }
        self.recount();
        self.save(cx);
        cx.emit(BoardEvent::MarkDeleted);
        cx.notify();
    }

    /// HIDE: the map's pin `pin` is gone from the game, and its card closes; again, it shows.
    pub fn toggle_hidden(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let id = map.pins[pin].id.clone();
        self.saved_mut().toggle_hidden(&id);
        self.recount();
        if self.layers.hides(pin) && self.selected == Some(pin) {
            self.deselect(cx);
        }
        self.filtered(cx);
    }

    /// SHOW ANYWAY: the map's pin `pin` shows, whoever hides it.
    pub fn show_anyway(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let id = map.pins[pin].id.clone();
        self.saved_mut().show_anyway(&id);
        self.recount();
        self.filtered(cx);
    }

    /// MAKE MY OWN COPY of a pack's pin `id`, opened.
    pub fn adopt_mark(&mut self, id: &str, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let (map, layers) = (map.clone(), self.layers.clone());
        let Some(copy) = self.saved_mut().adopt(&map, &layers, id) else { return };
        self.recount();
        self.select_mark(copy, false, cx);
        self.filtered(cx);
    }

    /// MOVE: the map's pin `pin` as one of the user's, opened, which stands in for the original, now hidden.
    pub fn clone_pin(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let map = map.clone();
        let pin = &map.pins[pin];
        let id = self.saved_mut().clone_pin(&map, pin);
        self.recount();
        if let Some(target) = self.target(id.clone()) {
            self.attach(target, Attach::of(pin, self), cx);
        }
        self.select_mark(id, false, cx);
        self.filtered(cx);
    }

    /// What the user's account keeps of map `id`, taken in while it is the one shown.
    pub fn import(&mut self, id: &Ref, account: &AccountMap, cx: &mut Context<Self>) -> Option<Imported> {
        let Load::Ready(map) = &self.map else { return None };
        let map = map.clone();
        if !self.on_screen(id) {
            return None;
        }
        let stamp = |board: &Self| board.open_mark().map(|mark| mark.updated);
        let open = stamp(self);
        let imported = self.saved_mut().import(&map, account);
        self.recount();
        self.filtered(cx);
        // The open card shows what the account changed of its pin.
        if stamp(self) != open {
            cx.emit(BoardEvent::MarkMoved);
        }
        Some(imported)
    }

    /// Moves the user's pin `id` to `at`; a game position keeps its height.
    pub fn move_mark(&mut self, id: &str, at: Point, cx: &mut Context<Self>) {
        // A pack's stays where its pack has it.
        let (Load::Ready(map), None) = (&self.map, pack_of(id)) else { return };
        let map = map.clone();
        self.saved_mut().move_pin(id, at, map.frame.as_ref());
        self.save(cx);
        cx.emit(BoardEvent::MarkMoved);
        cx.notify();
    }

    /// Puts `target`'s pin at a typed game `position`, the one way its height changes.
    pub fn place_mark(&mut self, target: &Target, position: [f64; 3], cx: &mut Context<Self>) {
        let (Load::Ready(map), Some(pin)) = (&self.map, self.target_pin(target)) else { return };
        let (map, id) = (map.clone(), pin.id.clone());
        let Some(frame) = &map.frame else { return };
        self.saved_mut().place_pin(&id, position, frame);
        self.save(cx);
        cx.emit(BoardEvent::MarkMoved);
        cx.notify();
    }

    /// A copy's FOUND marks the map's pin it stands in for.
    pub fn toggle_mark_found(&mut self, id: &str, cx: &mut Context<Self>) {
        self.saved_mut().toggle_found_mine(id);
        self.progressed(cx);
    }

    /// M: the open card's FOUND, a map pin's or a copy's.
    pub fn toggle_selected_found(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.mark.clone() {
            self.toggle_mark_found(&id, cx);
        } else if let Some(pin) = self.selected {
            self.toggle_found(pin, cx);
        }
    }

    pub fn toggle_place_found(&mut self, place: &Place, cx: &mut Context<Self>) {
        match place {
            Place::Map(pin) => self.toggle_found(*pin, cx),
            Place::Mine(id) => self.toggle_mark_found(id, cx),
        }
    }

    /// Changes the open mark; the caller saves once the edit is done.
    pub fn edit_mark(&mut self, edit: PinEdit, cx: &mut Context<Self>) {
        let Some(id) = self.mark.clone() else { return };
        let worded = matches!(edit, PinEdit::Name(_) | PinEdit::Description(_));
        self.saved_mut().edit_pin(&id, edit);
        if worded {
            self.match_marks();
            cx.emit(BoardEvent::Relisted);
        }
        cx.notify();
    }
}
