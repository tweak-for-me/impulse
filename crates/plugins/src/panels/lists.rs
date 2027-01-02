//! Lists and the tiles of a grid: one template for thousands of rows.

use anyhow::{Context, Result, ensure};
use model::panels::{Body, Lay, Lead, List, MAX_ROWS, Node, Note, Sort, Tile};
use serde_json::Value;

use super::{
    MAX_IN_ROW, Parser, RATIOS,
    expr::{field, whole_path},
    fields::{Fields, GAP},
};

pub(super) const MAX_LISTS: usize = 8;
const MAX_NOTES: usize = 6;
/// Of a tile, px.
const SIDE: (f64, f64) = (16., 1024.);

impl Parser {
    pub(super) fn list(&mut self, key: &str, kind: &str, fields: &mut Fields, depth: usize) -> Result<List> {
        self.lists += 1;
        ensure!(self.lists <= MAX_LISTS, "a view has at most {MAX_LISTS} lists");
        let lay = lay(kind, fields)?;
        let before = self.keys.len();
        let named_by = if kind == "list" { "row" } else { "tile" };
        let template = Fields::new(fields.take(named_by)?, "a node")?;
        let template = self.node(template, format!("{key}.{named_by}"), depth + 1, true)?;
        ensure!(self.keys.len() - before <= MAX_IN_ROW, "a list's row has at most {MAX_IN_ROW} nodes");
        ensure!(named(&template), "a list's row needs a text or a picture");
        let tall =
            matches!(template.body, Body::Tile(_)) || !matches!(lay, Lay::Grid { height: None, .. } | Lay::Shelf { height: None, .. });
        ensure!(tall, "height is missing: only a tile has its own");
        let lead = fields.optional("lead").map(|lead| self.lead(lead)).transpose().context("in lead")?.flatten();
        ensure!(lead.is_none() || kind == "grid" && matches!(template.body, Body::Tile(_)), "only a grid of tiles has a lead");
        let sort = fields.optional("sort").map(sort).transpose().context("in sort")?;
        let empty = match fields.optional("empty") {
            None => None,
            Some(text @ Value::String(_)) => Some(self.empty(&mut Fields::titled(text))?),
            Some(value) => {
                let mut fields = Fields::new(value, "empty")?;
                let empty = self.empty(&mut fields).context("in empty")?;
                fields.end("empty")?;
                Some(empty)
            }
        };
        let action = fields.identifier("action")?;
        ensure!(
            action.is_none() || !matches!(&template.body, Body::Tile(Tile { press: Some(_), .. }) | Body::Card { press: Some(_), .. }),
            "the action is the list's or its tile's, not both"
        );
        Ok(List {
            items: whole_path(self.needed(fields, "items", false)?)?,
            row_id: field(fields.take("id")?)?,
            action,
            keep: self.flag(fields, "filter", true)?,
            sort,
            limit: fields.whole("limit", MAX_ROWS as u64, MAX_ROWS as u64)? as usize,
            gap: fields.gap("gap", if matches!(lay, Lay::Rows { .. }) { 0. } else { 2. * GAP })?,
            framed: kind == "list" && fields.choice("look", false, &[("plain", false), ("framed", true)])?,
            lay,
            template,
            lead,
            empty,
        })
    }

    fn lead(&mut self, value: Value) -> Result<Option<Lead>> {
        if let Value::Bool(on) = value {
            return Ok(on.then_some(Lead { when: None, label: None, text: None }));
        }
        let mut fields = Fields::new(value, "lead")?;
        let when = self.flag(&mut fields, "when", true)?;
        let lead = Lead { when, label: self.optional(&mut fields, "label", true)?, text: self.optional(&mut fields, "text", true)? };
        fields.end("lead")?;
        Ok(Some(lead))
    }

    pub(super) fn tile(&mut self, fields: &mut Fields, row: bool) -> Result<Tile> {
        Ok(Tile {
            picture: self.optional(fields, "picture", row)?,
            ratio: fields.choice("ratio", Some(0.75), &RATIOS[..RATIOS.len() - 1])?.context("ratio is missing")?,
            title: self.needed(fields, "title", row)?,
            notes: self.notes(fields, "note", row)?,
            corners: self.notes(fields, "corner", row)?,
            press: self.press(fields, row)?,
            selected: self.flag(fields, "selected", row)?,
        })
    }

    /// One, or several told apart by `when`: the first that holds shows.
    fn notes(&mut self, fields: &mut Fields, key: &str, row: bool) -> Result<Vec<Note>> {
        let notes = match fields.optional(key) {
            None => vec![],
            Some(Value::Array(notes)) => notes,
            Some(note) => vec![note],
        };
        ensure!(notes.len() <= MAX_NOTES, "{key} is at most {MAX_NOTES}");
        let mut read = |note| {
            let mut fields = Fields::new(note, "a note")?;
            let note = Note {
                when: self.flag(&mut fields, "when", row)?,
                icon: fields.glyph("icon")?,
                text: self.optional(&mut fields, "text", row)?,
                tone: fields.tone()?,
            };
            ensure!(note.icon.is_some() || note.text.is_some() && key != "corner", "a note has a text, a corner has an icon");
            fields.end("a note")?;
            Ok(note)
        };
        notes.into_iter().map(&mut read).collect::<Result<_>>().with_context(|| format!("in {key}"))
    }
}

fn lay(kind: &str, fields: &mut Fields) -> Result<Lay> {
    Ok(match kind {
        "list" => Lay::Rows { height: fields.choice("rows", 40., &[("small", 32.), ("normal", 40.), ("large", 56.)])? },
        "shelf" => Lay::Shelf {
            width: fields.px("least", SIDE.0, SIDE.1)?.context("least, a tile's width, is missing")?,
            height: fields.px("tall", SIDE.0, SIDE.1)?,
        },
        _ => Lay::Grid {
            least: fields.px("least", SIDE.0, SIDE.1)?.context("least, the least width of a tile, is missing")?,
            height: fields.px("tall", SIDE.0, SIDE.1)?,
        },
    })
}

fn sort(value: Value) -> Result<Sort> {
    if !value.is_object() {
        return Ok(Sort { by: field(value)?, down: false });
    }
    let mut fields = Fields::new(value, "sort")?;
    let sort = Sort { by: field(fields.take("by")?)?, down: fields.switch("down")? };
    fields.end("sort")?;
    Ok(sort)
}

/// Whether a row has words to be called by, if only under some `when`: rows of several looks each name themselves.
fn named(node: &Node) -> bool {
    match &node.body {
        Body::Text { .. } | Body::Picture { .. } | Body::Tile(_) | Body::Stat { .. } => true,
        Body::Control(control) => control.label.is_some(),
        Body::Group(_, nodes) | Body::Card { nodes, .. } => nodes.iter().any(named),
        _ => false,
    }
}
