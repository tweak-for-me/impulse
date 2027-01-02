use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    Context, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Size, Variant, button, callout, dialog, hint, name, picture},
};

use super::{
    Plugins, Request,
    approval::{Card, Picked, art},
};
use crate::ui::{
    dialog::card,
    key::*,
    text::{sized, t, tf},
};

impl Plugins {
    pub(super) fn inspect_error(&mut self, title: SharedString, detail: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = dialog(title.clone(), move |handle, _, cx| {
            card(title.clone(), Some(handle), callout(Role::Danger, detail.clone()).description(t(cx, PLUGINS_NOT_INSTALLED)), cx)
        });
        self.adding = crate::ui::dialog::open(prompt, window, cx);
    }

    pub(super) fn local_offer(&mut self, pick: Box<Card>, listed: bool, window: &mut Window, cx: &mut Context<Self>) {
        let owner = cx.entity();
        let a = &pick.approval;
        let (id, title, version) = (a.id.clone(), a.name.clone(), a.version.clone());
        let icon = a.page.icon.as_deref().and_then(art);
        let file = pick.path.file_name().unwrap_or_default().to_string_lossy().replace(model::unseen, "");
        let size = sized(cx, a.size);
        let replaces = a.replaces.as_ref().map(|old| tf(cx, PLUGINS_REPLACES, &[("version", Arg::Str(&old.version))]));
        let pending = Rc::new(Cell::new(Some(pick)));
        let prompt = dialog(t(cx, PLUGINS_ADD_TITLE), move |handle, _, cx| {
            let tk = tokens(cx);
            let detail = v_flex()
                .min_w_0()
                .gap(tk.u(1.))
                .child(name(title.clone(), cx))
                .child(hint(version.clone(), cx))
                .children(replaces.clone().map(|label| hint(label, cx)))
                .child(hint(file.clone(), cx));
            let lead =
                h_flex().gap(tk.u(3.)).child(picture(title.clone(), icon.clone()).decoration()).child(detail).child(hint(size.clone(), cx));
            let hint_key = if listed { PLUGINS_FILE_LISTED } else { PLUGINS_INSTALL_LOCAL };
            let cancel = handle.clone();
            let mut buttons = vec![
                button("cancel", t(cx, CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, w, cx| cancel.close(w, cx)),
            ];
            if listed {
                let (close, from, id) = (handle.clone(), owner.clone(), id.clone());
                buttons.push(button("from-repo", t(cx, PLUGINS_FIND_COPY), Variant::Outline, Role::Neutral, Size::Md, cx).on_press(
                    move |_, w, cx| {
                        close.close(w, cx);
                        from.update(cx, |_, cx| cx.emit(Request::Browse(None, Some(id.clone()))));
                    },
                ));
            }
            let (close, owner, pending) = (handle.clone(), owner.clone(), pending.clone());
            buttons.push(button("install-file", t(cx, PLUGINS_INSTALL_FILE), Variant::Solid, Role::Accent, Size::Md, cx).on_press_unless(
                owner.read(cx).busy,
                move |_, w, cx| {
                    if !close.is_top(cx) {
                        return;
                    }
                    let Some(pick) = pending.take() else { return };
                    close.close(w, cx);
                    owner.update(cx, |p, cx| p.review(Picked::Local(pick), w, cx));
                },
            ));
            card(t(cx, PLUGINS_ADD_TITLE), None, lead, cx).w(tk.px(560.)).child(hint(t(cx, hint_key), cx)).actions(buttons)
        });
        self.adding = crate::ui::dialog::open(prompt, window, cx);
    }
}
