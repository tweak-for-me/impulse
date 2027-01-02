//! A list names the rows it reads, which of them it keeps and in what order; one template draws each.

use std::{cmp::Ordering, collections::HashSet, sync::Arc};

use serde_json::Value;

use super::{Empty, Expr, Node, Path, Scalar, Scope, Snapshot, expr::MAX_SAFE_INTEGER};

pub const MAX_ROWS: usize = 50_000;

#[derive(Debug)]
pub struct List {
    pub items: Path,
    pub row_id: Path,
    /// What a press of a row tells, with the row's id.
    pub action: Option<Arc<str>>,
    /// Which rows show; all without it.
    pub keep: Option<Expr>,
    pub sort: Option<Sort>,
    pub limit: usize,
    pub lay: Lay,
    pub gap: f32,
    /// In one frame, as a panel's rows.
    pub framed: bool,
    pub template: Node,
    /// The first tile takes two columns, with these words beside it.
    pub lead: Option<Lead>,
    /// In place of no rows.
    pub empty: Option<Empty>,
}

/// Each is of the first row.
#[derive(Debug)]
pub struct Lead {
    /// Without it the first tile is as the others.
    pub when: Option<Expr>,
    pub label: Option<Expr>,
    pub text: Option<Expr>,
}

impl Lead {
    pub(super) fn said(&self) -> impl Iterator<Item = &Expr> {
        [&self.when, &self.label, &self.text].into_iter().flatten()
    }
}

#[derive(Debug, PartialEq)]
pub struct Sort {
    pub by: Path,
    pub down: bool,
}

/// How rows lie; a tile's height is its own, anything else says it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lay {
    Rows {
        height: f32,
    },
    /// As many to a line as fit, each `least` wide or wider.
    Grid {
        least: f32,
        height: Option<f32>,
    },
    Shelf {
        width: f32,
        height: Option<f32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RowId {
    Text(Arc<str>),
    Number(u64),
}

impl From<&RowId> for Value {
    fn from(id: &RowId) -> Self {
        match id {
            RowId::Text(id) => Self::from(&**id),
            RowId::Number(id) => Self::from(*id),
        }
    }
}

/// A list's rows as last read, refused ones (none) included.
#[derive(Clone, Debug)]
pub struct Rows {
    pub list: Arc<List>,
    pub ids: Arc<[RowId]>,
    /// Each row's place in the items.
    at: Arc<[u32]>,
    /// The panel's when a cell of theirs last could change.
    pub revision: usize,
}

impl Rows {
    /// `last`: the rows before and the topics they were read from. Only another collection, or another choice from it, is
    /// walked again.
    pub fn read(list: &Arc<List>, scope: Scope<'_>, revision: usize, last: Option<(&Self, &Snapshot)>) -> Self {
        let topics = scope.topics;
        let chosen = |list: &List, old| list.items.changed(old, topics) || list.keep.iter().any(|keep| keep.changed(old, topics));
        let last = last.filter(|(rows, old)| list.chooses_as(&rows.list) && !chosen(list, old));
        let (ids, at) = last.map_or_else(
            || {
                let (ids, at): (Vec<_>, Vec<_>) = list.pick(scope).unwrap_or_default().into_iter().unzip();
                (ids.into(), at.into())
            },
            |(rows, _)| (rows.ids.clone(), rows.at.clone()),
        );
        let same = last.filter(|(rows, old)| Arc::ptr_eq(list, &rows.list) && !list.draws_anew(old, topics));
        Self { list: list.clone(), ids, at, revision: same.map_or(revision, |(rows, _)| rows.revision) }
    }

    pub fn row<'a>(&self, topics: &'a Snapshot, index: usize) -> Option<&'a Value> {
        self.list.items.get(Scope::new(topics))?.get(*self.at.get(index)? as usize)
    }

    pub fn scope<'a>(&self, topics: &'a Snapshot, index: usize) -> Scope<'a> {
        let scope = Scope::new(topics);
        self.row(topics, index).map_or(scope, |row| scope.of(row))
    }
}

impl List {
    fn draws_anew(&self, old: &Snapshot, new: &Snapshot) -> bool {
        let lead = || self.lead.iter().flat_map(Lead::said).any(|words| words.changed(old, new));
        self.template.any(&|path| path.changed(old, new)) || lead()
    }

    fn chooses_as(&self, other: &Self) -> bool {
        (&self.items, &self.row_id, &self.keep, &self.sort, self.limit)
            == (&other.items, &other.row_id, &other.keep, &other.sort, other.limit)
    }

    /// An ambiguous or incomplete projection offers no actions, not a prefix with different identities.
    pub(super) fn pick(&self, scope: Scope<'_>) -> Option<Vec<(RowId, u32)>> {
        let items = self.items.get(scope)?.as_array()?;
        if items.len() > MAX_ROWS {
            return None;
        }
        let mut seen = HashSet::with_capacity(items.len());
        let mut kept = Vec::new();
        for (at, row) in items.iter().enumerate() {
            let scope = scope.of(row);
            let id = match self.row_id.get(scope)? {
                Value::String(s) if !s.is_empty() && s.len() <= 256 && !s.contains(char::is_control) => RowId::Text(s.as_str().into()),
                value => RowId::Number(value.as_u64().filter(|n| *n <= MAX_SAFE_INTEGER)?),
            };
            if !seen.insert(id.clone()) {
                return None;
            }
            if self.keep.as_ref().is_none_or(|keep| keep.read(scope).is_true()) {
                kept.push((id, at as u32));
            }
        }
        if let Some(sort) = &self.sort {
            let mut keyed: Vec<_> = kept.into_iter().map(|row| (sort.key(scope.of(&items[row.1 as usize])), row)).collect();
            keyed.sort_by(|(a, _), (b, _)| sort.order(a, b));
            kept = keyed.into_iter().map(|(_, row)| row).collect();
        }
        kept.truncate(self.limit);
        Some(kept)
    }
}

impl Sort {
    fn key(&self, scope: Scope<'_>) -> Scalar {
        match self.by.scalar(scope) {
            Scalar::Text(text) => Scalar::Text(text.to_lowercase().into()),
            key => key,
        }
    }

    /// A total order over whatever the rows hold; one without the value is last whichever way the rest goes.
    fn order(&self, a: &Scalar, b: &Scalar) -> Ordering {
        let rank = |key: &Scalar| match key {
            Scalar::Bool(_) => 0,
            Scalar::Number(_) => 1,
            Scalar::Text(_) => 2,
            Scalar::Missing => 3,
        };
        let order = match (a, b) {
            (Scalar::Bool(a), Scalar::Bool(b)) => a.cmp(b),
            (Scalar::Number(a), Scalar::Number(b)) => a.total_cmp(b),
            (Scalar::Text(a), Scalar::Text(b)) => a.cmp(b),
            _ => rank(a).cmp(&rank(b)),
        };
        let last = *a == Scalar::Missing || *b == Scalar::Missing;
        if self.down && !last { order.reverse() } else { order }
    }
}
