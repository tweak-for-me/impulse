//! Plugins' docks: listed after ours for as long as they are given, each around a plugin's view.

use std::rc::Rc;

use gpui_kit::{AnyElement, App, Div, Entity, IntoElement, Window, div, prelude::*, px};
use tweak_ui::{
    tokens,
    widgets::{Dropdown, MenuEvent, scroll_area},
};

use super::{Docks, Spec, bar_button, bar_slot};
use crate::ui::{assets::Icon, key, text::t};

impl Docks {
    pub fn set_extras(&mut self, extras: Vec<(Spec, crate::plugins::part::Part)>, cx: &App) {
        self.picker = (extras.len() > 3).then(|| extras.iter().map(|(spec, _)| spec.title.text(cx)).collect());
        self.picker_open = false;
        self.bodies.clear();
        let mut specs = Vec::with_capacity(extras.len());
        for (spec, view) in extras {
            self.bodies.insert(spec.id.clone(), view);
            specs.push(spec);
        }
        self.list(specs);
    }

    /// `extras` in place of the plugins' docks before. Places are kept: a dock that comes back is where it was.
    pub(super) fn list(&mut self, extras: Vec<Spec>) {
        self.specs.truncate(self.ours);
        self.specs.extend(extras.into_iter().map(Rc::new));
        let shown: std::collections::HashMap<_, _> = self.placed.iter().map(|p| (p.id.as_str(), p.shown)).collect();
        let drawn = |spec: &Spec| shown.get(spec.id.as_str()).copied().unwrap_or(spec.behaviour.shown);
        self.drawn = (self.ours..self.specs.len()).filter(|&i| drawn(&self.specs[i])).collect();
        let listed = |id: &str| self.specs.iter().any(|spec| spec.id == *id);
        self.toggles.retain(|id, _| listed(id));
        self.grab.take_if(|grab| !listed(&grab.spec.id));
    }

    pub(super) fn picker(&self, docks: &Entity<Self>, cx: &App) -> Option<Div> {
        let labels = self.picker.as_ref()?.clone();
        let current = labels.clone();
        let owner = docks.clone();
        let name = t(cx, key::SETTINGS_PLUGINS);
        let trigger = bar_button("hud-plugins", name.clone(), Icon::Code, cx);
        let event = move |event, _: &mut Window, cx: &mut App| {
            owner.update(cx, |docks, cx| {
                if !docks.picker.as_ref().is_some_and(|list| Rc::ptr_eq(list, &current)) {
                    return;
                }
                docks.picker_open = matches!(event, MenuEvent::Open(true));
                if let MenuEvent::Pick(at) = event
                    && let Some(spec) = docks.specs.get(docks.ours + at).cloned()
                {
                    docks.toggle(&spec, cx);
                }
                cx.notify();
            })
        };
        let menu = Dropdown::windowed(move |_| trigger, name, labels, None, px(300.), event).open(self.picker_open);
        Some(bar_slot(!self.drawn.is_empty(), cx).flex_none().child(menu))
    }

    /// What `spec` holds, when a plugin gave it.
    pub fn extra(&self, spec: &Spec, cx: &App) -> Option<AnyElement> {
        let part = self.bodies.get(&spec.id)?;
        let body = div().w_full().p(tokens(cx).u(3.5)).child(part.mount.clone());
        Some(scroll_area("content").size_full().child(body).into_any_element())
    }
}
