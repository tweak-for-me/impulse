//! Settings, Sources: the tables the user imported.

use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Pixels, Render, SharedString, Window,
    component::{h_flex, v_flex},
    div, hash,
    prelude::*,
    px, relative,
};
use i18n::{Arg, Key};
use model::{Imported, Ref, Trust};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        DialogHandle, Press, Size, Variant, WithTip, button, button_with_icon, clipped, dialog, hint, icon, icon_button, rows, text,
    },
};

use super::{Library, ask_trust, save_trust, tables::toast_failure};
use crate::ui::{
    assets::Icon,
    dialog::{Kept, card, message, show},
    key, line_height, section_head,
    text::{Texts, day, t, tf},
};

const ICON_SIDE: f32 = 28.;
const CODE_SIZE: Size = Size::Sm;

/// The imported tables, newest first, each with what it serves and its actions.
pub struct TablesList {
    library: Entity<Library>,
    dialog: Option<DialogHandle>,
    revision: u64,
}

impl TablesList {
    pub fn new(library: Entity<Library>, cx: &mut Context<Self>) -> Self {
        cx.subscribe(&library, |view, _, _: &super::TablesChanged, cx| {
            view.revision += 1;
            cx.notify();
        })
        .detach();
        Self { library, dialog: None, revision: 0 }
    }

    fn height(cx: &App) -> Pixels {
        let tk = tokens(cx);
        let line = |role| line_height(role, cx);
        let info = line(Text::Name).max(line(Text::Meta)) + tk.u(1.) + line(Text::Hint);
        let actions = px(tk.character.controls[CODE_SIZE as usize].height.max(ICON_SIDE));
        info.max(actions) + tk.u(3.) * 2.
    }

    fn games(library: &Library) -> Vec<Option<String>> {
        let Some(list) = library.list() else { return Vec::new() };
        let imports = library.imports();
        let groups = list.keeping_many(imports.iter().map(|table| &table.offer.id));
        imports
            .iter()
            .map(|table| {
                let games = &groups[&table.offer.id];
                (!games.is_empty()).then(|| games.iter().map(|game| &*game.name).collect::<Vec<_>>().join(", "))
            })
            .collect()
    }

    fn about(imported: &Imported, games: Option<&str>, cx: &App) -> SharedString {
        let serves = match games {
            None => t(cx, key::SOURCES_TABLE_SERVES_NONE),
            Some(names) => tf(cx, key::SOURCES_TABLE_SERVES, &[("games", Arg::Str(names))]),
        };
        let when =
            imported.imported.and_then(|secs| day(cx, secs)).map(|day| tf(cx, key::CHEATS_TABLE_IMPORTED, &[("day", Arg::Str(&day))]));
        let file =
            imported.file.as_ref().and_then(|file| file.file_name()).map(|name| SharedString::from(name.to_string_lossy().into_owned()));
        let parts: Vec<SharedString> = [Some(serves), when, file].into_iter().flatten().collect();
        parts.join(" · ").into()
    }

    fn row(&self, imported: &Imported, name: SharedString, about: SharedString, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let code = imported.code.as_ref().map(|code| {
            let (label, ink) = match code.trust {
                Trust::Trusted => (key::SOURCES_TABLE_CODE_TRUSTED, tk.color.success.ink),
                Trust::Unasked | Trust::KeptOff => (key::SOURCES_TABLE_CODE_OFF, tk.color.text_3),
            };
            clipped("table-code", Text::Meta, t(cx, label)).text_color(ink).flex_none().max_w(relative(0.5))
        });
        let name = clipped("table-name", Text::Name, name).text_color(tk.color.text_1).min_w_0();
        let info = v_flex()
            .flex_1()
            .min_w_0()
            .gap(tk.u(1.))
            .child(h_flex().gap(tk.u(2.)).child(name).children(code))
            .child(clipped("table-info", Text::Hint, about).text_color(tk.color.text_3));
        h_flex().gap(tk.u(3.)).child(icon(Icon::FileText.path(), 17., tk.color.text_3)).child(info).child(self.actions(imported, cx))
    }

