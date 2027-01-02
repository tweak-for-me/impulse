//! How docks look: the frame around a dock's content, its settings' cog, the toolbar of toggles, and the window's mouse
//! while one is moved or sized.

use gpui_kit::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, Div, Entity, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Role as Aria, SharedString, Size, Stateful, Window, base::ElementExt as _, canvas, component::h_flex, div,
    prelude::*, px,
};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Press, Shade, WithTip, control, genie, icon, icon_button, text},
};

use super::{
    Docks, Spec,
    tweaks::{Tweaks, cog},
};
use crate::ui::{assets::Icon, floating, key, text::t};

pub(super) const HEADER: f32 = 32.;
const GRIP: f32 = 14.;
const TOGGLE: f32 = 40.;

/// A dock whose content is `content` tall: its header and the border `pop` draws added.
pub fn tall(content: f32) -> Pixels {
    px(HEADER + 2. + content)
}

/// What a shown dock holds: its content, and its settings, if it has any.
pub struct Docked {
    pub content: AnyElement,
    pub tweaks: Option<Tweaks>,
}

/// The docks back to front, each around what `hold` gives it. One that shows no more, or holds nothing, goes into its
/// toggle.
pub fn frame(docks: &Entity<Docks>, hold: impl Fn(&'static Spec, &App) -> Option<Docked>, window: &mut Window, cx: &mut App) -> Vec<Div> {
    let (screen, stacked) = (window.viewport_size(), docks.read(cx).stacked());
    let framed = |spec: &'static Spec| {
        let state = docks.read(cx);
        let (bounds, toggle) = (state.bounds(spec, screen), state.toggles.get(spec.id).copied());
        let docked = state.is_shown(spec).then(|| hold(spec, cx)).flatten();
        let Some(genie) = genie(spec.id, docked.is_some(), toggle, window, cx) else {
            docks.update(cx, |docks, _| docks.gone(spec));
            return None;
        };
        let dock = docked.map(|docked| framed(docks, spec, docked, bounds.size, cx));
        let place = div().absolute().left(bounds.origin.x).top(bounds.origin.y).w(bounds.size.width);
        Some(place.child(genie.draws(dock.map_or_else(|| div().into_any_element(), IntoElement::into_any_element))))
    };
    stacked.into_iter().filter_map(framed).collect()
}

fn framed(docks: &Entity<Docks>, spec: &'static Spec, Docked { content, tweaks }: Docked, size: Size<Pixels>, cx: &App) -> Stateful<Div> {
    let full = docks.read(cx).is_full(spec);
    let raise = docks.clone();
    floating(cx)
        .id(spec.id)
        .occlude()
        .relative()
        .w_full()
        .map(|frame| if spec.fits { frame.max_h(size.height) } else { frame.h(size.height) })
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header(docks, spec, full, tweaks, cx))
        .child(
            div()
                .when(!spec.fits, |body| body.flex_1().min_h_0())
                .overflow_hidden()
                .when(spec.body_moves, |body| body.on_mouse_down(MouseButton::Left, grab(docks, spec, false)))
                .child(content),
        )
        .when(spec.smallest.is_some() && !full, |frame| frame.child(grip(docks, spec)))
        // Last and not blocking: over the dock's own parts, under a popup or a dock above, which keep their press from it.
        .child(div().absolute().inset_0().capture_any_mouse_down(move |_, _, cx| raise.update(cx, |docks, cx| docks.raise(spec, cx))))
}

/// The dock's name, by which it moves, with its buttons.
fn header(docks: &Entity<Docks>, spec: &'static Spec, full: bool, tweaks: Option<Tweaks>, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let hide = docks.clone();
    let fill = spec.full.map(|_| {
        let (name, glyph) = match full {
            true => (key::OVERLAY_DOCK_RESTORE, Icon::Shrink),
            false => (key::OVERLAY_DOCK_FULL, Icon::Expand),
        };
        let docks = docks.clone();
        header_button("full", t(cx, name), glyph, cx).on_press(move |_, _, cx| docks.update(cx, |docks, cx| docks.toggle_full(spec, cx)))
    });
    h_flex()
        .id("header")
        .h(px(HEADER))
        .flex_none()
        .pl(tk.u(3.))
        .pr(tk.u(0.5))
        .gap(tk.u(2.5))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .on_mouse_down(MouseButton::Left, grab(docks, spec, false))
        .child(Shade::Solid(tk.color.accent.base).square(7.))
        .child(text(Text::Label, t(cx, spec.title), cx).text_color(tk.color.text_1))
        .child(div().flex_1())
        .children(tweaks.map(|tweaks| cog(docks, spec, tweaks, cx)))
        .children(fill)
        .when(!spec.bare, |header| {
            let close = header_button("close", t(cx, key::CLOSE), Icon::Close, cx);
            header.child(close.on_press(move |_, _, cx| hide.update(cx, |docks, cx| docks.hide(spec, cx))))
        })
}

