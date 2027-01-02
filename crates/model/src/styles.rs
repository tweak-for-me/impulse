use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use crate::{
    Solid,
    looks::{BodyCode, Number, packed},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Shape {
    Round,
    Flag,
    Icon,
    Diamond,
}

impl Shape {
    pub const ALL: [Self; 4] = [Self::Round, Self::Flag, Self::Icon, Self::Diamond];
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Style {
    pub id: String,
    pub title: String,
    /// One line for the plugin's page.
    pub description: Option<String>,
    #[serde(default)]
    pub design: Design,
    pub body: Option<Distance>,
    #[serde(default)]
    pub marks: Marks,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct Design {
    pub normal: Shape,
    pub tracked: Shape,
    pub aimed: Shape,
    pub solid: Option<Solid>,
    pub body_percent: u8,
    pub tint: Option<u32>,
    pub body_tint: Option<u32>,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            normal: Shape::Round,
            tracked: Shape::Round,
            aimed: Shape::Round,
            solid: None,
            body_percent: 100,
            tint: None,
            body_tint: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Distance {
    pub shader: String,
    pub size: [f32; 2],
    #[serde(default)]
    pub numbers: Vec<Number>,
}

impl Distance {
    pub fn uniforms(&self) -> Uniforms {
        Uniforms { size: self.size, numbers: packed(&self.numbers) }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Marks {
    pub normal: Option<String>,
    pub tracked: Option<String>,
    pub aimed: Option<String>,
}

impl Marks {
    pub fn files(&self) -> [Option<&str>; 3] {
        [self.normal.as_deref(), self.tracked.as_deref(), self.aimed.as_deref()]
    }
}

/// An inspected SVG's inner shapes. The pin stands at the origin.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub view: [f64; 4],
    pub icon: [f64; 3],
    pub svg: String,
}

/// Only loaded from an approved generation. In normal, tracked and aimed order.
#[derive(Clone, Debug, Default)]
pub struct Art {
    pub marks: [Option<Mark>; 3],
    pub body: Option<(BodyCode, Uniforms)>,
}

impl Style {
    pub fn has_art(&self) -> bool {
        self.body.is_some() || self.marks.files().into_iter().any(|name| name.is_some())
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(body) = &self.body {
            let [half, tall] = body.size;
            ensure!((0.05..=1.).contains(&half) && (0.25..=2.).contains(&tall), "body size: half width 0.05 to 1, height 0.25 to 2");
        }
        let design = self.design;
        ensure!((50..=150).contains(&design.body_percent), "body scale");
        ensure!([design.tint, design.body_tint].into_iter().flatten().all(|rgb| rgb <= 0xffffff), "expected RGB tint");
        // The column beside a flag is laid out before the aimed pin is known.
        for shape in [design.tracked, design.aimed] {
            ensure!((shape == Shape::Flag) == (design.normal == Shape::Flag), "label alignment");
        }
        Ok(())
    }
}

/// The live values for a compiled distance function. Dimensions are half-width and full height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uniforms {
    pub size: [f32; 2],
    pub numbers: [f32; 16],
}

/// Straight BGRA on transparent squares, in request order.
pub struct Samples {
    pub side: u32,
    pub pixels: Vec<Vec<u8>>,
}
