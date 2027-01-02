//! A guest's object, taken apart field by field: what is left at the end is not its kind's.

use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use model::panels::{GLYPHS, Glyph, Length, Tone};
use serde_json::{Map, Value};

pub(super) struct Fields(Map<String, Value>);

pub(super) const GAP: f32 = 8.;
const GAPS: [(&str, f32); 4] = [("none", 0.), ("tight", 4.), ("normal", GAP), ("wide", 16.)];
const TONES: [(&str, Tone); 6] = [
    ("normal", Tone::Normal),
    ("quiet", Tone::Quiet),
    ("accent", Tone::Accent),
    ("good", Tone::Good),
    ("warning", Tone::Warning),
    ("bad", Tone::Bad),
];

impl Fields {
    pub fn new(value: Value, what: &str) -> Result<Self> {
        let Value::Object(fields) = value else { bail!("{what} is an object") };
        Ok(Self(fields))
    }

    /// An empty place that is only a title.
    pub fn titled(title: Value) -> Self {
        Self(Map::from_iter([("title".to_owned(), title)]))
    }

    pub fn end(self, what: &str) -> Result<()> {
        match self.0.keys().next() {
            Some(extra) if name(extra) => bail!("{what} has no {extra}"),
            Some(_) => bail!("{what} has no such property"),
            None => Ok(()),
        }
    }

    pub fn optional(&mut self, key: &str) -> Option<Value> {
        self.0.remove(key).filter(|value| !value.is_null())
    }

    pub fn take(&mut self, key: &str) -> Result<Value> {
        self.optional(key).with_context(|| format!("{key} is missing"))
    }

    /// The one field an object has.
    pub fn only(self) -> Result<(String, Value)> {
        ensure!(self.0.len() == 1, "an expression has one operator");
        self.0.into_iter().next().context("an expression has one operator")
    }

    pub fn identifier(&mut self, key: &str) -> Result<Option<Arc<str>>> {
        self.optional(key).map(|value| identifier(value, key)).transpose()
    }

    pub fn choice<T: Copy>(&mut self, key: &str, default: T, of: &[(&str, T)]) -> Result<T> {
        let Some(value) = self.optional(key) else { return Ok(default) };
        let found = of.iter().find(|(name, _)| value.as_str() == Some(name));
        let names = || of.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        found.map(|(_, one)| *one).with_context(|| format!("{key} is one of {}", names()))
    }

    pub fn tone(&mut self) -> Result<Tone> {
        self.choice("tone", Tone::Normal, &TONES)
    }

    pub fn switch(&mut self, key: &str) -> Result<bool> {
        self.optional(key).map_or(Ok(false), |value| value.as_bool().with_context(|| format!("{key} is a flag")))
    }

    pub fn whole(&mut self, key: &str, default: u64, most: u64) -> Result<u64> {
        let Some(value) = self.optional(key) else { return Ok(default) };
        value.as_u64().filter(|n| (1..=most).contains(n)).with_context(|| format!("{key} is 1 to {most}"))
    }

    pub fn gap(&mut self, key: &str, default: f32) -> Result<f32> {
        self.optional(key).map_or(Ok(default), |value| gap(&value, key))
    }

    /// Above and below, then at the sides; one for all four.
    pub fn pads(&mut self, key: &str) -> Result<[f32; 2]> {
        match self.optional(key) {
            None => Ok([0.; 2]),
            Some(Value::Array(pads)) => match pads.as_slice() {
                [tall, wide] => Ok([gap(tall, key)?, gap(wide, key)?]),
                _ => bail!("{key} is one, or two: above and below, then at the sides"),
            },
            Some(value) => gap(&value, key).map(|pad| [pad; 2]),
        }
    }

    pub fn px(&mut self, key: &str, from: f64, to: f64) -> Result<Option<f32>> {
        let Some(value) = self.optional(key) else { return Ok(None) };
        value.as_f64().and_then(|px| within(px, from, to)).map(Some).with_context(|| format!("{key} is {from} to {to}"))
    }

    pub fn length(&mut self, key: &str) -> Result<Option<Length>> {
        let Some(value) = self.optional(key) else { return Ok(None) };
        let length = match &value {
            Value::String(word) if word == "fit" => Some(Length::Fit),
            Value::String(word) if word == "fill" => Some(Length::Fill),
            Value::String(part) => {
                let part = part.strip_suffix('%').and_then(|part| part.parse().ok()).and_then(|part| within(part, 1., 100.));
                part.map(|part| Length::Part(part / 100.))
            }
            value => value.as_f64().and_then(|px| within(px, 1., 4096.)).map(Length::Px),
        };
        length.map(Some).with_context(|| format!("{key} is fit, fill, a number of pixels or a share such as \"50%\""))
    }

    /// One of Impulse's glyphs by its name.
    pub fn glyph(&mut self, key: &str) -> Result<Option<Glyph>> {
        let Some(value) = self.optional(key) else { return Ok(None) };
        let found = GLYPHS.iter().find(|name| value.as_str() == Some(name));
        found.map(|name| Some(Glyph(name))).with_context(|| format!("{key} is one of {}", GLYPHS.join(", ")))
    }
}

/// A word or pixels.
fn gap(value: &Value, key: &str) -> Result<f32> {
    let found = match value {
        Value::String(word) => GAPS.iter().find(|(name, _)| name == word).map(|(_, gap)| *gap),
        value => value.as_f64().and_then(|px| within(px, 0., 128.)),
    };
    found.with_context(|| format!("{key} is none, tight, normal, wide or 0 to 128"))
}

fn within(px: f64, from: f64, to: f64) -> Option<f32> {
    (from..=to).contains(&px).then_some(px as f32)
}

pub(super) fn name(s: &str) -> bool {
    (1..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

pub(super) fn identifier(value: Value, key: &str) -> Result<Arc<str>> {
    let found = value.as_str().filter(|s| name(s)).with_context(|| format!("{key} is 1 to 64 letters, digits, - and _"))?;
    Ok(found.into())
}
