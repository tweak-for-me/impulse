//! Controls of the mounted plugin cards.

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Focusable, Pixels, SharedString, Subscription, Window,
    component::{
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::*,
};
use model::{Installed, Setting, SettingKind, SourceId, Value};
use tweak_ui::{
    tokens,
    widgets::{Dropdown, MenuEvent, eyebrow, switch_pair},
};

use super::Plugins;
use crate::{
    settings::row,
    ui::{
        input::{field as boxed, input},
        key,
        select::select_face,
        text::text,
    },
};

pub(super) struct Field {
    state: Entity<InputState>,
    revision: usize,
    _relabel: Subscription,
    _keep: Subscription,
}

impl Field {
    fn new(plugins: Entity<Plugins>, id: SourceId, name: String, number: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (state, relabel) = input(key::PLUGINS_VALUE, window, cx);
        let keep = cx.subscribe(&state, move |_, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                return;
            }
            if matches!(event, InputEvent::Focus) {
                return;
            }
            let typed = state.read(cx).value().to_string();
            let Some(plugin) = plugins.read(cx).overview.row(&id).map(|r| &r.plugin).filter(|p| p.enabled) else { return };
            let Some(at) = plugin.settings.iter().position(|s| s.id == name) else { return };
            if plugin.values.get(at).is_none_or(|value| printed(value) == typed) {
                return;
            }
            // Invalid numbers go as text for the plugin's validation message.
            let value = match (number, typed.trim().replace(',', ".").parse::<f64>()) {
                (true, Ok(number)) => Value::Number(number),
                _ => Value::Text(typed),
            };
            plugins.update(cx, |plugins, cx| plugins.set_value(id.clone(), name.clone(), value, cx));
        });
        Self { state, revision: usize::MAX, _relabel: relabel, _keep: keep }
    }

    fn sync(&mut self, value: &Value, revision: usize, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if self.revision != revision {
            self.revision = revision;
            let shown = printed(value);
            if !self.state.focus_handle(cx).is_focused(window) && self.state.read(cx).value() != shown.as_str() {
                self.state.update(cx, |state, cx| state.set_value(shown, window, cx));
            }
        }
        self.state.clone()
    }
}

fn printed(value: &Value) -> String {
    match value {
        Value::Text(text) => text.clone(),
        Value::Number(number) if number.fract() == 0. && number.abs() < 1e15 => format!("{number:.0}"),
        Value::Number(number) => number.to_string(),
        Value::Switch(_) => String::new(),
    }
}

fn commit(plugins: Entity<Plugins>, plugin: SourceId, setting: String, value: Value) -> impl Fn(&mut App) + 'static {
    move |cx| plugins.update(cx, |plugins, cx| plugins.set_value(plugin.clone(), setting.clone(), value.clone(), cx))
}

pub fn rows(plugins: &Entity<Plugins>, plugin: &Installed, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let settings = plugin.settings.iter().zip(&plugin.values);
    settings
        .map(|(setting, value)| {
            let hint = setting.hint.as_ref().map_or_else(SharedString::default, |hint| text(cx, hint));
            let width = tokens(cx).px(200.);
            let row = row(text(cx, &setting.label), hint, cx);
            row.child(control(plugins, plugin, setting, value, Some(width), window, cx)).into_any_element()
        })
        .collect()
}

/// The setting `key` alone: its name over a control as wide as there is room, and what is typed in it, if it is typed.
pub(super) fn one(
    plugins: &Entity<Plugins>,
    plugin: &Installed,
    key: &str,
    window: &mut Window,
    cx: &mut App,
) -> Option<(Div, Option<Entity<InputState>>)> {
    let (setting, value) = plugin.settings.iter().zip(&plugin.values).find(|(setting, _)| setting.id == key)?;
    let name = eyebrow(text(cx, &setting.label), cx);
    let typed = matches!(setting.kind, SettingKind::Text { .. } | SettingKind::Number { .. });
    let typed = typed.then(|| typed_in(plugins, plugin, setting, value, window, cx));
    let field = v_flex().w_full().gap(tokens(cx).u(1.)).child(name).child(control(plugins, plugin, setting, value, None, window, cx));
    Some((field, typed))
}

fn control_id(plugin: &Installed, setting: &Setting) -> SharedString {
    format!("{}/{}", plugin.id.as_str(), setting.id).into()
}

fn typed_in(
    plugins: &Entity<Plugins>,
    plugin: &Installed,
    setting: &Setting,
    value: &Value,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let revision = plugins.read(cx).revision;
    let number = matches!(setting.kind, SettingKind::Number { .. });
    let owner = plugins.clone();
    let field = window.use_keyed_state((control_id(plugin, setting), usize::from(number)), cx, |window, cx| {
        Field::new(owner, plugin.id.clone(), setting.id.clone(), number, window, cx)
    });
    field.update(cx, |field, cx| field.sync(value, revision, window, cx))
}

/// `width`: none takes all there is.
fn control(
    plugins: &Entity<Plugins>,
    plugin: &Installed,
    setting: &Setting,
    value: &Value,
    width: Option<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = control_id(plugin, setting);
    let name = text(cx, &setting.label);
    let set = |value: Value| commit(plugins.clone(), plugin.id.clone(), setting.id.clone(), value);
    match (&setting.kind, value) {
        (SettingKind::Switch, Value::Switch(on)) => {
            let set = set(Value::Switch(!on));
            switch_pair(id, name, *on, cx).on_press(move |_, _, cx| set(cx)).into_any_element()
        }
        (SettingKind::Choice { options }, Value::Text(current)) => {
            let menu = window.use_keyed_state(id.clone(), cx, |_, _| false);
            let labels = options.iter().map(|(_, label)| text(cx, label));
            let sets: Vec<_> = options.iter().map(|(option, _)| set(Value::Text(option.clone()))).collect();
            let at = options.iter().position(|(option, _)| option == current);
            let open = *menu.read(cx);
            let trigger = |label: SharedString| {
                let face = select_face(id, label.clone(), cx).aria_description(label);
                face.when_some(width, |face, width| face.w(width))
            };
            let choice = Dropdown::new(trigger, name, labels, at, move |event, _, cx| {
                menu.update(cx, |open, cx| {
                    *open = matches!(event, MenuEvent::Open(true));
                    cx.notify();
                });
                if let MenuEvent::Pick(at) = event {
                    sets[at](cx);
                }
            });
            choice.open(open).into_any_element()
        }
        _ => {
            let state = typed_in(plugins, plugin, setting, value, window, cx);
            let field = boxed(&state, name, cx);
            field.map(|field| if let Some(width) = width { field.w(width) } else { field.w_full() }).into_any_element()
        }
    }
}
