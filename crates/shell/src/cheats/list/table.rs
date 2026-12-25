//! A game whose trainer is a file the user imported: the empty tab that asks for one, and the strip over its list.

use client::{
    library::Game,
    trainer::{Counts, Sheet},
};
use gpui_kit::{
    Context, Div, IntoElement, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button_with_icon, icon, panel, text, tile},
};

use crate::{
    cheats::CheatList,
    library::import,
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
        let (library, id, source) = (self.library.clone(), game.id.clone(), source.clone());
        let pick = button_with_icon(
            "import-table",
            t(cx, key::PAGE_TABLE_IMPORT),
            Icon::FileImport.path(),
            Variant::Solid,
            Role::Accent,
            Size::Md,
            cx,
        )
        .on_press(move |_, _, cx| import(&library, Some(id.clone()), source.clone(), None, cx));
        Some(
            panel(cx)
                .flex()
                .flex_col()
                .items_center()
                .gap(tk.u(3.5))
                .px(tk.u(6.))
                .py(tk.u(14.))
                .child(tile(Role::Neutral, 48., cx).child(icon(Icon::FilePlus.path(), 22., tk.color.text_2)))
                .child(
                    text(Text::Title, tf(cx, key::CHEATS_TABLE_TITLE, &[("game", Arg::Str(&game.name))]), cx)
                        .text_center()
                        .text_color(tk.color.text_1),
                )
                .when_some(kind.about.as_ref(), |card, about| {
                    card.child(text(Text::Body, said(cx, about), cx).max_w(px(420.)).text_center().text_color(tk.color.text_3))
                })
                .child(pick)
                .child(text(Text::Meta, t(cx, key::CHEATS_TABLE_DROP), cx).text_color(tk.color.text_4)),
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
        about =
            about.child(text(Text::Meta, said(cx, &kind.name), cx)).child(dot()).child(text(Text::Meta, t(cx, key::PAGE_TABLE_YOURS), cx));
        if let Some(imported) = imported {
            let file = imported.file.as_ref().and_then(|file| file.file_name()).map(|name| name.to_string_lossy().into_owned());
            about = about.child(dot()).child(text(Text::Meta, SharedString::from(file.unwrap_or_else(|| imported.name.clone())), cx));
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
