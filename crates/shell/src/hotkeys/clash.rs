//! Names and tips for the bindings that fire together.

use std::collections::HashMap;

use client::{
    bindings::{Bound, Global, Target},
    profile::Profiles,
    trainer::Sheet,
};
use gpui_kit::{App, SharedString};
use i18n::Arg;

use super::{Hotkeys, caption};
use crate::ui::{
    key,
    text::{t, tf},
};

pub struct Clash {
    pub tip: SharedString,
    /// The tip where the key is only read.
    pub read: SharedString,
    pub with: Vec<(Target, SharedString)>,
}

pub(super) fn relate(hotkeys: &Hotkeys, profiles: &Profiles, sheets: &[&Sheet], live: &[&Sheet], cx: &App) -> HashMap<Target, Clash> {
    let held = sheets.iter().map(|sheet| Bound {
        trainer: &sheet.trainer,
        cheats: sheet.cheats(),
        slots: &sheet.hotkeys,
        values: &sheet.value_keys,
        collections: profiles.trainer(&sheet.trainer).keyed().map(|(collection, chord)| (collection.id, chord)).collect(),
        live: live.iter().any(|other| other.id == sheet.id),
    });
    let name = |target: &Target| match target {
        Target::Global(Global::Overlay) => t(cx, key::SETTINGS_OVERLAY),
        Target::Global(global) => t(cx, caption(*global)),
        Target::Extra(id) => hotkeys.extras[id].label.clone(),
        Target::Cheat { trainer, cheat, .. } | Target::Value { trainer, cheat, .. } => {
            let sheet = sheets.iter().find(|sheet| sheet.trainer == *trainer);
            let cheat = sheet.and_then(|sheet| sheet.cheats().iter().find(|found| found.id == *cheat));
            cheat.map(|cheat| SharedString::from(cheat.name.clone())).unwrap_or_default()
        }
        Target::Collection { trainer, id } => {
            profiles.trainer(trainer).collection(*id).map(|of| SharedString::from(of.name.clone())).unwrap_or_default()
        }
    };
    hotkeys
        .store
        .clashes(held)
        .into_iter()
        .map(|(target, others)| {
            let with: Vec<_> = others.iter().map(|other| (other.clone(), name(other))).collect();
            let names = with.iter().map(|(_, name)| name.as_ref()).collect::<Vec<_>>().join(", ");
            let said = |key| tf(cx, key, &[("names", Arg::Str(&names))]);
            (target, Clash { tip: said(key::HOTKEYS_CLASH_TIP), read: said(key::HOTKEYS_ALSO_FIRES), with })
        })
        .collect()
}
