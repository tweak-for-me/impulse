//! How a trainer import went: a toast, or the components dialog when the import's source misses a part.

use gpui_kit::{Context, Entity, Window};
use i18n::Arg;
use model::FailureKind;
use tweak_ui::{
    Role,
    widgets::{Toasts, note, toast},
};

use super::{Page, setup_notice::SetupNotice};
use crate::{
    library::{Library, LibraryEvent},
    ui::{
        key,
        text::{failed, tf},
    },
};

pub(super) fn imported(library: &Entity<Library>, setup_notice: Entity<SetupNotice>, window: &mut Window, cx: &mut Context<Page>) {
    cx.subscribe_in(library, window, move |_, _, event: &LibraryEvent, window, cx| {
        let LibraryEvent::Imported(imported) = event else { return };
        let note = match imported {
            Ok(name) => toast(tf(cx, key::LIBRARY_IMPORTED, &[("name", Arg::Str(name))])).role(Role::Success),
            Err(failure) if failure.kind == FailureKind::SetupNeeded => {
                return setup_notice.update(cx, |notice, cx| notice.open(window, cx));
            }
            Err(failure) => note(failed(cx, key::LIBRARY_IMPORT_FAILED, failure)).role(Role::Danger),
        };
        if let Some(toasts) = Toasts::of(window, cx) {
            toasts.push(note, cx);
        }
    })
    .detach();
}
