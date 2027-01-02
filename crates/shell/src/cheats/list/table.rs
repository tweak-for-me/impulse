//! A game whose trainer is a file the user imported: the empty tab that asks for one, and the strip over its list.

use client::{
    library::Game,
    trainer::{Counts, Sheet},
};
use gpui_kit::{
    Context, Div, IntoElement, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, button_with_icon, clipped, frame, icon, panel, rows, text, tile},
};

use crate::{
    cheats::CheatList,
    library::{choose_for, find_for, import, use_tables},
    ui::{
        assets::Icon,
        key,
        text::{day, t, text as said, tf},
    },
};

impl CheatList {
    /// The empty tab of a game whose engine runs imports: `None` for any other, which has the plain notice.
    pub(super) fn no_table(&self, game: &Game, cx: &Context<Self>) -> Option<Div> {
        let (source, kind) = self.library.read(cx).import_kind(game.engine.as_ref()?)?;
        let tk = tokens(cx);
        let shelf = self.library.read(cx);
        let matches = shelf.named_tables();
        let find = shelf.sites().next().is_some();
        let named = !matches.is_empty();
        let choose = shelf.can_choose();
        let (library, id, source) = (self.library.clone(), game.id.clone(), source.clone());
        let action = |primary| if primary { (Variant::Solid, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
        let (face, role) = action(!find && !choose);
        let pick = button_with_icon("import-table", t(cx, key::PAGE_TABLE_IMPORT), Icon::FileImport.path(), face, role, Size::Md, cx)
            .on_press(move |_, _, cx| import(&library, Some(id.clone()), source.clone(), None, cx));
        let (library, id) = (self.library.clone(), game.id.clone());
        let (face, role) = action(find && !named);
        let search = shelf.find_tables_button(face, role, cx).on_press(move |_, window, cx| find_for(&library, &id, window, cx));
        let (library, id) = (self.library.clone(), game.id.clone());
        let (face, role) = action(!find && !named);
        let all = button_with_icon(
            "choose-tables",
            t(cx, if named { key::PAGE_TABLES_ALL_YOURS } else { key::TABLES_FIND_MORE }),
            Icon::Table.path(),
            face,
            role,
            Size::Md,
            cx,
        )
        .on_press(move |_, window, cx| choose_for(&library, &id, window, cx));
        let actions = h_flex().flex_wrap().justify_center().gap(tk.u(2.));
        let actions = if !find {
            actions.when(choose, |row| row.child(all)).child(pick).child(search)
        } else if named {
            actions.child(all).child(search).child(pick)
        } else {
            actions.child(search).when(choose, |row| row.child(all)).child(pick)
        };
        let title = tf(cx, key::CHEATS_TABLE_TITLE, &[("game", Arg::Str(&game.name))]);
        let mut card = panel(cx).flex().flex_col().items_center().gap(tk.u(3.)).px(tk.u(6.)).py(tk.u(5.)).min_h(tk.px(334.));
        if named {
            let hint = tf(cx, key::PAGE_TABLES_NAMED, &[("count", Arg::Num(matches.len() as f64))]);
            let choices = shelf.table_suggestions().enumerate().map(|(at, (table, meta))| {
                let (library, id, table_id) = (self.library.clone(), game.id.clone(), table.id.clone());
                let (face, role) = action(at == 0);
                h_flex()
                    .id(("match", at))
                    .h(tk.px(50.))
                    .pl(tk.u(3.5))
                    .pr(tk.u(2.5))
                    .gap(tk.u(3.))
                    .child(icon(Icon::Table.path(), 16., tk.color.text_3))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(clipped("name", Text::Name, SharedString::from(table.name.clone())).text_color(tk.color.text_1))
                            .child(clipped("info", Text::Hint, meta).text_color(tk.color.text_3)),
                    )
                    .child(button("use", t(cx, key::PAGE_TABLE_USE), face, role, Size::Sm, cx).on_press(move |_, window, cx| {
                        use_tables(&library, &id, std::slice::from_ref(&table_id), window, cx);
                    }))
            });
            card = card
                .child(
                    v_flex()
                        .items_center()
                        .gap(tk.u(1.))
                        .child(text(Text::Lead, title, cx).text_color(tk.color.text_1))
                        .child(text(Text::Body, hint, cx).text_center().text_color(tk.color.text_2)),
                )
                .child(frame(cx).w_full().max_w(tk.px(560.)).child(rows().flush().rows(choices)));
        } else {
            card = card
                .child(v_flex().flex_1())
                .child(tile(Role::Neutral, 44., cx).child(icon(Icon::FilePlus.path(), 20., tk.color.text_2)))
                .child(text(Text::Lead, title, cx).text_center().text_color(tk.color.text_1))
                .when_some(kind.about.as_ref(), |card, about| {
                    let about = said(cx, about);
                    let line = if find { about } else { tf(cx, key::TABLES_NONE_HINT, &[("about", Arg::Str(&about))]) };
                    card.child(text(Text::Body, line, cx).max_w(tk.px(420.)).text_center().text_color(tk.color.text_2))
                });
        }
        Some(
            card.child(actions)
                .child(v_flex().flex_1())
                .child(text(Text::Eyebrow, t(cx, key::CHEATS_TABLE_DROP), cx).text_color(tk.color.text_4)),
        )
    }

    /// Over the list of an imported trainer: what the file is and how much of it can be used. `None` when its engine
    /// is off, which leaves nothing to say it by.
    pub(super) fn table_header(&self, game: &Game, sheet: &Sheet, cx: &Context<Self>) -> Option<impl IntoElement> {
        let from = game.trainer_from().filter(|from| from.record.is_none())?;
        let library = self.library.read(cx);
        let (_, kind) = library.import_kind(&from.offer.engine)?;
        let imported = library.imported(&from.offer.id);
        let tk = tokens(cx);
        let dot = || text(Text::Meta, "·", cx);
        let mut about = h_flex().flex_wrap().gap_x(tk.u(2.)).gap_y(tk.u(1.)).text_color(tk.color.text_3);
        about = about.child(text(Text::Meta, said(cx, &kind.name), cx)).child(dot()).child(text(
            Text::Meta,
            t(cx, if from.asset.is_some() { key::CHOOSE_PLUGIN } else { key::PAGE_TABLE_YOURS }),
            cx,
        ));
        if let Some(imported) = imported {
            about = about.child(dot()).child(text(Text::Meta, SharedString::from(imported.filename.clone()), cx));
            if let Some(day) = imported.imported.and_then(|secs| day(cx, secs)) {
                about = about.child(dot()).child(text(Text::Meta, tf(cx, key::CHEATS_TABLE_IMPORTED, &[("day", Arg::Str(&day))]), cx));
            }
        }
        let Counts { work, wait, unsupported } = sheet.counts();
        let count = |key, count: usize| tf(cx, key, &[("count", Arg::Num(count as f64))]);
        let mut parts = Vec::with_capacity(4);
        if work > 0 {
            parts.push(text(Text::Meta, count(key::CHEATS_TABLE_WORK, work), cx).text_color(tk.color.success.ink));
        }
        if wait > 0 {
            parts.push(text(Text::Meta, count(key::CHEATS_TABLE_WAIT, wait), cx));
        }
        if unsupported > 0 {
            let kinds = self.printed.as_ref().map_or("", |printed| printed.unsupported.as_str());
            let said = if kinds.is_empty() {
                count(key::CHEATS_UNSUPPORTED_COUNT, unsupported)
            } else {
                tf(cx, key::CHEATS_UNSUPPORTED_FOLD, &[("count", Arg::Num(unsupported as f64)), ("kinds", Arg::Str(kinds))])
            };
            parts.push(text(Text::Meta, said, cx));
        }
        if let Some(off) = &kind.off {
            parts.push(text(Text::Meta, said(cx, off), cx));
        }
        let mut counts = h_flex().flex_wrap().gap_x(tk.u(2.)).gap_y(tk.u(1.)).text_color(tk.color.text_3);
        for (at, part) in parts.into_iter().enumerate() {
            counts = counts.when(at > 0, |counts| counts.child(dot())).child(part);
        }
        Some(panel(cx).px(tk.u(3.5)).py(tk.u(2.5)).child(v_flex().gap(tk.u(1.)).child(about).child(counts)))
    }
}
