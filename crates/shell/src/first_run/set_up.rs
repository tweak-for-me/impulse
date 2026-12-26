//! The Set up step: a card per engine on, with its source's parts, its folders and, for an account, the sign-in.

use gpui_kit::{
    App, Context, Div,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{Engine, SourceId};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, icon, panel, text},
};

use super::view::FirstRunView;
use crate::{
    setup::rows,
    ui::{
        assets::Icon,
        input::choose_folder,
        key,
        text::{self as words, said, t, tf},
    },
};

impl FirstRunView {
    pub(super) fn set_up_step(&self, cx: &mut Context<Self>) -> Div {
        let on: Vec<Engine> = self.engines.read(cx).enabled().cloned().collect();
        let cards: Vec<Div> = on.iter().map(|engine| self.card(engine, cx)).collect();
        let tk = tokens(cx);
        h_flex().gap(tk.u(4.)).items_start().children(cards)
    }

    /// A part of an engine on is not on this PC.
    pub(super) fn missing(&self, cx: &App) -> bool {
        let on: Vec<SourceId> = self.engines.read(cx).enabled().map(|engine| engine.source.clone()).collect();
        self.setup.read(cx).parts().iter().any(|part| part.found.is_none() && on.contains(part.id.source()))
    }

    fn card(&self, engine: &Engine, cx: &mut Context<Self>) -> Div {
        let source = engine.source.clone();
        let parts = rows(&self.setup, |part| *part.id.source() == source, cx);
        let folders = self.folders.read(cx);
        let ours: Vec<usize> = (0..folders.len()).filter(|&at| folders.listed(at) && *folders.get(at).id.source() == source).collect();
        let folders: Vec<Div> = ours.into_iter().map(|at| self.folder(at, cx)).collect();
        let sign_in = self.sign_in_row(&source, cx);
        let tk = tokens(cx);
        panel(cx)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(tk.u(3.))
            .px(tk.u(5.))
            .py(tk.u(4.5))
            .child(text(Text::Eyebrow, words::text(cx, &engine.name), cx).text_color(tk.color.text_3))
            .children(parts)
            .children(folders)
            .children(sign_in)
    }

    /// Its status with a mark, the path, what it is for, and a pick.
    fn folder(&self, at: usize, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let folder = self.folders.read(cx).get(at);
        let (mark, ink, status) = match &folder.status {
            Ok(status) => (Icon::Check, tk.color.success.ink, words::text(cx, status)),
            Err(failure) => (Icon::Close, tk.color.danger.ink, said(cx, failure)),
        };
        let pick = if folder.status.is_ok() { key::FIRST_FOLDER_CHANGE } else { key::FIRST_FOLDER_PICK };
        let path = folder.path.as_ref().map(|path| text(Text::Hint, path.to_string_lossy().into_owned(), cx).text_color(tk.color.text_3));
        let browse = button(("first-folder", at), t(cx, pick), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
            move |_, _, window, cx| {
                choose_folder(window, cx, move |view: &mut Self, path, _, cx| {
                    view.folders.update(cx, |folders, cx| folders.choose(at, path, cx));
                });
            },
        ));
        v_flex()
            .gap(tk.u(2.))
            .py(tk.u(2.5))
            .child(
                h_flex()
                    .gap(tk.u(2.5))
                    .items_center()
                    .child(icon(mark.path(), 14., ink))
                    .child(text(Text::Label, status, cx).min_w_0().text_color(tk.color.text_1)),
            )
            .children(path)
            .child(text(Text::Hint, words::text(cx, &folder.hint), cx).text_color(tk.color.text_2))
            .child(h_flex().child(browse))
    }

    /// For an account source: the sign-in while signed out, else whose account it is, once known.
    fn sign_in_row(&self, source: &SourceId, cx: &mut Context<Self>) -> Option<Div> {
        let tk = tokens(cx);
        let (_, name) = self.registry.account_sources().into_iter().find(|(id, _)| id == source)?;
        let account = self.account.read(cx);
        // The sign-in opens only while signed out.
        if !account.signed_out() {
            let user = account.user()?;
            let signed = tf(cx, key::FIRST_SIGNED_IN, &[("name", Arg::Str(&user.name))]);
            return Some(
                h_flex()
                    .gap(tk.u(2.5))
                    .items_center()
                    .child(icon(Icon::Check.path(), 14., tk.color.success.ink))
                    .child(text(Text::Label, signed, cx).text_color(tk.color.text_1)),
            );
        }
        let name = words::text(cx, &name);
        let label = tf(cx, key::FIRST_SIGN_IN, &[("sources", Arg::Str(&name))]);
        let sign_in = button("first-sign-in", label, Variant::Solid, Role::Accent, Size::Sm, cx)
            .on_press_unless(account.trying(), cx.listener(|view, _, window, cx| (view.sign_in)(window, cx)));
        Some(h_flex().pt(tk.u(1.)).child(sign_in))
    }
}
