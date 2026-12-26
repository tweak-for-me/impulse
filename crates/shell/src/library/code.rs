//! An import that runs its own code on this PC (`Imported::code`): the question before it may, from its game's page or
//! Sources, and the answer.

use gpui_kit::{App, Entity, IntoElement, Window, component::v_flex, prelude::*};
use i18n::Arg;
use model::{Imported, Ref};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, Press, Size, Variant, button, dialog, icon, text},
};

use super::Library;
use crate::ui::{
    assets::Icon,
    dialog::{card, group, message, row, show},
    key, say_failure,
    text::{t, text as said, tf},
};

/// Names listed before "and N more".
const NAMES: usize = 3;

/// Asks whether to trust `imported`'s code, of the revision it has now. `None` with nothing to ask or no dialog host.
pub fn ask_trust(library: &Entity<Library>, imported: &Imported, window: &mut Window, cx: &mut App) -> Option<DialogHandle> {
    let code = imported.code.clone()?;
    let (trainer, revision) = (imported.offer.id.clone(), imported.offer.revision.clone()?);
    let (library, title) = (library.clone(), t(cx, key::CODE_TITLE));
    let asked = dialog(title.clone(), move |handle, _, cx| {
        let tk = tokens(cx);
        let reply = |id: &'static str, caption, (variant, role), trusted| {
            let (handle, library, trainer, revision) = (handle.clone(), library.clone(), trainer.clone(), revision.clone());
            button(id, t(cx, caption), variant, role, Size::Md, cx).on_press(move |_, window, cx| {
                handle.close(window, cx);
                save_trust(&library, &trainer, &revision, trusted, window, cx);
            })
        };
        let buttons = [
            reply("code-keep-off", key::CODE_KEEP_OFF, (Variant::Outline, Role::Neutral), false),
            reply("code-trust", key::CODE_TRUST, (Variant::Solid, Role::Accent), true),
        ];
        let more = code.cheats.len().saturating_sub(NAMES);
        let shown = code.cheats.iter().take(NAMES).enumerate();
        let rows = shown.map(|(at, name)| {
            let meta = (at + 1 == NAMES && more > 0).then(|| tf(cx, key::CODE_MORE, &[("count", Arg::Num(more as f64))]));
            row(icon(Icon::Code.path(), 14., tk.color.text_3).into_any_element(), name.clone().into(), meta, None, cx)
        });
        let body = v_flex()
            .gap(tk.u(4.))
            .child(said(cx, &code.about))
            .child(group(t(cx, key::CODE_CHEATS), rows, cx))
            .child(text(Text::Hint, t(cx, key::CODE_HINT), cx).text_color(tk.color.text_3));
        card(title.clone(), Some(handle), message(body, buttons, cx), cx).tile(Icon::Code.path(), Role::Warning)
    });
    show(asked, window, cx)
}

/// Saves the answer; a refusal (a run holds the import, or it changed) shows as a toast.
pub fn save_trust(library: &Entity<Library>, trainer: &Ref, revision: &str, trusted: bool, window: &mut Window, cx: &mut App) {
    let saved = library.read(cx).trust(trainer, revision, trusted);
    say_failure(saved, key::SOURCES_TABLE_CODE_FAILED, window, cx);
}