/// The corner that sizes the dock. Occluding, it keeps its press from a body that moves the dock.
fn grip(docks: &Entity<Docks>, spec: &'static Spec) -> Stateful<Div> {
    div()
        .id("grip")
        .occlude()
        .absolute()
        .right_0()
        .bottom_0()
        .size(px(GRIP))
        .cursor(CursorStyle::ResizeUpLeftDownRight)
        .on_mouse_down(MouseButton::Left, grab(docks, spec, true))
}

/// A press that moves the dock from here on, or sizes it.
fn grab(docks: &Entity<Docks>, spec: &'static Spec, resize: bool) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let docks = docks.clone();
    move |event, window, cx| {
        let screen = window.viewport_size();
        docks.update(cx, |docks, cx| docks.grab(spec, resize, event.position, screen, cx));
    }
}

/// A button in a dock's header. Occluding, it keeps its press from the header's drag.
fn header_button(id: &'static str, name: SharedString, glyph: Icon, cx: &App) -> Stateful<Div> {
    icon_button(id, name, icon(glyph.path(), 11., tokens(cx).color.text_3), 28., cx).occlude()
}

/// A dock's frame below its header, the border it shares with the header included.
pub fn below_header(mut bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    bounds.origin.y += px(HEADER);
    bounds.size.height -= px(HEADER);
    bounds
}

/// The scrim frame around a HUD bar button.
pub fn bar_slot(active: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    div()
        .size(px(TOGGLE))
        .rounded(tk.radius(Radius::Base))
        .border_1()
        .border_color(if active { tk.color.accent.edge } else { tk.color.stroke_2 })
        .bg(tk.color.scrim)
}

/// A HUD bar's icon button, filling its `bar_slot`.
pub fn bar_button(id: &'static str, name: SharedString, glyph: Icon, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    icon_button(id, name, icon(glyph.path(), 14., tk.color.text_3), TOGGLE - 2., cx).rounded((tk.radius(Radius::Base) - px(1.)).max(px(0.)))
}

/// One dock toggle per dock; `usable` says which may show for what is open.
pub fn toggles(docks: &Entity<Docks>, cx: &App, usable: impl Fn(&Spec) -> bool) -> Vec<Div> {
    let tk = tokens(cx);
    let state = docks.read(cx);
    let inside = (tk.radius(Radius::Base) - px(1.)).max(px(0.));
    let hover = tk.color.hover;
    state
        .specs
        .iter()
        .copied()
        .filter(|spec| !spec.bare)
        .map(|spec| {
            let (usable, shown) = (usable(spec), state.is_shown(spec));
            let (docks, place) = (docks.clone(), docks.clone());
            let color = match (usable, shown) {
                (false, _) => tk.color.text_4,
                (true, true) => tk.color.accent.ink,
                (true, false) => tk.color.text_3,
            };
            let inner = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(inside)
                .when(usable, |inner| inner.hover(move |style| style.bg(hover)))
                .child(icon(spec.icon.path(), 17., color));
            let face = div().id(spec.id).size_full().rounded(inside).cursor_pointer().child(inner);
            let toggle = control(face, Aria::Button, t(cx, spec.title), cx)
                .aria_toggled((usable && shown).into())
                .on_press_unless(!usable, move |_, _, cx| docks.update(cx, |docks, cx| docks.toggle(spec, cx)))
                .tipped();
            bar_slot(usable && shown, cx)
                .child(toggle)
                .on_prepaint(move |bounds, _, cx| place.update(cx, |docks, _| _ = docks.toggles.insert(spec.id, bounds)))
        })
        .collect()
}

/// On the window, not an element: a moved or sized dock follows the pointer past its own edges.
pub fn input(docks: &Entity<Docks>) -> impl IntoElement {
    let docks = docks.clone();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moved = docks.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && moved.read(cx).grab.is_some() {
                    let screen = window.viewport_size();
                    moved.update(cx, |docks, cx| docks.follow(event, screen, cx));
                }
            });
            let released = docks.clone();
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    released.update(cx, |docks, cx| docks.release(cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}
