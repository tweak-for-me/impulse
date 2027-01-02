use gpui_kit::{
    AnyElement, Context, Div, IntoElement, SharedString,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{
    Installed,
    extensions::Slot,
    market::{Part, Place},
};
use tweak_ui::{
    tokens,
    widgets::{RadioLook, Size, SortRow, eyebrow, hint, icon, picture, radio_group, segmented, sortable, switch_pair},
};

use super::{PluginsView, adds, view::numbered};
use crate::{
    settings::row,
    ui::{
        assets::Icon,
        key::*,
        text::{t, tf},
    },
};

/// What is in a place where parts go one after another: in the overlay after the app's own mods.
pub(super) fn placed(client: &client::plugins::Plugins, slot: Slot) -> Vec<client::plugins::Placed> {
    client.place(slot, if slot == Slot::Dock { &[crate::overlay::MODS] } else { &[] })
}

impl PluginsView {
    pub(super) fn replacements(&self, slot: Slot, full: bool, cx: &Context<Self>) -> AnyElement {
        let owner = self.plugins.read(cx);
        let list = owner.client().place(slot, &["own"]);
        let label = adds::place(&Place::Slot(slot), cx);
        let current = list.iter().position(|p| p.on).unwrap_or_default();
        let names: Vec<_> = list
            .iter()
            .map(|p| p.part.as_ref().map(|(_, part)| SharedString::from(part.title.clone())).unwrap_or_else(|| t(cx, PLUGINS_OWN)))
            .collect();
        let leads = list
            .iter()
            .zip(&names)
            .map(|(placed, name)| {
                let art = match &placed.part {
                    Some((id, _)) => owner.installed(id).and_then(|plugin| owner.icon(plugin)),
                    None => Some(super::brand()),
                };
                Some(picture(name.clone(), art).size(if full { 20. } else { 16. }).decoration())
            })
            .collect::<Vec<_>>();
        let details = full.then(|| {
            list.iter()
                .map(|placed| {
                    if placed.on {
                        return t(cx, PLUGINS_IN_PLACE);
                    }
                    if let Some((id, _)) = &placed.part
                        && let Some(p) = owner.installed(id)
                    {
                        return p.about.description.clone().unwrap_or_else(|| p.name.clone()).into();
                    }
                    t(
                        cx,
                        match slot {
                            Slot::Home => PLUGINS_HOME_HELP,
                            Slot::Session => PLUGINS_SESSION_HELP,
                            _ => PLUGINS_FOUND_HELP,
                        },
                    )
                })
                .collect::<Vec<_>>()
        });
        let choose = cx.processor(move |view, at: usize, _, cx| {
            let Some(choice) = list.get(at) else { return };
            view.plugins.update(cx, |owner, cx| match &choice.part {
                Some((id, part)) => owner.choose(id.clone(), slot, part.id.clone(), true, cx),
                None => owner.use_own(slot, cx),
            });
        });
        let id = ("replace", slot as usize);
        let group = if let Some(details) = details {
            let accent = tokens(cx).color.accent.ink;
            let hints = details.into_iter().enumerate().map(|(at, s)| Some(hint(s, cx).when(at == current, |s| s.text_color(accent))));
            radio_group(id, label, names, current, choose).look(RadioLook::Rows).trailing(hints).divided()
        } else {
            segmented(id, label, names, current, choose).size(Size::Sm)
        };
        group.leads(leads).disabled(owner.client().safe_mode()).into_any_element()
    }

    pub(super) fn part_switch(&self, plugin: &Installed, part: &Part, slot: Slot, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (id, key) = (plugin.id.clone(), part.id.clone());
        let owner = self.plugins.read(cx);
        let on = owner.client().chosen(&id, slot, &key);
        switch_pair(SharedString::from(model::extensions::qualified(&id, &key)), part.title.clone(), on, cx)
            .disabled(!plugin.enabled || plugin.failure.is_some() || owner.client().safe_mode())
            .on_press(
                cx.listener(move |v, _, _, cx| v.plugins.update(cx, |owner, cx| owner.choose(id.clone(), slot, key.clone(), !on, cx))),
            )
    }

    pub(super) fn places(&self, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let mut body = v_flex()
            .gap(tk.u(4.))
            .child(h_flex().justify_between().child(eyebrow(t(cx, PLUGINS_ONE_AT_A_TIME), cx)).child(hint(t(cx, PLUGINS_ONE_HINT), cx)));
        let mut singles = v_flex();
        for (slot, about) in [(Slot::Home, PLUGINS_HOME_HELP), (Slot::Session, PLUGINS_SESSION_HELP), (Slot::Autofind, PLUGINS_FOUND_HELP)]
        {
            singles = singles.child(row(adds::place(&Place::Slot(slot), cx), t(cx, about), cx).child(self.replacements(slot, false, cx)));
        }
        body = body.child(singles);
        let owner = self.plugins.read(cx);
        for (slot, about) in [(Slot::Panel, PLUGINS_PAGE_HELP), (Slot::Dock, PLUGINS_OVERLAY_HELP), (Slot::Status, PLUGINS_STATUS_HELP)] {
            let list = placed(owner.client(), slot);
            let heading = adds::place(&Place::Slot(slot), cx);
            let title = h_flex().justify_between().child(eyebrow(numbered(&heading, list.len(), cx), cx)).child(hint(t(cx, about), cx));
            let ids: Vec<_> = list.iter().map(|placed| placed.id.clone()).collect();
            let rows = list.iter().map(|placed| {
                let title = placed.part.as_ref().map_or_else(|| t(cx, PLUGINS_MODS), |(_, part)| part.title.clone().into());
                let moves = [PLUGINS_MOVE_UP, PLUGINS_MOVE_DOWN].map(|k| tf(cx, k, &[("name", Arg::Str(&title))]));
                let item = SortRow::new(SharedString::from(placed.id.clone()), title, moves).dimmed(!placed.on);
                if let Some((id, part)) = &placed.part
                    && let Some(plugin) = owner.installed(id)
                {
                    item.lead(picture(plugin.name.clone(), owner.icon(plugin)).size(20.).decoration())
                        .hint(plugin.name.clone())
                        .trailing(self.part_switch(plugin, part, slot, cx))
                } else {
                    item.lead(h_flex().justify_center().size(tk.px(20.)).child(icon(Icon::Mods.path(), 14., tk.color.text_3)))
                        .hint(t(cx, PLUGINS_OWN))
                        .trailing(eyebrow(t(cx, PLUGINS_ALWAYS), cx).px(tk.u(3.)))
                }
            });
            let owner = self.plugins.clone();
            let position = t(cx, PLUGINS_MOVING);
            let ordered = sortable(
                ("sort", slot as usize),
                heading,
                rows,
                move |name, pos| format!("{name}, {position} {pos}"),
                move |from, to, _, cx| {
                    let mut order = ids.clone();
                    let id = order.remove(from);
                    order.insert(to, id);
                    owner.update(cx, |owner, cx| owner.run(move |client| client.reorder(slot, order), cx));
                },
            );
            body = body.child(v_flex().gap(tk.u(2.)).child(title).when_else(
                list.is_empty(),
                |v| v.child(hint(t(cx, PLUGINS_NONE), cx)),
                |v| v.child(ordered),
            ));
        }
        body
    }
}
