//! `manifest.json`, beside the module: who the plugin is, what it may reach, what the user can set.
//! The format only: the host checks every field when it installs and when it opens a plugin.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Manifest {
    /// `[a-z0-9-]`, at most 25 bytes; the plugin's source is `plugin-<id>`.
    pub id: String,
    pub name: String,
    pub version: String,
    /// The wire version it speaks: `crate::API`.
    pub api: u32,
    #[serde(default)]
    pub kind: Option<Kind>,
    /// A sibling .js or .wasm file. Omitted in a data pack.
    #[serde(default)]
    pub module: Option<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    /// Parts of the app's UI and its work: `{"id", "slot", "title", "description", "inputs"}`. `description` is one line
    /// for the plugin's page, here and in `looks` and `styles`.
    #[serde(default)]
    pub contributes: Vec<Value>,
    #[serde(default)]
    pub tables: Vec<Table>,
    /// Themes: `id`, `title`, `description`, `patch`, 16:10 `picture`, `background` and `layers` (see `plugins/SHADERS.md`).
    /// Each layer names `at`, a WGSL `shader`, optional `count` and `numbers` (values or setting ids).
    #[serde(default)]
    pub looks: Vec<Value>,
    /// Pins: `{"id", "title", "description", "design"}`.
    #[serde(default)]
    pub styles: Vec<Value>,
    /// Hosts it fetches from, over https only: `api.example.com`, or `*.example.com` for that domain and below it.
    #[serde(default)]
    pub hosts: Vec<String>,
    /// Hosts a web link in its texts may open, in the same forms.
    #[serde(default)]
    pub links: Vec<String>,
    /// The content locales it serves, BCP 47 tags; the first is asked when none is closer.
    pub locales: Vec<String>,
    /// Days an answer without a revision stays fresh.
    #[serde(default = "week")]
    pub refresh: u32,
    #[serde(default)]
    pub settings: Vec<Field>,
    /// Who made it, at most 64 characters. This and the rest says what the plugin is, for its page: plain text, never
    /// read as markup, trusted for nothing.
    #[serde(default)]
    pub author: Option<String>,
    /// The author's page, https.
    #[serde(default)]
    pub author_url: Option<String>,
    /// What it does in one line, at most 160 characters.
    #[serde(default)]
    pub description: Option<String>,
    /// A square picture of the plugin: `icon.png` beside the manifest (or .jpg, .jpeg, .webp, .svg), or one of its
    /// `assets/`.
    #[serde(default)]
    pub icon: Option<String>,
    /// As SPDX names it: `MIT`, `CC-BY-4.0`.
    #[serde(default)]
    pub license: Option<String>,
    /// Where its code is, https.
    #[serde(default)]
    pub source: Option<String>,
    /// Where to write to the author or thank them, https, at most 4.
    #[serde(default)]
    pub support: Vec<String>,
    /// The oldest Impulse it works with: `0.19.0`.
    #[serde(default)]
    pub impulse: Option<String>,
    /// Where it works: `windows`, `linux` (the app under Wine or Proton). None named, everywhere.
    #[serde(default)]
    pub systems: Vec<String>,
}

/// A static table under assets/. No module or network grant is required.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Table {
    pub title: String,
    pub game: String,
    pub file: String,
    #[serde(default, alias = "game_version")]
    pub version: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
}

/// One independently searched site of a `tables` contribution.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Site {
    pub id: String,
    pub host: String,
    pub title: String,
    #[serde(default)]
    pub pace: Option<Pace>,
}

/// No more `requests` than this to the host in as many `seconds`; one over them waits.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub requests: u32,
    pub seconds: u32,
}

fn week() -> u32 {
    7
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Maps,
}

/// A setting the host draws on the plugin's page and hands to every call; the guest cannot write it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Field {
    pub id: String,
    #[serde(flatten)]
    pub kind: FieldKind,
    /// A value of the field's kind.
    pub default: Value,
    /// Message ids of the plugin's catalog.
    pub label: String,
    #[serde(default)]
    pub hint: Option<String>,
    /// For a text: the plugin does not work while it is empty, and the app says so after the install.
    #[serde(default)]
    pub required: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FieldKind {
    /// A boolean.
    Switch,
    /// A string of at most `max_length` characters.
    Text { max_length: u32 },
    /// A number from `min` to `max`, a whole number of `step`s from `min`.
    Number { min: f64, max: f64, step: f64 },
    /// One of the options' ids.
    Choice { options: Vec<Choice> },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Choice {
    pub id: String,
    /// A message id of the plugin's catalog.
    pub label: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_reads_its_kind_beside_its_other_fields() {
        let field: Field =
            serde_json::from_str(r#"{"id": "level", "kind": "number", "min": 1, "max": 9, "step": 1, "default": 5, "label": "level"}"#)
                .unwrap();
        assert_eq!((field.kind, field.default, field.hint), (FieldKind::Number { min: 1., max: 9., step: 1. }, Value::from(5), None));
    }
}
