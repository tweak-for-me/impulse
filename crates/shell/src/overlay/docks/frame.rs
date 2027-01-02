//! How docks look: the frame around a dock's content, its settings' cog, the toolbar of toggles, and the window's mouse
//! while one is moved or sized.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, Div, Entity, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Role as Aria, SharedString, Size, Stateful, Window, base::ElementExt as _, canvas, component::h_flex, div,
    prelude::*, px,
};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Press, WithTip, clipped, control, genie, icon, icon_button, text},
};

use super::{
    Behaviour, Docks, Spec, Title,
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
pub fn frame(docks: &Entity<Docks>, hold: impl Fn(&Spec, &App) -> Option<Docked>, window: &mut Window, cx: &mut App) -> Vec<Div> {
    let (screen, stacked) = (window.viewport_size(), docks.read(cx).stacked());
    let framed = |spec: Rc<Spec>| {
        let state = docks.read(cx);
        let (bounds, toggle) = (state.bounds(&spec, screen), state.toggles.get(&spec.id).copied());
        let docked = state.is_shown(&spec).then(|| hold(&spec, cx)).flatten();
        let Some(genie) = genie(spec.id.clone(), docked.is_some(), toggle, window, cx) else {
            docks.update(cx, |docks, _| docks.gone(&spec));
            return None;
        };
        let dock = docked.map(|docked| framed(docks, &spec, docked, bounds.size, cx));
        let place = div().absolute().left(bounds.origin.x).top(bounds.origin.y).w(bounds.size.width);
        Some(place.child(genie.draws(dock.map_or_else(|| div().into_any_element(), IntoElement::into_any_element))))
    };
    stacked.into_iter().filter_map(framed).collect()
}

fn framed(docks: &Entity<Docks>, spec: &Rc<Spec>, Docked { content, tweaks }: Docked, size: Size<Pixels>, cx: &App) -> Stateful<Div> {
    let Behaviour { smallest, body_moves, fits, .. } = spec.behaviour;
    let full = docks.read(cx).is_full(spec);
    let (raise, pressed) = (docks.clone(), spec.clone());
    floating(cx)
        .id(spec.id.clone())
        .occlude()
        .relative()
        .w_full()
        .map(|frame| if fits { frame.max_h(size.height) } else { frame.h(size.height) })
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header(docks, spec, full, tweaks, cx))
        .child(
            div()
                .when(!fits, |body| body.flex_1().min_h_0())
                .overflow_hidden()
                .when(body_moves, |body| body.on_mouse_down(MouseButton::Left, grab(docks, spec, false)))
                .child(content),
        )
        .when(smallest.is_some() && !full, |frame| frame.child(grip(docks, spec)))
        // Last and not blocking: over the dock's own parts, under a popup or a dock above, which keep their press from it.
        .child(div().absolute().inset_0().capture_any_mouse_down(move |_, _, cx| raise.update(cx, |docks, cx| docks.raise(&pressed, cx))))
}

/// The dock's name, by which it moves, with its buttons.
fn header(docks: &Entity<Docks>, spec: &Rc<Spec>, full: bool, tweaks: Option<Tweaks>, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let fill = spec.behaviour.full.map(|_| {
        let (name, glyph) = match full {
            true => (key::OVERLAY_DOCK_RESTORE, Icon::Shrink),
            false => (key::OVERLAY_DOCK_FULL, Icon::Expand),
        };
        let (docks, spec) = (docks.clone(), spec.clone());
        header_button("full", t(cx, name), glyph, cx).on_press(move |_, _, cx| docks.update(cx, |docks, cx| docks.toggle_full(&spec, cx)))
    });
    let title = spec.title.text(cx);
    let hide = crate::ui::text::tf(cx, key::OVERLAY_DOCK_HIDE, &[("dock", i18n::Arg::Str(&title))]);
    let menu = docks.read(cx).bodies.get(&spec.id).map(|part| part.menu(cx));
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
        .child(spec.mark(16., 13., tk.color.text_2))
        .map(|header| match spec.title {
            Title::Ours(_) => header.child(text(Text::Label, title, cx).text_color(tk.color.text_1)),
            Title::Said(_) => header.child(clipped("title", Text::Label, title).min_w_0().text_color(tk.color.text_1)),
        })
        .child(div().flex_1())
        .children(tweaks.map(|tweaks| cog(docks, spec, tweaks, cx)))
        .children(fill)
        .children(menu)
        .when(!spec.behaviour.bare, |header| {
            let (docks, spec) = (docks.clone(), spec.clone());
            let close = header_button("close", hide, Icon::Close, cx);
            header.child(close.on_press(move |_, _, cx| docks.update(cx, |docks, cx| docks.hide(&spec, cx))))
        })
}

/// The corner that sizes the dock. Occluding, it keeps its press from a body that moves the dock.
fn grip(docks: &Entity<Docks>, spec: &Rc<Spec>) -> Stateful<Div> {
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
fn grab(docks: &Entity<Docks>, spec: &Rc<Spec>, resize: bool) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let (docks, spec) = (docks.clone(), spec.clone());
    move |event, window, cx| {
        let screen = window.viewport_size();
        docks.update(cx, |docks, cx| docks.grab(&spec, resize, event.position, screen, cx));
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

/// One dock toggle per dock, ours and the plugins'; `usable` says which may show for what is open.
pub fn toggles(docks: &Entity<Docks>, cx: &App, usable: impl Fn(&Spec) -> bool) -> [Vec<Div>; 2] {
    let state = docks.read(cx);
    let (ours, plugins) = state.specs.split_at(state.ours);
    let shown = |specs: &[Rc<Spec>]| {
        let toggled = specs.iter().filter(|spec| !spec.behaviour.bare);
        toggled.map(|spec| toggle(docks, spec, usable(spec), state.is_shown(spec), cx)).collect()
    };
    [shown(ours), state.picker(docks, cx).map_or_else(|| shown(plugins), |menu| vec![menu])]
}

fn toggle(docks: &Entity<Docks>, spec: &Rc<Spec>, usable: bool, shown: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    let inside = (tk.radius(Radius::Base) - px(1.)).max(px(0.));
    let hover = tk.color.hover;
    let (docks, place) = (docks.clone(), docks.clone());
    let (spec, id) = (spec.clone(), spec.id.clone());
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
        .child(spec.mark(20., 17., color).into_any_element());
    let face = div().id(id.clone()).size_full().rounded(inside).cursor_pointer().child(inner);
    let toggle = control(face, Aria::Button, spec.name(cx), cx)
        .aria_toggled((usable && shown).into())
        .on_press_unless(!usable, move |_, _, cx| docks.update(cx, |docks, cx| docks.toggle(&spec, cx)))
        .tipped();
    bar_slot(usable && shown, cx)
        .flex_none()
        .child(toggle)
        .on_prepaint(move |bounds, _, cx| place.update(cx, |docks, _| _ = docks.toggles.insert(id.clone(), bounds)))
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
