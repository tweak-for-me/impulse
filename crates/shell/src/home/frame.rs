//! Impulse's own around a far home: the bar over it and the foot under it.

use gpui_kit::{App, Context, Div, Entity, SharedString, Window, WindowControlArea, div, prelude::*};
use model::panels::Pad;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Edge, Hint, Press, Size, Variant, WithTip, bar, button_with_icon, hints, icon, icon_button, separator, text},
};

use super::{Hand, Home};
use crate::{
    panels::Panel,
    run::run_line,
    ui::{assets::Icon, key, text::t, window_buttons},
};

const BAR: f32 = 44.;
const FOOT: f32 = 38.;

impl Home {
    pub(super) fn frame(&self, panel: Entity<Panel>, window: &Window, cx: &mut Context<Self>) -> Div {
        let (top, foot) = (self.top(window, cx), self.foot(&panel, cx));
        div().size_full().flex().flex_col().child(top).child(div().flex_1().min_h_0().child(panel)).child(foot)
    }

    fn top(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let tk = tokens(cx);
        let settings = self.settings.clone();
        let [stop, desktop, gear] = &self.stops;
        let running = run_line(&self.runs, |button| self.bar.stop(button.track_focus(stop), stop).into_any_element(), cx);
        let desktop_button =
            button_with_icon("desktop", t(cx, key::HOME_DESKTOP), Icon::Sidebar.path(), Variant::Outline, Role::Neutral, Size::Md, cx)
                .track_focus(desktop)
                .on_press(cx.listener(|home, _, window, cx| home.toggle(window, cx)));
        let settings_button = icon_button("settings", t(cx, key::SETTINGS), icon(Icon::Settings.path(), 16., tk.color.text_3), 30., cx)
            .track_focus(gear)
            .on_press(move |_, window, cx| settings(window, cx))
            .tipped();
        bar(Edge::Bottom, cx)
            .flex()
            .items_center()
            .flex_none()
            .h(tk.px(BAR))
            .px(tk.u(5.))
            .gap(tk.u(3.))
            .window_control_area(WindowControlArea::Drag)
            .child(text(Text::Title, "IMPULSE", cx).text_size(tk.text(14.)).letter_spacing(0.2).flex_1())
            .when_some(running, |row, running| row.child(running.occlude()).child(separator(cx)))
            .child(self.bar.stop(div().occlude().child(desktop_button), desktop))
            .child(self.bar.stop(div().occlude().child(settings_button), gear))
            // In full screen the way out is the desktop.
            .when(!window.is_maximized() && !window.is_fullscreen(), |row| row.pr_0().child(window_buttons(window, cx)))
    }

    fn foot(&self, panel: &Entity<Panel>, cx: &App) -> impl IntoElement + use<> {
        let tk = tokens(cx);
        let panel = panel.read(cx);
        let actions = hints("actions", panel.hints().map(|(pad, label)| hint(self.hand, pad, label, cx)));
        // By keys the first Escape is the screen's own while it has somewhere to go back to.
        let first = self.hand == Hand::Pad || !panel.goes_back();
        bar(Edge::Top, cx)
            .flex()
            .items_center()
            .flex_none()
            .min_h(tk.px(FOOT))
            .px(tk.u(5.))
            .py(tk.u(1.5))
            .gap(tk.u(3.))
            .child(actions.flex_1().min_w_0().flex_wrap().gap_y(tk.u(2.)))
            .when(first, |bar| {
                let desktop = hint(self.hand, Pad::B, t(cx, key::HOME_DESKTOP), cx);
                let desktop = match self.hand {
                    Hand::Keys => desktop,
                    Hand::Pad => desktop.hold(t(cx, key::HOME_HOLD), self.hold.is_some()),
                };
                bar.child(hints("leave", [desktop]))
            })
    }
}

/// What a button is called on what is in the hands.
pub(super) fn caps(hand: Hand, pad: Pad, cx: &App) -> Vec<SharedString> {
    let named: &[&'static str] = match (hand, pad) {
        (Hand::Pad, Pad::A) => &["A"],
        (Hand::Pad, Pad::B) => &["B"],
        (Hand::Pad, Pad::X) => &["X"],
        (Hand::Pad, Pad::Y) => &["Y"],
        (Hand::Pad, Pad::Bumpers) => &["LB", "RB"],
        (Hand::Keys, Pad::Bumpers) => &["Q", "E"],
        (Hand::Keys, Pad::A) => return vec![t(cx, key::HOME_KEY_OPEN)],
        (Hand::Keys, Pad::B) => return vec![t(cx, key::HOME_KEY_BACK)],
        (Hand::Keys, Pad::X) => return vec![t(cx, key::HOME_KEY_X)],
        (Hand::Keys, Pad::Y) => return vec![t(cx, key::HOME_KEY_Y)],
    };
    named.iter().copied().map(SharedString::new_static).collect()
}

fn hint(hand: Hand, pad: Pad, label: SharedString, cx: &App) -> Hint {
    caps(hand, pad, cx).into_iter().fold(Hint::new(label), |hint, cap| match (hand, pad) {
        (Hand::Keys, _) | (_, Pad::Bumpers) => hint.key(cap),
        _ => hint.button(cap),
    })
}
