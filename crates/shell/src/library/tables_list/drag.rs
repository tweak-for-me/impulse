use std::{cell::OnceCell, rc::Rc, time::Instant};

use client::library::{GroupId, ImportInto};
use gpui_kit::{Context, Div, DragMoveEvent, ExternalPaths, Pixels, SharedString, Stateful, Window, prelude::*, px};
use i18n::Arg;
use model::Ref;
use tweak_ui::{
    tokens,
    widgets::{GroupRow, drag_card},
};

use super::{Grid, Id, TablesList};
use crate::ui::{
    assets::Icon,
    key,
    text::{t, tf},
};

pub(super) type Dragged = Rc<OnceCell<Vec<Ref>>>;

impl Grid {
    pub(super) fn draggable(&self, face: Stateful<Div>, id: &Id, label: SharedString, cx: &Context<Self>) -> Stateful<Div> {
        let view = cx.entity();
        let count = if self.selection.selected(id) { self.selection.count() } else { "1".into() };
        let moving = cx
            .dragged::<Dragged>()
            .and_then(|d| d.get())
            .is_some_and(|ids| if ids.len() == 1 { ids.first() == id.table() } else { self.selection.selected(id) });
        let preview = drag_card(label, count).glyph(Icon::Table.path()).drag();
        let id = id.clone();
        face.when(moving, |row| row.opacity(0.4)).on_drag(Dragged::default(), move |drag, offset, window, cx| {
            drag.get_or_init(|| view.read(cx).ids(Some(&id)));
            preview(drag, offset, window, cx)
        })
    }

    pub(super) fn target(&self, face: GroupRow, group: Option<GroupId>, game: bool, cx: &Context<Self>) -> GroupRow {
        let hint = if game { t(cx, key::GROUP_JOINS) } else { SharedString::default() };
        let mut face = face.accepts::<Dragged>(None, hint);
        if let Some(files) = cx.dragged::<ExternalPaths>()
            && let Some(label) = self.drop_hint.get_or_init(|| {
                crate::drop::table_source(files.paths(), self.library.read(cx).import_kinds())?;
                Some(tf(cx, key::GROUP_DROP, &[("count", Arg::Num(files.paths().len() as f64))]))
            })
        {
            face = face.accepts::<ExternalPaths>(Some(Icon::FileImport.path()), label.clone());
        }
        face.on_drop(cx.listener(move |grid, drag: &Dragged, window, cx| {
            if let Some(ids) = drag.get() {
                grid.move_to(ids, group, window, cx);
            }
            cx.stop_propagation();
        }))
        .on_drop(cx.listener(move |grid, files: &ExternalPaths, _, cx| {
            grid.drop_paths(files, group, cx);
            cx.stop_propagation();
        }))
    }

    pub(super) fn drop_paths(&self, files: &ExternalPaths, group: Option<GroupId>, cx: &mut Context<Self>) {
        let Some(source) = crate::drop::table_source(files.paths(), self.library.read(cx).import_kinds()) else { return };
        let into = group.map_or(ImportInto::NoGroup, ImportInto::Group);
        self.library.update(cx, |lib, cx| lib.import_files(source, files.paths().to_vec(), into, cx));
    }
}

impl TablesList {
    pub(super) fn dragged<T>(&mut self, event: &DragMoveEvent<T>, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.scroll.bounds();
        let p = event.event.position;
        let tk = tokens(cx);
        let top = view.top().max(event.bounds.top()) + tk.px(75.);
        let step =
            if p.x < event.bounds.left() || p.x > event.bounds.right() { px(0.) } else { speed(p.y, top, view.bottom(), tk.px(36.)) };
        // Stop at the first group, not at the engine settings above it.
        let limit = (self.scroll.offset().y + view.top() - event.bounds.top()).min(px(0.));
        if self.edge.replace((step, limit)).is_none() {
            let now = Instant::now();
            cx.on_next_frame(window, move |view, window, cx| view.advance(now, window, cx));
        }
    }

    fn advance(&mut self, last: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let Some((step, limit)) = self.edge.take() else { return };
        if step == px(0.) || (cx.dragged::<Dragged>().is_none() && cx.dragged::<ExternalPaths>().is_none()) {
            return;
        }
        let mut offset = self.scroll.offset();
        let now = Instant::now();
        let amount = step * (now - last).as_secs_f32().min(0.05);
        let next = (offset.y + amount).clamp(-self.scroll.max_offset().y, limit.max(offset.y));
        if next == offset.y {
            return;
        }
        offset.y = next;
        self.scroll.set_offset(offset);
        self.edge = Some((step, limit));
        cx.notify();
        cx.on_next_frame(window, move |view, window, cx| view.advance(now, window, cx));
    }
}

fn speed(y: Pixels, top: Pixels, bottom: Pixels, band: Pixels) -> Pixels {
    ((top + band - y).clamp(px(0.), band) - (y + band - bottom).clamp(px(0.), band)) * 18.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_past_the_edge_caps_the_speed_and_returning_to_the_rows_stops_it() {
        let step = |y| speed(px(y), px(250.), px(750.), px(36.));
        assert_eq!(step(310.), px(0.));
        assert_eq!(step(268.), -step(732.));
        assert!(step(268.) > px(0.));
        assert_eq!(step(820.), step(750.));
        assert_eq!(step(150.), step(250.));
    }
}