    fn actions(&self, imported: &Imported, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let square = |id: &'static str, label: Key, glyph: Icon| {
            icon_button(id, t(cx, label), icon(glyph.path(), 14., tk.color.text_3), ICON_SIDE, cx).tipped()
        };
        let (library, trainer) = (self.library.clone(), imported.offer.id.clone());
        let replace = square("sources-table-replace", key::SOURCES_TABLE_REPLACE, Icon::FileImport)
            .on_press(move |_, _, cx| crate::library::replace_file(&library, trainer.clone(), cx));
        let show = imported.file.clone().map(|path| {
            square("sources-table-show", key::SOURCES_TABLE_SHOW, Icon::Folder).on_press(move |_, _, cx| cx.reveal_path(&path))
        });
        let trainer = imported.offer.id.clone();
        let delete = square("sources-table-delete", key::SOURCES_TABLE_DELETE, Icon::Trash)
            .on_press(cx.listener(move |view, _, window, cx| view.confirm(&trainer, window, cx)));
        h_flex().flex_none().gap(tk.u(1.)).children(Self::trust_button(imported, cx)).child(replace).children(show).child(delete)
    }

    /// Trusts the table's code or keeps it off, when it has any: trusting asks with what the code can do, keeping it off
    /// needs no question.
    fn trust_button(imported: &Imported, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let trusted = imported.code.as_ref()?.trust == Trust::Trusted;
        let (trainer, revision) = (imported.offer.id.clone(), imported.offer.revision.clone()?);
        let caption = t(cx, if trusted { key::SOURCES_TABLE_CODE_KEEP_OFF } else { key::SOURCES_TABLE_CODE_TRUST });
        let button = button("sources-table-code", caption, Variant::Outline, Role::Neutral, CODE_SIZE, cx);
        Some(button.on_press(cx.listener(move |view, _, window, cx| {
            if trusted {
                save_trust(&view.library, &trainer, &revision, false, window, cx);
            } else if !view.dialog.is_open(cx)
                && let Some(table) = view.library.read(cx).imported(&trainer)
                && table.offer.revision.as_ref() == Some(&revision)
            {
                view.dialog = ask_trust(&view.library, &table.clone(), window, cx);
            }
        })))
    }

    fn confirm(&mut self, trainer: &Ref, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx) {
            return;
        }
        let library = self.library.read(cx);
        let Some(imported) = library.imported(trainer) else { return };
        let offer = imported.offer.clone();
        let names: Vec<_> = library.list().into_iter().flat_map(|list| list.keeping(trainer)).map(|game| &*game.name).collect();
        let title = tf(cx, key::SOURCES_TABLE_DELETE_TITLE, &[("name", Arg::Str(&imported.name))]);
        let serves = match names.len() {
            0 => t(cx, key::SOURCES_TABLE_DELETE_SERVES_NONE),
            count => tf(cx, key::SOURCES_TABLE_DELETE_SERVES, &[("count", Arg::Num(count as f64)), ("games", Arg::Str(&names.join(", ")))]),
        };
        let (goes, yes, no) = (t(cx, key::SOURCES_TABLE_DELETE_GOES), t(cx, key::SOURCES_TABLE_DELETE), t(cx, key::CANCEL));
        let library = self.library.clone();
        let asked = dialog(title.clone(), move |handle, _, cx| {
            let (cancel, sure) = (handle.clone(), handle.clone());
            let (library, offer) = (library.clone(), offer.clone());
            let buttons = [
                button("sources-table-delete-no", no.clone(), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, window, cx| cancel.close(window, cx)),
                button("sources-table-delete-yes", yes.clone(), Variant::Solid, Role::Danger, Size::Md, cx).on_press(
                    move |_, window, cx| {
                        if !sure.is_open(cx) {
                            return;
                        }
                        sure.close(window, cx);
                        let deleted = library.update(cx, |library, cx| library.delete(&offer, cx));
                        toast_failure(deleted, key::SOURCES_TABLE_NOT_DELETED, window, cx);
                    },
                ),
            ];
            let body = v_flex().gap(tokens(cx).u(2.)).child(serves.clone()).child(goes.clone());
            card(title.clone(), Some(handle), message(body, buttons, cx), cx).tile(Icon::Trash.path(), Role::Danger)
        });
        self.dialog = show(asked, window, cx);
    }
}

impl Render for TablesList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let library = self.library.clone();
        let Some((source, _)) = library.read(cx).import_kinds().first() else { return div().into_any_element() };
        let source = source.clone();
        let imports = self.library.read(cx).imports();

        let import = button_with_icon(
            "sources-tables-import",
            t(cx, key::PAGE_TABLE_IMPORT),
            Icon::FileImport.path(),
            Variant::Outline,
            Role::Neutral,
            Size::Sm,
            cx,
        )
        .on_press(move |_, _, cx| crate::library::import(&library, None, source.clone(), None, cx));
        let header = section_head(key::PAGE_TABLES, imports.len(), cx).child(import);
        let body = if imports.is_empty() {
            nothing(cx).into_any_element()
        } else {
            let count = imports.len();
            let names = window.use_keyed_state(("table-games", self.revision), cx, |_, cx| Self::games(self.library.read(cx)));
            let library = self.library.clone();
            let key = move |at: usize, cx: &App| hash(&library.read(cx).imports()[at].offer.id).into();
            let version = hash(&(self.revision, cx.global::<Texts>().revision()));
            let row = cx.processor(move |view, at: usize, window, cx| {
                let labels = window.use_keyed_state(("table-text", version), cx, |_, cx| {
                    let table = &view.library.read(cx).imports()[at];
                    let games = names.read(cx).get(at).and_then(Option::as_deref);
                    (SharedString::from(table.name.clone()), Self::about(table, games, cx))
                });
                let (name, about) = labels.read(cx);
                view.row(&view.library.read(cx).imports()[at], name.clone(), about.clone(), cx)
            });
            rows().flush().uniform("tables", count, Self::height(cx), key, row).into_any_element()
        };
        v_flex().child(header).child(body).into_any_element()
    }
}

/// In the list's place while it is empty.
fn nothing(cx: &App) -> Div {
    let tk = tokens(cx);
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .gap(tk.u(1.))
        .child(text(Text::Name, t(cx, key::SOURCES_TABLES_EMPTY), cx).text_color(tk.color.text_2))
        .child(hint(t(cx, key::SOURCES_TABLES_EMPTY_HINT), cx));
    h_flex().gap(tk.u(3.)).py(tk.u(3.)).child(icon(Icon::FilePlus.path(), 18., tk.color.text_3)).child(words)
}
