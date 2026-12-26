//! A row per source folder (`Folders`): a path field, the source's ready picks and a folder picker.
//! The source checks and saves every edit; the row shows what it answers.

use std::path::PathBuf;

use gpui_kit::{
    App, Context, Div, Entity, Focusable, SharedString, Window,
    component::{h_flex, input::InputEvent},
    div,
    prelude::*,
    relative,
};
use model::{Folder, Ref, SourceId};
use tweak_ui::{
    Text, tokens,
    widgets::{Anchor, Anchored, Dropdown, MenuEvent, Press, anchor, clipped, icon, icon_button},
};

use super::SourcesView;
use crate::{
    settings::{
        Folders, label,
        search::{Named, row_of},
    },
    ui::{
        assets::Icon,
        input::{choose_folder, field, input},
        key,
        text::{said, t, text},
    },
};

/// A folder's row, by its id.
const FOLDER: Anchor = Anchor::new("sources-folder");

impl SourcesView {
    /// A row's field shows the source's path; a new row gets its field.
    pub(super) fn folder_shown(&mut self, folders: &Entity<Folders>, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if at == self.fields.len() {
            // One per row, kept for the life of the page.
            let (state, relabel) = input(key::FOLDER_PATH, window, cx);
            relabel.detach();
            // Only typing emits `Change`; `set_value` does not.
            cx.subscribe(&state, move |view, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let text = input.read(cx).value().to_string();
                    view.owned.folders.update(cx, |folders, cx| folders.set(at, &text, cx));
                }
            })
            .detach();
            self.fields.push(state);
        }
        let text = folders.read(cx).get(at).path.as_ref().map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
        self.fields[at].update(cx, |input, cx| input.set_value(text, window, cx));
    }

    fn pick_folder(&mut self, at: usize, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let text = path.to_string_lossy().into_owned();
        self.fields[at].update(cx, |input, cx| input.set_value(text.clone(), window, cx));
        self.owned.folders.update(cx, |folders, cx| folders.set(at, &text, cx));
    }

    /// The folders `part` is read from.
    pub(super) fn folder_rows(&self, part: &Ref, cx: &mut Context<Self>) -> Vec<Anchored<Div>> {
        let shown = self.folders_shown(|folder| folder.part == *part, cx).into_iter();
        shown
            .map(|at| {
                let row = row_of(FOLDER, &self.owned.folders.read(cx).get(at).id);
                anchor(row, self.folder_row(at, cx))
            })
            .collect()
    }

    /// The folders of `source` as the search finds them, by what their rows say.
    pub(super) fn folders_named(&self, source: &SourceId, cx: &App) -> Vec<Named> {
        let folders = self.owned.folders.read(cx);
        let named = |at| {
            let folder = folders.get(at);
            Named::new(row_of(FOLDER, &folder.id), &folder.label, &folder.hint, cx)
        };
        self.folders_shown(|folder| folder.id.source() == source, cx).into_iter().map(named).collect()
    }

    fn folders_shown(&self, of: impl Fn(&Folder) -> bool, cx: &App) -> Vec<usize> {
        let folders = self.owned.folders.read(cx);
        (0..self.fields.len()).filter(|&at| folders.listed(at) && of(folders.get(at))).collect()
    }

    /// The field is the list's trigger: typing is the field's, the chevron and Down open the picks.
    fn folder_row(&self, at: usize, cx: &mut Context<Self>) -> Div {
        let (folder, state) = (self.owned.folders.read(cx).get(at), &self.fields[at]);
        let tk = tokens(cx);
        let choices: Vec<SharedString> = folder.choices.iter().map(|(label, _)| label.clone().into()).collect();
        let current = folder.choices.iter().position(|(_, path)| Some(path) == folder.selected.as_ref());
        let open = self.picking == Some(at);
        let name = text(cx, &folder.label);
        let head = folder_head(at, name.clone(), folder, cx);
        let buttons = Self::folder_buttons(at, !choices.is_empty(), open, cx);
        let face = div().id(("folder", at)).child(field(state, name.clone(), cx).w_full().trailing(buttons));
        let view = cx.weak_entity();
        let on_event = move |event, window: &mut Window, cx: &mut App| {
            _ = view.update(cx, |view, cx| view.folder_event(at, event, window, cx));
        };
        let select = Dropdown::new(move |_| face, name, choices, current, on_event).editable(&state.focus_handle(cx)).open(open);
        div().flex().flex_col().gap(tk.u(2.)).py(tk.u(2.5)).child(head).child(select)
    }

    fn folder_event(&mut self, at: usize, event: MenuEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            MenuEvent::Pick(pick) => {
                self.picking = None;
                let path = self.owned.folders.read(cx).get(at).choices.get(pick).map(|(_, path)| path.clone());
                if let Some(path) = path {
                    self.pick_folder(at, path, window, cx);
                }
            }
            MenuEvent::Open(open) => self.picking = open.then_some(at),
        }
        cx.notify();
    }

    /// In the field: the picks, when the source has some, and the folder picker.
    fn folder_buttons(at: usize, choices: bool, open: bool, cx: &Context<Self>) -> Div {
        let ink = tokens(cx).color.text_3;
        let choices = choices.then(|| {
            icon_button(("folder-choices", at), t(cx, key::FOLDER_CHOICES), icon(Icon::ChevronDown.path(), 11., ink), 20., cx)
                .h_full()
                .on_press(cx.listener(move |view, _, _, cx| {
                    view.picking = (!open).then_some(at);
                    cx.notify();
                }))
        });
        let browse = icon_button(("folder-browse", at), t(cx, key::FOLDER_SELECT), icon(Icon::Folder.path(), 14., ink), 20., cx)
            .h_full()
            .on_press(cx.listener(move |_, _, window, cx| {
                choose_folder(window, cx, move |view: &mut Self, path, window, cx| view.pick_folder(at, path, window, cx));
            }));
        div().flex().h_full().children(choices).child(browse)
    }
}

/// The folder's name and hint, with what its source says of the path.
fn folder_head(at: usize, name: SharedString, folder: &Folder, cx: &App) -> Div {
    let tk = tokens(cx);
    let (mark, ink, status) = match &folder.status {
        Ok(found) => (Icon::Check, tk.color.success.ink, text(cx, found)),
        Err(failure) => (Icon::Warn, tk.color.warning.ink, said(cx, failure)),
    };
    h_flex()
        .gap(tk.u(1.5))
        .child(label(name, text(cx, &folder.hint), cx).flex_1().min_w_0())
        .child(icon(mark.path(), 14., ink))
        .child(clipped(("folder-status", at), Text::Meta, status).text_color(ink).min_w_0().max_w(relative(0.5)))
}
