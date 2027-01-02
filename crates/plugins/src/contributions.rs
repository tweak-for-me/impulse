use std::collections::HashSet;

use anyhow::{Result, anyhow, ensure};
use model::{
    SourceId, automation,
    extensions::{Item, Slot, qualified},
    looks::{Look, LookChanges},
    market::{Part, Place},
    styles::Style,
};
use sdk::manifest::Manifest;
use tweak_theme::{Decor, Stage};

use crate::{
    manifest::plain,
    mistakes::{Located, Unread, known, rows},
    words,
};

/// The part a source of maps is: the manifest names it by its `kind`, not among the parts.
pub const MAPS: &str = "maps";

pub struct Contributions {
    pub items: Vec<Item>,
    pub sites: Vec<model::discovery::Site>,
    pub paces: crate::discovery::Paces,
    pub looks: Vec<Look>,
    pub styles: Vec<Style>,
    /// What of its looks the theme skips.
    pub faults: Vec<anyhow::Error>,
}

pub fn read(manifest: &Manifest, source: &SourceId, unread: &mut Vec<Unread>) -> Result<Contributions> {
    let executable = manifest.kind.is_some() || !manifest.contributes.is_empty();
    ensure!(executable == manifest.module.is_some(), "a provider or contribution requires exactly one module");
    ensure!(executable || !manifest.tables.is_empty() || !manifest.looks.is_empty() || !manifest.styles.is_empty(), "empty plugin");
    ensure!(executable || (manifest.permissions.is_empty() && manifest.hosts.is_empty() && manifest.links.is_empty()), "data pack grants");
    let mut permissions = HashSet::new();
    for (n, grant) in manifest.permissions.iter().enumerate() {
        let mut check = || {
            let known = matches!(grant.as_str(), "storage" | "background") || automation::PERMISSIONS.contains(&grant.as_str());
            ensure!(known, "{grant:?} is not a permission");
            ensure!(permissions.insert(grant.as_str()), "asked twice");
            Ok(())
        };
        check().at(&format!("permissions.{n}"))?;
    }
    ensure!(manifest.contributes.len() + manifest.looks.len() + manifest.styles.len() <= 32, "too many contributions");
    let mut ids = HashSet::new();
    let mut check = |id: &str, title: &str, description: &Option<String>| {
        ensure!(plain(id, 48) && ids.insert(id.to_owned()), "the id {id:?}: [a-z0-9-], and each its own");
        words::line(title, words::TITLE).map_err(|e| anyhow!("the title {e}"))?;
        words::maybe_line(description, words::LINE).map_err(|e| anyhow!("the description {e}"))
    };
    let mut single = HashSet::new();
    let mut items = Vec::new();
    let (mut sites, mut paces) = Default::default();
    for (at, row) in rows("contributes", &manifest.contributes) {
        let mut body = row.clone();
        if row["slot"] == "tables" {
            (sites, paces) = crate::discovery::sites(manifest, source, body["sites"].take()).at(&at)?;
            body.as_object_mut().unwrap().remove("sites");
        }
        let item: Item = known(&body, &at, unread).map_err(Into::into).at(&at)?;
        let mut row = || {
            check(&item.id, &item.title, &item.description)?;
            let mut seen = HashSet::new();
            for name in item.inputs.iter().flatten() {
                let granted = permissions.contains(format!("read.{name}").as_str());
                ensure!(seen.insert(name) && granted, "the input {name:?} needs the permission read.{name}, once");
            }
            if matches!(item.slot, Slot::Autofind | Slot::Tables | Slot::Background) {
                ensure!(single.insert(item.slot), "a second part of a slot that takes one");
            }
            ensure!(item.slot != Slot::Background || permissions.contains("background"), "needs the permission background");
            ensure!(item.slot != Slot::Info || permissions.contains(automation::READ_GAME), "needs the permission read.game");
            Ok(())
        };
        row().at(&at)?;
        items.push(item);
    }
    if !manifest.tables.is_empty() {
        crate::discovery::validate_tables(&manifest.tables)?;
        if !single.contains(&Slot::Tables) {
            check("tables", &manifest.name, &None)?;
            items.push(Item { id: "tables".into(), title: manifest.name.clone(), description: None, slot: Slot::Tables, inputs: None });
        }
    }
    let (mut looks, mut faults) = (Vec::new(), Vec::new());
    for (at, row) in rows("looks", &manifest.looks) {
        let mut look: Look = known(row, &at, unread).map_err(Into::into).at(&at)?;
        check(&look.id, &look.title, &look.description).and_then(|()| complete(&mut look)).at(&at)?;
        crate::looks::settings(look.layers.iter().flat_map(|l| &l.numbers), manifest).at(&at)?;
        if let Some(picture) = &look.picture {
            crate::looks::picture(picture).at(&format!("{at}.picture"))?;
        }
        faults.extend(tweak_theme::faults(&look.patch).into_iter().filter_map(|fault| {
            let (key, why) = fault.split_once(": ")?;
            Err::<(), _>(anyhow!("{why}")).at(&format!("{at}.patch.{key}")).err()
        }));
        look.id = qualified(source, &look.id);
        looks.push(look);
    }
    let mut styles = Vec::new();
    for (at, row) in rows("styles", &manifest.styles) {
        let mut style: Style = known(row, &at, unread).map_err(Into::into).at(&at)?;
        check(&style.id, &style.title, &style.description).and_then(|()| crate::looks::style(&style, manifest)).at(&at)?;
        style.id = qualified(source, &style.id);
        styles.push(style);
    }
    Ok(Contributions { items, sites, paces, looks, styles, faults })
}

