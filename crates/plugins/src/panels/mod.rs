//! A guest's view. Check each budget before descending, including into a list's template; an error names the node.

mod controls;
mod expr;
mod fields;
mod lists;
#[cfg(test)]
mod tests;

use std::{collections::HashSet, sync::Arc};

use anyhow::{Context, Result, bail, ensure};
use model::panels::{Align, Body, Expr, Flow, Group, HERE, Hint, Node, Pad, Prose, Role, Scalar, Sizing, Tone, View, valid_prose};
use serde_json::Value;

use expr::{Expressions, flag, number, whole_path};
use fields::{Fields, GAP};

const MAX_NODES: usize = 256;
const MAX_DEPTH: usize = 24;
/// Each row on the screen is made of these.
const MAX_IN_ROW: usize = 24;
/// Several of one button are told apart by `when`.
const MAX_HINTS: usize = 16;

#[derive(Default)]
struct Parser {
    keys: HashSet<Arc<str>>,
    inputs: usize,
    lists: usize,
    expressions: Expressions,
}

pub fn import(value: Value) -> Result<View> {
    let mut root = Fields::new(value, "a view")?;
    let mut parser = Parser::default();
    let (large, back, focus) = (root.switch("large")?, root.identifier("back")?, root.identifier("focus")?);
    let hints = match root.optional("hints") {
        None => vec![],
        Some(Value::Array(hints)) if hints.len() <= MAX_HINTS => {
            hints.into_iter().map(|hint| parser.hint(hint).context("in hints")).collect::<Result<_>>()?
        }
        Some(_) => bail!("hints is a list of at most {MAX_HINTS}"),
    };
    let root = parser.node(root, "0".into(), 1, false)?;
    ensure!(focus.as_ref().is_none_or(|key| parser.keys.contains(key)), "focus names no node of this view");
    Ok(View { large, back, focus, hints, root })
}

impl Parser {
    fn hint(&mut self, value: Value) -> Result<Hint> {
        const PADS: [(&str, Pad); 5] = [("a", Pad::A), ("b", Pad::B), ("x", Pad::X), ("y", Pad::Y), ("lb-rb", Pad::Bumpers)];

        let mut fields = Fields::new(value, "a hint")?;
        let named = fields.take("button")?;
        let pad = PADS.iter().find(|(name, _)| named.as_str() == Some(name)).context("button is one of a, b, x, y, lb-rb")?.1;
        let label = self.needed(&mut fields, "label", false)?;
        let when = self.flag(&mut fields, "when", false)?;
        let press = self.press(&mut fields, false)?;
        ensure!(press.is_none() || matches!(pad, Pad::X | Pad::Y), "only x and y take an action: the others are Impulse's own");
        fields.end("a hint")?;
        Ok(Hint { pad, label, when, press })
    }

    /// `at`: its key unless it says one; no name has a dot, so the two never meet.
    fn node(&mut self, mut fields: Fields, at: String, depth: usize, row: bool) -> Result<Node> {
        ensure!(depth <= MAX_DEPTH && self.keys.len() < MAX_NODES, "a view has at most {MAX_NODES} nodes, {MAX_DEPTH} deep");
        let key = fields.identifier("key")?.unwrap_or_else(|| at.into());
        ensure!(&*key != HERE, "{HERE} is where the focus is, never a key");
        ensure!(self.keys.insert(key.clone()), "two nodes have the key {key}");
        self.filled(key.clone(), fields, depth, row).with_context(|| format!("in {key}"))
    }

