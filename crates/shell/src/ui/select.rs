//! A select's trigger for the kit's `Dropdown`, as every field of Settings is: darkened a little. And a picker of ours in a
//! select's popover.

use gpui_kit::{App, Context, Div, ElementId, Entity, IntoElement, Render, SharedString, Stateful, Styled, Window, base::Align};
use tweak_ui::widgets::{Popover, PopoverHandle, popover, select};

use super::input::tint;

pub fn select_face(id: impl Into<ElementId>, label: impl IntoElement, cx: &App) -> Stateful<Div> {
    select(id, label, cx).bg(tint(cx))
}

/// A list of ours shown in a select's popover, which can close it from inside.
pub trait Picker: Render {
    /// Where `picker` keeps the open popover's handle; a closed one's is dropped, or it would keep the pop.
    fn handle(&mut self) -> &mut Option<PopoverHandle>;
    /// The popover opened, or closed.
    fn opened(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>);

    fn close_popover(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(handle) = self.handle().take() {
            handle.close(window, cx);
        }
    }
}

/// `picker` in the popover named `name` of the select `face`.
pub fn picker<T: Picker>(picker: &Entity<T>, name: SharedString, face: Stateful<Div>) -> Popover {
    let (held, changed) = (picker.clone(), picker.downgrade());
    popover(name, face, move |handle, _, cx| {
        held.update(cx, |picker, _| *picker.handle() = Some(handle.clone()));
        held
    })
    .align(Align::Start)
    .tight()
    .on_open_change(move |open, window, cx| match open {
        true => _ = changed.update(cx, |picker, cx| picker.opened(true, window, cx)),
        // A close comes from inside the picker's own update too (its close): heard once that update is over.
        false => {
            let changed = changed.clone();
            window.defer(cx, move |window, cx| {
                _ = changed.update(cx, |picker, cx| {
                    *picker.handle() = None;
                    picker.opened(false, window, cx);
                })
            });
        }
    })
}
