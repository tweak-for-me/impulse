//! Settings, Hotkeys: where trainer keys fire, and the app shortcuts by group.

use client::bindings::{Scope, Target};
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Key as Message;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Size, Variant, button, clipped, rows, segmented, switch, text},
};

use super::{
    GlobalCap, Hotkeys,
    global_cap::app_cap,
    native::{ROWS, Row},
    setting as global_setting,
};
use crate::{
    settings::{Setting, setting},
    ui::{dialog::ask, key, line_height, redraw_on, text::t},
};

const ENABLED: Setting = Setting::new(key::HOTKEYS_ENABLED, key::HOTKEYS_ENABLED_HINT);
const WORKS_IN: Setting = Setting::new(key::HOTKEYS_WORKS_IN, key::HOTKEYS_WORKS_IN_HINT);
const APP: Setting = Setting::new(key::HOTKEYS_APP, key::HOTKEYS_APP_HINT);

fn grouped(row: &Row) -> Setting {
    global_setting(row.global).under(row.group)
}

pub struct HotkeySettings {
    hotkeys: Entity<Hotkeys>,
    caps: Vec<Entity<GlobalCap>>,
}

impl HotkeySettings {
    pub fn new(hotkeys: Entity<Hotkeys>, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&hotkeys], cx);
        let caps = ROWS.iter().map(|row| GlobalCap::make(row.global, false, &hotkeys, cx)).collect();
        Self { hotkeys, caps }
    }

    /// Its settings for the search, in the order drawn.
    pub fn listed() -> Vec<Setting> {
        [ENABLED, WORKS_IN, APP].into_iter().chain(ROWS.iter().map(grouped)).collect()
    }

    fn extra(&self, at: usize, cx: &App) -> Div {
        let hotkeys = self.hotkeys.read(cx);
        let id = &hotkeys.store.extras()[at];
        let row = &hotkeys.extras[id];
        let tk = tokens(cx);
        let label = v_flex()
            .flex_1()
            .min_w_0()
            .gap(tk.u(1.))
            .child(clipped("extra-name", Text::Name, row.label.clone()).text_color(tk.color.text_1))
            .child(clipped("extra-id", Text::Hint, SharedString::from(id.clone())).text_color(tk.color.text_3));
        let cap = app_cap(&self.hotkeys, Target::Extra(id.clone()), row.label.clone(), row.text.clone(), false, cx);
        h_flex().gap(tk.u(4.)).child(label).child(cap)
    }

    /// Asks, then turns every app key back to its default, or off (`unset`).
    fn ask_renew(&self, unset: bool, window: &mut Window, cx: &mut Context<Self>) {
        let hotkeys = self.hotkeys.clone();
        let words = match unset {
            false => (key::HOTKEYS_RESET_APP, key::HOTKEYS_RESET_APP_ASK, key::CHEATS_RESET),
            true => (key::HOTKEYS_UNSET_APP, key::HOTKEYS_UNSET_APP_ASK, key::HOTKEYS_UNSET),
        };
        ask(words, "", move |_, cx| hotkeys.update(cx, |hotkeys, cx| hotkeys.renew(&Scope::Global, unset, cx)), window, cx);
    }
}

impl Render for HotkeySettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let hotkeys = self.hotkeys.read(cx);
        let (enabled, game_only, count) = (hotkeys.enabled(), hotkeys.game_only(), hotkeys.extras.len());
        let hotkeys = self.hotkeys.clone();
        let head = |name| text(Text::Eyebrow, t(cx, name), cx).text_color(tk.color.text_3).pt(tk.u(5.)).pb(tk.u(1.));
        let mut caps = self.caps.iter();
        let groups = ROWS.chunk_by(|a, b| a.group == b.group).map(|group| {
            let rows = group.iter().zip(caps.by_ref()).map(|(row, cap)| setting(&grouped(row), cx).child(cap.clone()));
            v_flex().child(head(group[0].group)).children(rows)
        });
        let renew = |id: &'static str, label: Message, unset: bool| {
            button(id, t(cx, label), Variant::Ghost, Role::Danger, Size::Sm, cx)
                .on_press(cx.listener(move |view, _, window, cx| view.ask_renew(unset, window, cx)))
        };
        let renews = h_flex().gap(tk.u(1.5)).child(renew("hotkeys-reset-app", key::CHEATS_RESET, false)).child(renew(
            "hotkeys-unset-app",
            key::HOTKEYS_UNSET,
            true,
        ));
        v_flex()
            .flex_1()
            .child(
                setting(&ENABLED, cx).child(
                    switch("hotkeys-enabled", t(cx, key::HOTKEYS_ENABLED), enabled, cx).on_press(
                        cx.listener(move |view, _, _, cx| view.hotkeys.update(cx, |hotkeys, cx| hotkeys.set_enabled(!enabled, cx))),
                    ),
                ),
            )
            .child(
                setting(&WORKS_IN, cx).child(
                    segmented(
                        "hotkeys-scope-setting",
                        t(cx, key::HOTKEYS_WORKS_IN),
                        [t(cx, key::HOTKEYS_GLOBAL), t(cx, key::HOTKEYS_IN_GAME)],
                        usize::from(game_only),
                        move |at, _, cx| hotkeys.update(cx, |hotkeys, cx| hotkeys.set_game_only(at == 1, cx)),
                    )
                    .size(Size::Md),
                ),
            )
            .child(setting(&APP, cx).child(renews))
            .children(groups)
            .when(count != 0, |tab| {
                let hotkeys = self.hotkeys.clone();
                let id = move |i: usize, cx: &App| SharedString::from(hotkeys.read(cx).store.extras()[i].clone()).into();
                let row = cx.processor(|view, at, _, cx| view.extra(at, cx));
                let height = line_height(Text::Name, cx) + line_height(Text::Hint, cx) + tk.u(7.);
                tab.child(head(key::SETTINGS_PLUGINS)).child(rows().flush().uniform("extra-keys", count, height, id, row))
            })
    }
}