    fn filled(&mut self, key: Arc<str>, mut fields: Fields, depth: usize, row: bool) -> Result<Node> {
        let when = self.flag(&mut fields, "when", row)?;
        let size = Sizing { width: fields.length("width")?, height: fields.length("height")? };
        let kind = fields.take("kind")?;
        let kind = kind.as_str().unwrap_or_default();
        let body = match kind {
            "column" | "row" | "stack" => self.group(&key, kind, &mut fields, depth, row)?,
            "card" => {
                let (press, selected) = (self.press(&mut fields, row)?, self.flag(&mut fields, "selected", row)?);
                let gap = fields.gap("gap", GAP)?;
                let nodes = self.children(&key, &mut fields, depth, row)?;
                ensure!(press.is_none() || !nodes.iter().any(pressed), "a card with an action is one button: it has no other inside");
                Body::Card { nodes, gap, press, selected }
            }
            "input" | "tabs" | "segmented" | "list" | "grid" | "shelf" if row => bail!("a list's row has no {kind} of its own"),
            "list" | "grid" | "shelf" => Body::List(Arc::new(self.list(&key, kind, &mut fields, depth)?)),
            "tile" => Body::Tile(self.tile(&mut fields, row)?),
            "button" => Body::Button(self.button(&mut fields, row)?),
            "toggle" | "slider" | "steps" | "tabs" | "segmented" | "select" | "input" => {
                Body::Control(Box::new(self.control(kind, &mut fields, row)?))
            }
            _ => self.leaf(kind, &mut fields, row)?,
        };
        fields.end(kind)?;
        Ok(Node { key, when, size, body })
    }

    fn group(&mut self, key: &str, kind: &str, fields: &mut Fields, depth: usize, row: bool) -> Result<Body> {
        const ALONG: [(&str, Align); 4] =
            [("start", Align::Start), ("center", Align::Center), ("end", Align::End), ("spread", Align::Spread)];

        let wrap = kind == "row" && fields.switch("wrap")?;
        let (flow, align, stand) = match kind {
            "column" => (Flow::Column, Align::Spread, Align::Start),
            "stack" => (Flow::Stack, Align::Spread, Align::Spread),
            _ => (if wrap { Flow::Wrap } else { Flow::Row }, Align::Start, Align::Center),
        };
        let group = Group {
            flow,
            gap: fields.gap("gap", GAP)?,
            pad: fields.pads("pad")?,
            align: fields.choice("align", align, &ALONG)?,
            stand: fields.choice("stand", stand, &ALONG)?,
            scroll: fields.switch("scroll")?,
            shade: fields.switch("shade")?,
        };
        ensure!(!(row && group.scroll), "a list's row does not scroll");
        Ok(Body::Group(group, self.children(key, fields, depth, row)?))
    }

    fn children(&mut self, key: &str, fields: &mut Fields, depth: usize, row: bool) -> Result<Vec<Node>> {
        let Value::Array(children) = fields.take("children")? else { bail!("children is a list of nodes") };
        ensure!(!children.is_empty(), "children has nothing in it");
        let child = |(at, child)| self.node(Fields::new(child, "a node")?, format!("{key}.{at}"), depth + 1, row);
        children.into_iter().enumerate().map(child).collect()
    }

