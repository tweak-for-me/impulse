use client::library::{GameId, TableAction};
use futures::StreamExt;
use gpui_kit::{App, Context, Div, Entity, Window, component::h_flex, prelude::*};
use i18n::Arg;
use model::ImportStep;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, clipped, dialog, text},
};

use super::{Grid, Id, Library, TablesList, failed};
use crate::{
    library::use_tables,
    ui::{
        dialog::{Kept, headed, show_at},
        key,
        text::{t, tf, why},
    },
};

impl TablesList {
    pub(in crate::library) fn choose(library: Entity<Library>, id: &GameId, window: &mut Window, cx: &mut App) {
        let Some(game) = library.read(cx).game(id) else { return };
        let name = game.name.to_string();
        let title = tf(cx, key::CHOOSE_TITLE, &[("game", Arg::Str(&name))]);
        let grid = cx.new(|cx| Grid::new(library, Some((id.clone(), name)), None, window, cx));
        let field = grid.read(cx).filter.clone();
        let body = grid.clone();
        let close = grid.downgrade();
        let dialog = dialog(title.clone(), move |handle, window, cx| {
            let tk = tokens(cx);
            let height = (window.viewport_size().height - tk.px(144.)).clamp(tk.px(360.), tk.px(578.));
            headed(title.clone(), 720., Some(handle), body.clone(), cx).h(height).max_h_full()
        })
        .on_close(move |_, cx| {
            _ = close.update(cx, |grid, _| grid.work = None);
        });
        let handle = show_at(&field, dialog, window, cx);
        grid.update(cx, |grid, _| grid.dialog = handle);
    }
}

impl Grid {
    pub(super) fn use_picks(&mut self, picks: Vec<Id>, window: &mut Window, cx: &mut Context<Self>) {
        if self.work.is_some() || picks.is_empty() {
            return;
        }
        let Some((game, _)) = self.game.clone() else { return };
        let library = self.library.read(cx);
        let Some((source, _)) = library.table_import() else { return };
        let mut ids = Vec::new();
        let mut pending = Vec::new();
        for pick in picks {
            if let Id::Plugin(id) = &pick {
                let Some((finder, name)) = self.packs.get(id) else {
                    failed(window, cx);
                    return;
                };
                pending.push((ids.len(), name.clone(), library.registry.plugin_table(source, finder.clone(), id)));
            }
            if let Some(id) = pick.table() {
                ids.push(id.clone());
            }
        }
        if pending.is_empty() {
            if use_tables(&self.library, &game, &ids, window, cx) {
                self.dialog.close(window, cx);
            }
            return;
        }
        self.progress = Some(tf(cx, key::TABLES_LOADING, &[("file", Arg::Str(&pending[0].1))]));
        self.work = Some(cx.spawn_in(window, async move |view, cx| {
            let mut receipts = Vec::new();
            for (at, file, mut steps) in pending {
                let mut received = false;
                while let Some(step) = steps.next().await {
                    let label = match step {
                        ImportStep::Stage(stage) => stage.name,
                        ImportStep::Done(Ok(table)) => {
                            ids[at] = table.offer.id.clone();
                            receipts.push(table);
                            received = true;
                            break;
                        }
                        ImportStep::Done(Err(error)) => {
                            _ = view.update(cx, |grid, cx| {
                                grid.progress = Some(why(cx, &error));
                                grid.work = None;
                                cx.notify();
                            });
                            return;
                        }
                    };
                    _ = view.update(cx, |grid, cx| {
                        let stage = crate::ui::text::text(cx, &label);
                        grid.progress = Some(tf(cx, key::TABLES_IN_PROGRESS, &[("file", Arg::Str(&file)), ("stage", Arg::Str(&stage))]));
                        cx.notify();
                    });
                }
                if !received {
                    _ = view.update(cx, |grid, cx| {
                        grid.work = None;
                        grid.progress = Some(t(cx, key::TABLES_CHANGE_FAILED));
                        cx.notify();
                    });
                    return;
                }
            }
            _ = cx.update(|window, cx| {
                view.update(cx, |grid, cx| {
                    grid.work = None;
                    grid.progress = None;
                    if grid.dialog.is_open(cx)
                        && grid.library.update(cx, |library, cx| library.edit_tables(TableAction::Use(game), &ids, &receipts, window, cx))
                    {
                        grid.dialog.close(window, cx);
                    }
                    cx.notify();
                })
            });
        }));
        cx.notify();
    }

    pub(super) fn footer(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let mut foot = h_flex()
            .h(tk.px(56.))
            .flex_none()
            .px(tk.u(4.))
            .gap(tk.u(2.))
            .border_t_1()
            .border_color(tk.color.stroke_1)
            .text_color(tk.color.text_3);
        let picked = &self.selection.picked;
        if !picked.is_empty() {
            let library = self.library.read(cx);
            let first = match &picked[0] {
                Id::Local(id) => library.table_index().get(id).map(|table| table.name.clone()),
                Id::Plugin(id) => self.packs.get(id).map(|(_, name)| name.clone()),
                _ => None,
            }
            .unwrap_or_default();
            let key = match picked.len() {
                1 => key::PAGE_TABLE_USED,
                2 => key::CHOOSE_FIRST,
                _ => key::TABLES_USE_MANY,
            };
            let label = tf(cx, key, &[("name", Arg::Str(&first))]);
            let add = tf(cx, key::CHOOSE_ADD, &[("count", Arg::Num(picked.len() as f64))]);
            return foot.child(clipped("first", Text::Hint, label).flex_1().min_w_0()).child(self.clear_button(cx)).child(
                button("choose", add, Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press(cx.listener(|grid, _, window, cx| grid.enter(window, cx))),
            );
        }
        let empty = self.list.rows.is_empty();
        if !empty {
            foot = foot.child(
                h_flex().gap(tk.u(2.)).child(self.import_button(Variant::Ghost, Size::Md, cx)).child(self.find_button(Variant::Ghost, cx)),
            );
        }
        foot.justify_between().child(text(Text::Hint, t(cx, if empty { key::CHOOSE_NONE_HINT } else { key::CHOOSE_SEVERAL }), cx))
    }
}
