//! The sidebar's packs, under My map's pins: a row each with its switch, badge, name, what it adds and hides and how
//! much of it is found, open to its pins of no group, DETAILS… and REMOVE PACK.

use std::rc::Rc;

use client::map::state::{GroupDiff, Pack};
use gpui_kit::{AnyElement, App, Context, Div, IntoElement, MouseButton, Stateful, Window, component::h_flex, hash, prelude::*};
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Size, Variant, button, checkbox, note},
};

use super::{
    Results, Sidebar,
    menu::MenuTarget,
    parts::{changed, count_note, section, tally},
};
use crate::{
    Load,
    map::{
        board::{Board, Target},
        packs::{OnCompare, details, pack_badge},
    },
    ui::{
        dialog::show,
        key, pressed_again, say,
        text::{failed, t},
    },
};

impl Sidebar {
    pub(super) fn packs_section(&self, board: &Board, sections: &Results, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        for (index, pack) in board.saved.packs().iter().enumerate() {
            let id = &pack.about.id;
            let matches = sections.packs.get(id);
            let pins = matches.map(|found| found.count).unwrap_or_default();
            let counted = self.manage || !sections.filtered;
            let hidden = board.layers.pack_hides.get(id.as_str()).copied().filter(|_| counted).unwrap_or(0);
            if pins.total == 0 && hidden == 0 && !self.manage {
                continue;
            }
            let note = h_flex()
                .gap(tokens(cx).u(2.))
                .child(changed(GroupDiff { added: pins.total, hidden }, cx))
                .when(pins.found > 0, |row| row.child(count_note(tally(pins), cx)));
            let (on, open) = (board.saved.pack_on(id), self.packs_open.contains(id));
            rows.push(Self::pack_header(index, pack, (on, open), note, cx).into_any_element());
            if !open {
                continue;
            }
            if let Some(loose) = matches.map(|pack| &pack.loose).filter(|pins| !pins.is_empty()) {
                let list = (("map-pack-pins", hash(id)), pack.about.name.clone().into());
                rows.push(self.pins_list(list, loose, on, sections.selected(board, loose), cx));
            }
            rows.push(self.actions(index, id.clone(), cx));
        }
        rows
    }

    /// The pack's switch, badge and name with `note`; a press folds it.
    fn pack_header(index: usize, pack: &Pack, (on, open): (bool, bool), note: Div, cx: &Context<Self>) -> Stateful<Div> {
        let (id, name) = (&pack.about.id, &pack.about.name);
        let (switched, folded) = (id.clone(), id.clone());
        let toggle = checkbox(("map-pack-check", index), name.clone(), on, cx)
            .on_press(cx.listener(move |sidebar, _, _, cx| sidebar.board.update(cx, |board, cx| board.toggle_pack(&switched, cx))));
        let fold = cx.listener(move |sidebar, _, _, cx| {
            if !sidebar.packs_open.remove(&folded) {
                sidebar.packs_open.insert(folded.clone());
            }
            cx.notify();
        });
        section(("map-pack", index), open, Some(pack_badge(pack)), name.clone(), note, Some(toggle), fold, cx)
            .on_mouse_down(MouseButton::Right, Self::on_right(MenuTarget::Pack(id.clone()), cx))
    }

    /// DETAILS… and REMOVE PACK, pressed twice.
    fn actions(&self, index: usize, id: String, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let shown = id.clone();
        let details = button(("map-pack-details", index), t(cx, key::MAP_PACK_DETAILS), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(move |sidebar, _, window, cx| sidebar.show_details(&shown, window, cx)));
        let again = self.removing.as_ref() == Some(&id);
        let label = t(cx, if again { key::MAP_PACK_REMOVE_AGAIN } else { key::MAP_PACK_REMOVE });
        let press = cx.listener(move |sidebar, _, window, cx| {
            if pressed_again(&mut sidebar.removing, id.clone())
                && let Some(target) = sidebar.board.read(cx).map_target()
            {
                sidebar.drop_pack(&target, &id, window, cx);
            }
            cx.notify();
        });
        let remove = button(("map-pack-remove", index), label, Variant::Ghost, Role::Danger, Size::Sm, cx).flex_1().on_press(press);
        h_flex().mx(tk.u(6.)).mt(tk.u(1.)).mb(tk.u(1.5)).gap(tk.u(2.)).child(details.flex_1()).child(remove).into_any_element()
    }

    /// DETAILS of pack `id`, over the map shown.
    pub(super) fn show_details(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let (Load::Ready(map), Some(pack)) = (&board.map, board.saved.pack(id)) else { return };
        let compare = board.can_compare(id).then(|| {
            let board = self.board.downgrade();
            Rc::new(move |_: &mut Window, cx: &mut App| _ = board.update(cx, |board, cx| board.start_compare(cx))) as OnCompare
        });
        let dialog = details(pack.clone(), map, compare, cx);
        show(dialog, window, cx);
    }

    /// Removes pack `id` of `target`'s map; a failure is a toast.
    pub(super) fn drop_pack(&mut self, target: &Target, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.removing = None;
        if let Err(failure) = self.board.update(cx, |board, cx| board.remove_pack(target, id, cx)) {
            log::warn!("a pack not removed: {failure}");
            say(note(failed(cx, key::MAP_PACK_NOT_REMOVED, &failure)).role(Role::Danger), window, cx);
        }
    }
}