    fn leaf(&mut self, kind: &str, fields: &mut Fields, row: bool) -> Result<Body> {
        const ROLES: [(&str, Role); 7] = [
            ("title", Role::Title),
            ("heading", Role::Heading),
            ("body", Role::Body),
            ("hint", Role::Hint),
            ("label", Role::Label),
            ("figure", Role::Figure),
            ("code", Role::Code),
        ];
        const SIDES: [(&str, Align); 3] = [("start", Align::Start), ("center", Align::Center), ("end", Align::End)];

        Ok(match kind {
            "space" => Body::Space,
            "divider" => Body::Divider { label: self.optional(fields, "label", row)? },
            "text" => {
                let role = fields.choice("role", Role::Body, &ROLES)?;
                let lines = if matches!(role, Role::Body | Role::Hint) && !row { 6 } else { 1 };
                Body::Text {
                    text: self.needed(fields, "text", row)?,
                    role,
                    tone: fields.tone()?,
                    lines: fields.whole("lines", lines, 6)? as u8,
                    align: fields.choice("align", Align::Start, &SIDES)?,
                }
            }
            "stat" => Body::Stat {
                label: self.needed(fields, "label", row)?,
                value: self.needed(fields, "value", row)?,
                line: fields.choice("look", false, &[("stacked", false), ("line", true)])?,
                tone: fields.tone()?,
            },
            "markdown" if !row => Body::Markdown(match fields.take("text")? {
                Value::String(text) => {
                    ensure!(valid_prose(&text), "text is at most {} characters", model::panels::MAX_PROSE);
                    Prose::Said(text.into())
                }
                value => Prose::Read(whole_path(self.expressions.read(value, false)?)?),
            }),
            "picture" => Body::Picture {
                picture: self.needed(fields, "src", row)?,
                alt: self.needed(fields, "alt", row)?,
                ratio: fields.choice("ratio", None, &RATIOS)?,
                whole: fields.choice("fit", false, &[("cover", false), ("contain", true)])?,
                plain: fields.choice("look", false, &[("framed", false), ("plain", true)])?,
            },
            "icon" => Body::Icon {
                glyph: fields.glyph("name")?.context("name is missing")?,
                tone: fields.tone()?,
                alt: self.optional(fields, "alt", row)?,
            },
            "badge" => Body::Badge {
                label: self.needed(fields, "label", row)?,
                tone: fields.tone()?,
                outline: fields.choice("look", false, &[("filled", false), ("outline", true)])?,
                icon: fields.glyph("icon")?,
            },
            "progress" => Body::Progress {
                label: self.optional(fields, "label", row)?,
                value: self.number(fields, "value", row)?,
                number: fields.switch("number")?,
            },
            "empty" if !row => Body::Empty(self.empty(fields)?),
            "callout" if !row => {
                let (title, text) = (self.optional(fields, "title", false)?, self.optional(fields, "text", false)?);
                ensure!(title.is_some() || text.is_some(), "a callout has a title, a text or both");
                let tone = fields.tone()?;
                ensure!(!matches!(tone, Tone::Quiet | Tone::Good), "a callout's tone is one of normal, accent, warning, bad");
                let button = fields.optional("action").map(|action| self.inner_button(action)).transpose().context("in action")?;
                Body::Callout { tone, title, text, button }
            }
            "markdown" | "empty" | "callout" => bail!("a list's row has no {kind} of its own"),
            _ => bail!(
                "kind is one of column, row, stack, card, list, grid, shelf, text, stat, markdown, picture, icon, badge, progress, \
                 empty, callout, tile, button, toggle, slider, steps, tabs, segmented, select, input, divider, space"
            ),
        })
    }

    fn optional(&mut self, fields: &mut Fields, key: &str, row: bool) -> Result<Option<Expr>> {
        let value = fields.optional(key).map(|value| self.expressions.read(value, row));
        value.transpose().with_context(|| format!("in {key}"))
    }

    fn needed(&mut self, fields: &mut Fields, key: &str, row: bool) -> Result<Expr> {
        self.optional(fields, key, row)?.with_context(|| format!("{key} is missing"))
    }

    fn flag(&mut self, fields: &mut Fields, key: &str, row: bool) -> Result<Option<Expr>> {
        self.optional(fields, key, row)?.map(flag).transpose().with_context(|| format!("in {key}"))
    }

    fn number(&mut self, fields: &mut Fields, key: &str, row: bool) -> Result<Option<Expr>> {
        self.optional(fields, key, row)?.map(number).transpose().with_context(|| format!("in {key}"))
    }
}

/// Width over height; none fills its box.
const RATIOS: [(&str, Option<f32>); 8] = [
    ("1:1", Some(1.)),
    ("3:4", Some(0.75)),
    ("4:5", Some(0.8)),
    ("8:9", Some(8. / 9.)),
    ("2:3", Some(2. / 3.)),
    ("16:9", Some(16. / 9.)),
    ("16:10", Some(1.6)),
    ("none", None),
];

fn pressed(node: &Node) -> bool {
    match &node.body {
        Body::Button(_) | Body::Control(_) | Body::List(_) => true,
        Body::Group(_, nodes) => nodes.iter().any(pressed),
        Body::Card { nodes, press, .. } => press.is_some() || nodes.iter().any(pressed),
        Body::Tile(tile) => tile.press.is_some(),
        Body::Empty(empty) => !empty.buttons.is_empty(),
        Body::Callout { button, .. } => button.is_some(),
        _ => false,
    }
}

/// Whether words written in the view are there to be read.
fn said(expr: &Expr) -> bool {
    !matches!(expr, Expr::Literal(Scalar::Text(text)) if text.trim().is_empty())
}
