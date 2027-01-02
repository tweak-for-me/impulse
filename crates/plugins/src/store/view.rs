//! An installed plugin as `model` shows it: settings, values and the rest of `Installed`.

use model::{Failure, Installed, Setting, SettingKind, SourceId, Text, Value, looks::Look};
use sdk::manifest::{Field, FieldKind};

use super::lock::Entry;
use crate::{
    manifest::{self, Parsed},
    settings,
};

/// The row of `entry`, all but its sizes; one whose manifest no longer reads says why.
pub fn installed(source: &SourceId, entry: &Entry, read: Result<Vec<u8>, Failure>, failure: Option<Failure>) -> Installed {
    let mut row = Installed {
        id: source.clone(),
        name: source.as_str().to_owned(),
        version: entry.version.clone(),
        about: Default::default(),
        needs: Default::default(),
        access: entry.access.clone(),
        parts: Vec::new(),
        looks: Vec::new(),
        enabled: entry.enabled,
        settings: Vec::new(),
        values: Vec::new(),
        origin: entry.origin.clone(),
        digest: crate::bundle::digest(&entry.files),
        installed: entry.installed,
        approved: entry.approved,
        folder: Default::default(),
        files: entry.files.keys().cloned().collect(),
        file_bytes: 0,
        bytes: 0,
        storage_bytes: 0,
        failure,
    };
    let parsed = read.and_then(|bytes| {
        row.name = manifest::name(&bytes).unwrap_or(std::mem::take(&mut row.name));
        manifest::parse(&bytes).map_err(Failure::from)
    });
    let Parsed { manifest, contributions, .. } = match parsed {
        Ok(parsed) => parsed,
        Err(failure) => return Installed { failure: Some(failure), ..row },
    };
    let resolved = settings::resolve(&manifest.settings, &entry.values);
    // A file the lock does not name is not the plugin's: it is never asked for.
    let held = |name: &String| entry.files.contains_key(name);
    let mut about = manifest::about_of(&manifest);
    about.icon = about.icon.filter(held);
    Installed {
        name: manifest.name.clone(),
        about,
        needs: manifest::needs_of(&manifest),
        parts: contributions.parts(&manifest),
        looks: contributions.looks.into_iter().map(|look| Look { picture: look.picture.clone().filter(held), ..look }).collect(),
        settings: manifest.settings.iter().map(|field| setting(source, field)).collect(),
        values: manifest.settings.iter().filter_map(|field| resolved.get(&field.id)).map(value).collect(),
        ..row
    }
}

fn setting(source: &SourceId, field: &Field) -> Setting {
    let kind = match &field.kind {
        FieldKind::Switch => SettingKind::Switch,
        FieldKind::Text { max_length } => SettingKind::Text { max_length: *max_length },
        FieldKind::Number { min, max, step } => SettingKind::Number { min: *min, max: *max, step: *step },
        FieldKind::Choice { options } => {
            SettingKind::Choice { options: options.iter().map(|option| (option.id.clone(), Text::key(source, &option.label))).collect() }
        }
    };
    Setting {
        id: field.id.clone(),
        kind,
        label: Text::key(source, &field.label),
        hint: field.hint.as_deref().map(|hint| Text::key(source, hint)),
        required: field.required,
    }
}

/// A value `fits` accepted, as the UI takes it.
fn value(json: &serde_json::Value) -> Value {
    match json {
        serde_json::Value::Bool(on) => Value::Switch(*on),
        serde_json::Value::Number(number) => Value::Number(number.as_f64().unwrap_or_default()),
        serde_json::Value::String(text) => Value::Text(text.clone()),
        _ => Value::Text(String::new()),
    }
}

/// The JSON `settings::fits` checks; `None` for a number that is not finite.
pub fn to_json(value: &Value) -> Option<serde_json::Value> {
    Some(match value {
        Value::Switch(on) => (*on).into(),
        Value::Text(text) => text.clone().into(),
        // A whole number stays whole: it must equal the default's when they match.
        Value::Number(number) if number.fract() == 0. && number.abs() < 9e15 => (*number as i64).into(),
        Value::Number(number) => serde_json::Number::from_f64(*number)?.into(),
    })
}
