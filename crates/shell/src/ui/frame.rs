//! The window's own buttons, for a bar that stands in place of the system's.

use gpui_kit::{App, Div, IntoElement, SharedString, Window, WindowControlArea, component::h_flex, prelude::*, px};
use tweak_ui::{
    tokens,
    widgets::{icon, icon_button},
};

use super::{assets::Icon, key, text::t};

pub fn window_buttons(window: &Window, cx: &App) -> Div {
    let (maximize_icon, maximize_name) = match window.is_maximized() {
        true => (Icon::WinRestore, t(cx, key::PAGE_RESTORE)),
        false => (Icon::WinMax, t(cx, key::PAGE_MAXIMIZE)),
    };
    h_flex()
        .h_full()
        .child(caption("minimize", t(cx, key::PAGE_MINIMIZE), Icon::WinMin, WindowControlArea::Min, cx))
        .child(caption("maximize", maximize_name, maximize_icon, WindowControlArea::Max, cx))
        .child(caption("close", t(cx, key::CLOSE), Icon::Close, WindowControlArea::Close, cx))
}

fn caption(id: &'static str, name: SharedString, glyph: Icon, area: WindowControlArea, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    icon_button(id, name, icon(glyph.path(), 12., tk.color.text_3), 12., cx)
        .w(px(44.))
        .h_full()
        .rounded_none()
        .occlude()
        .window_control_area(area)
}
