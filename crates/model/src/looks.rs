use std::sync::Arc;

use anyhow::Result;
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Look {
    pub id: String,
    pub title: String,
    /// One line.
    pub description: Option<String>,
    /// A 16:10 picture of it.
    pub picture: Option<String>,
    /// An image stage supplied from the same package, never a local path.
    pub background: Option<String>,
    #[serde(default)]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub patch: Map<String, Value>,
    /// Told from the patch.
    #[serde(skip)]
    pub changes: LookChanges,
}

/// What a look changes of the app's own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LookChanges {
    pub colors: bool,
    /// Its typefaces and sizes.
    pub text: bool,
    pub background: bool,
    /// Built-ins (`snow`, `new-year`) and each occupied layer slot, once.
    pub effects: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum At {
    Behind,
    Over,
    Button,
    Panel,
    Callout,
    Dialog,
}

impl At {
    pub fn name(self) -> &'static str {
        match self {
            Self::Behind => "behind",
            Self::Over => "over",
            Self::Button => "button",
            Self::Panel => "panel",
            Self::Callout => "callout",
            Self::Dialog => "dialog",
        }
    }
}

impl LookChanges {
    pub fn on(&self, at: At) -> bool {
        self.effects.iter().any(|name| name == at.name())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Layer {
    pub at: At,
    pub shader: String,
    #[serde(default = "one")]
    pub count: u32,
    #[serde(default)]
    pub numbers: Vec<Number>,
}

impl Layer {
    /// Its text and how it is compiled: one that is drawn many times places each copy itself.
    pub fn program(&self) -> (&str, bool) {
        (&self.shader, self.count > 1)
    }
}

fn one() -> u32 {
    1
}

/// References in a manifest or listing, resolved to values in an active generation.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Number {
    Constant(f32),
    Setting(String),
}

/// The most numbers a shader takes.
pub const NUMBERS: usize = 16;

/// As a shader gets them. An active look's settings are constants already.
pub fn packed(numbers: &[Number]) -> [f32; NUMBERS] {
    let mut slots = [0.; NUMBERS];
    for (slot, number) in slots.iter_mut().zip(numbers) {
        if let Number::Constant(value) = number {
            *slot = *value;
        }
    }
    slots
}

/// Files of one approved generation. Both calls block and recheck the file against its approved digest.
pub trait LookSource: Send + Sync {
    fn image(&self, name: &str) -> Result<Vec<u8>>;
    fn code(&self, name: &str, placed: bool) -> Result<Code>;
    fn art(&self, _style: &crate::styles::Style) -> Result<crate::styles::Art> {
        anyhow::bail!("no pin assets")
    }
}

/// One pair of shaders compiled locally from the same layer.
#[derive(Clone, Debug)]
pub struct Code {
    pub vertex: Arc<[u8]>,
    pub pixel: Arc<[u8]>,
}

/// Locally compiled Direct3D and Vulkan stages. The key includes the host, not the live settings.
#[derive(Clone, Debug)]
pub struct BodyCode {
    pub key: [u8; 32],
    pub bytes: Arc<[u8]>,
}

/// The shader compiler. Blocking. Errors begin with `line N:` in the author's text.
pub trait Shaders: Send + Sync {
    fn compile(&self, text: &str, placed: bool) -> Result<Code, String>;
    fn body(&self, _text: &str) -> Result<BodyCode, String> {
        Err("line 1: no body compiler".into())
    }
}
