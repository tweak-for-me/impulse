//! Where a record shows: the groups and the hook above it, its block among its siblings, the notes under it.

use std::collections::HashMap;

use model::{Args, Cheat, Kind, Shown, Text};

use super::{clean, name};
use crate::{
    engine::Record,
    texts::{UNGROUPED, text},
};

/// The most characters of a cheat's notes: they are a table's own text.
pub(super) const NOTES: usize = 512;

/// Each record's children, in table order.
pub(super) type Kids<'a> = HashMap<Option<i64>, Vec<&'a Record>>;

/// The subgroup `(id, label)` of each record that sits in a divided block.
pub(super) type Blocks = HashMap<i64, (String, String)>;

/// Where a record shows.
pub(super) struct Place {
    /// The innermost plain group's id, with the groups' names outer first.
    category: Option<(i64, String)>,
    /// The nearest hook above: its activation comes first.
    pub(super) parent: Option<i64>,
    /// Authored groups only, outer first.
    groups: Vec<(String, String)>,
}

impl Place {
    pub(super) fn cheat(&self, id: String, name: String, kind: Kind) -> Cheat {
        Cheat {
            key: None,
            id,
            name,
            category: self.category.as_ref().map_or_else(String::new, |(id, _)| id.to_string()),
            category_name: Some(self.category.as_ref().map_or_else(|| text(UNGROUPED), |(_, name)| Text::Plain(name.clone()))),
            kind,
            args: Args::default(),
            hotkeys: Vec::new(),
            instructions: None,
            description: None,
            parent: self.parent.map(|id| id.to_string()),
            shown: Shown { groups: self.groups.clone(), ..Shown::default() },
        }
    }
}

/// `None` when a record above hides it for good.
pub(super) fn place(record: &Record, by_id: &HashMap<i64, &Record>) -> Option<Place> {
    let (mut groups, mut inner, mut parent) = (Vec::new(), None, None);
    let mut above = record.parent;
    // A chain longer than the table is a loop in a damaged copy.
    for _ in 0..by_id.len() {
        let Some(&up) = above.and_then(|id| by_id.get(&id)) else { break };
        if up.hides {
            return None;
        }
        if up.hook && switcher(up, by_id).is_none() {
            parent.get_or_insert(up.id);
        } else if up.group {
            inner.get_or_insert(up.id);
            groups.push((up.id.to_string(), name(up)));
        }
        above = up.parent;
    }
    groups.reverse();
    let category = inner.map(|id| (id, groups.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>().join(" / ")));
    Some(Place { category, parent, groups })
}

pub(super) fn kids<'a>(records: &[&'a Record]) -> Kids<'a> {
    let mut kids = Kids::new();
    for &record in records {
        kids.entry(record.parent).or_default().push(record);
    }
    kids
}

/// A plain group with no record in it, drawn as words (a note) or none (a divider line such as `-----`).
fn leaf(record: &Record, kids: &Kids) -> Option<Option<String>> {
    let plain = record.group && !record.hook && !kids.contains_key(&Some(record.id));
    plain.then(|| Some(clean(&record.name)).filter(|text| text.chars().any(char::is_alphanumeric)))
}

/// The notes under `record`, as one line.
pub(super) fn notes(record: &Record, kids: &Kids) -> Option<String> {
    if record.hides {
        return None;
    }
    let notes: Vec<String> = kids.get(&Some(record.id))?.iter().filter_map(|&kid| leaf(kid, kids)?).collect();
    Some(notes.join(" | ").chars().take(NOTES).collect()).filter(|line: &String| !line.is_empty())
}

/// Records repeated between divider lines are slots: each nonempty block, numbered from 01, is a subgroup of its
/// parent, named by the divider that opens it. Only a parent with two or more such blocks has them.
pub(super) fn blocks(kids: &Kids) -> Blocks {
    let mut blocks = Blocks::new();
    for siblings in kids.values() {
        let mut found: Vec<(i64, Vec<i64>)> = Vec::new();
        for &record in siblings {
            match (leaf(record, kids), found.last_mut()) {
                (Some(None), _) => found.push((record.id, Vec::new())),
                (None, Some((_, members))) => members.push(record.id),
                _ => {}
            }
        }
        found.retain(|(_, members)| !members.is_empty());
        if found.len() < 2 {
            continue;
        }
        for (number, (divider, members)) in found.iter().enumerate() {
            let block = (format!("{divider}/block"), format!("{:02}", number + 1));
            blocks.extend(members.iter().map(|&id| (id, block.clone())));
        }
    }
    blocks
}

/// The parent CE switches it on along with: its activation is that parent's.
pub(super) fn switcher<'a>(record: &Record, by_id: &HashMap<i64, &'a Record>) -> Option<&'a Record> {
    record.parent.and_then(|id| by_id.get(&id).copied()).filter(|parent| parent.switches)
}