/// Checks `look`'s patch and tells from it what the look changes.
pub fn complete(look: &mut Look) -> Result<()> {
    crate::looks::validate(look)?;
    let ((knobs, overrides), (own, plain)) = (tweak_theme::read(&[&look.patch]), tweak_theme::read(&[]));
    let moving = [(knobs.stage == Stage::Snow).then_some("snow"), (knobs.decor == Decor::NewYear).then_some("new-year")];
    look.changes = LookChanges {
        colors: overrides != plain
            || (&knobs.accent, knobs.mode) != (&own.accent, own.mode)
            || [knobs.contrast, knobs.ground, knobs.lift, knobs.tint] != [own.contrast, own.ground, own.lift, own.tint],
        text: (&knobs.font, &knobs.mono, knobs.style, knobs.text) != (&own.font, &own.mono, own.style, own.text),
        background: look.background.is_some() || (knobs.stage, knobs.surface) != (own.stage, own.surface),
        effects: moving.into_iter().flatten().map(str::to_owned).collect(),
    };
    for layer in &look.layers {
        if !look.changes.on(layer.at) {
            look.changes.effects.push(layer.at.name().into());
        }
    }
    look.changes.background |= look.changes.on(model::looks::At::Behind);
    Ok(())
}

impl Contributions {
    /// Every part as the plugin's page lists them, ids bare.
    pub fn parts(&self, manifest: &Manifest) -> Vec<Part> {
        let bare = |id: &str| id.rsplit_once('/').map_or(id, |(_, id)| id).to_owned();
        let part = |id: String, place, title: &str, description: &Option<String>| Part {
            id,
            place,
            title: title.to_owned(),
            description: description.clone(),
        };
        let maps = manifest.kind.map(|_| part(MAPS.into(), Place::Maps, &manifest.name, &None));
        let items = self.items.iter().map(|item| {
            let place = if item.slot == Slot::Tables && self.sites.is_empty() { Place::TablePack } else { Place::Slot(item.slot) };
            part(item.id.clone(), place, &item.title, &item.description)
        });
        let looks = self.looks.iter().map(|look| part(bare(&look.id), Place::Look, &look.title, &look.description));
        let styles = self.styles.iter().map(|style| part(bare(&style.id), Place::PinStyle, &style.title, &style.description));
        maps.into_iter().chain(items).chain(looks).chain(styles).collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_look_tells_what_it_changes_from_its_patch() {
        let changes = |patch: serde_json::Value| {
            let mut look: Look = serde_json::from_value(json!({"id": "a", "title": "A", "patch": patch})).unwrap();
            complete(&mut look).unwrap();
            look.changes
        };
        assert_eq!(changes(json!({"accent": "#45C8DA"})), LookChanges { colors: true, ..LookChanges::default() });
        assert_eq!(changes(json!({"text": 18})), LookChanges { text: true, ..LookChanges::default() });
        let winter = changes(json!({"stage": "snow", "decor": "new-year"}));
        assert!(winter.background && winter.effects == ["snow", "new-year"]);
    }
}
