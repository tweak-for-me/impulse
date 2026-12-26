//! Stable display order, activation ancestry and the actions belonging to each row.

#[cfg(test)]
mod tests;
mod tree;

use std::{
    collections::{HashMap, HashSet},
    iter,
};

use model::{Cheat, Kind};

use super::{PINNED, Sheet};
use tree::Tree;

pub(super) struct Outline {
    depth: Vec<usize>,
    root: Vec<usize>,
    host: Vec<Option<usize>>,
    actions: Vec<Vec<usize>>,
    unsupported: Vec<bool>,
    tree: Tree,
}

impl Outline {
    pub(super) fn new(cheats: &[Cheat], at: &HashMap<&str, usize>, parents: &[Option<usize>]) -> Self {
        let host: Vec<Option<usize>> = cheats.iter().map(|cheat| at.get(cheat.shown.action.as_ref()?.0.as_str()).copied()).collect();
        let mut actions = vec![Vec::new(); cheats.len()];
        for (index, value) in host.iter().enumerate() {
            if let Some(value) = *value {
                actions[value].push(index);
            }
        }
        let (mut depth, mut root, mut unsupported) =
            (vec![0; cheats.len()], (0..cheats.len()).collect::<Vec<_>>(), vec![false; cheats.len()]);
        let mut nested = Vec::with_capacity(cheats.len());
        for (index, cheat) in cheats.iter().enumerate() {
            let required = parents[index].filter(|&parent| parent < index);
            unsupported[index] = cheat.kind == Kind::Unknown || required.is_some_and(|parent| unsupported[parent]);
            let related = cheat.shown.related.as_deref().and_then(|id| at.get(id).copied());
            let parent = required.or_else(|| related.filter(|&parent| parent < index && !unsupported[parent]));
            if let Some(parent) = parent {
                (depth[index], root[index]) = (depth[parent] + 1, root[parent]);
            }
            nested.push(parent);
        }
        let tree = Tree::new(cheats, &nested, &host);
        Self { depth, root, host, actions, unsupported, tree }
    }

    pub(super) fn unsupported(&self, index: usize) -> bool {
        self.unsupported[index]
    }

    /// The row `index` is drawn on: an action's is its value's.
    pub(super) fn host(&self, index: usize) -> usize {
        self.host[index].unwrap_or(index)
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Listing {
    pub lines: Vec<Line>,
    /// Primary records before hiding, folding or filtering.
    pub total: usize,
    pub hidden: usize,
    /// Showing hidden categories would reveal at least one matching row.
    pub hidden_match: bool,
    pub shown: usize,
    pub pinned: usize,
    pub active: usize,
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Section { id: String, first: usize, rows: usize, live: usize, folded: bool },
    Group { id: String, name: String, level: usize, rows: usize, live: usize, folded: bool },
    Row { index: usize, level: usize, depth: usize, number: usize },
}

impl Line {
    /// The cheat of a row.
    pub fn row(&self) -> Option<usize> {
        match self {
            Self::Row { index, .. } => Some(*index),
            Self::Section { .. } | Self::Group { .. } => None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum PanelLine {
    Section { id: String, first: usize },
    Group { id: String, name: String, level: usize },
    Unsupported { id: String, level: usize, rows: Vec<usize> },
    Row { index: usize, level: usize },
}

impl Sheet {
    pub fn actions(&self, index: usize) -> impl Iterator<Item = usize> + '_ {
        self.outline.actions[index].iter().copied()
    }

    /// The cheat of a row and the actions on it.
    pub fn on_row(&self, row: usize) -> impl Iterator<Item = usize> + '_ {
        iter::once(row).chain(self.actions(row))
    }

    /// The cheats on the `rows` and what needs them on.
    pub(super) fn with_dependents(&self, rows: &[usize]) -> impl Iterator<Item = usize> + '_ {
        let on_rows: HashSet<usize> = rows.iter().flat_map(|&row| self.on_row(row)).collect();
        (0..self.cheats.len()).filter(move |&at| self.with_parents(at).any(|at| on_rows.contains(&at)))
    }

    /// `index` and what it needs on, up to the top: as many steps as cheats, for a source may name parents in a ring.
    pub(super) fn with_parents(&self, index: usize) -> impl Iterator<Item = usize> + '_ {
        iter::successors(Some(index), |&at| self.parent(at)).take(self.cheats.len())
    }

    pub fn depth(&self, index: usize) -> usize {
        self.outline.depth[index]
    }

    pub fn primary(&self, index: usize) -> bool {
        self.outline.host[index].is_none()
    }

    /// Includes dependents whose parent can never be activated.
    pub fn unsupported(&self, index: usize) -> bool {
        self.outline.unsupported(index)
    }

    pub fn pinnable(&self, index: usize) -> bool {
        self.primary(index) && !self.unsupported(index)
    }

    pub fn panel_pinnable(&self, index: usize) -> bool {
        self.depth(index) == 0 && self.pinnable(index)
    }

    pub fn lit(&self, index: usize) -> bool {
        self.on_row(index).any(|at| self.is_live(at))
    }

    pub(super) fn default_folds(&self) -> HashSet<String> {
        self.outline.tree.defaults()
    }

    /// The panel folds locally and moves whole pinned families together. It groups unsupported records last.
    pub fn whole(&self) -> Vec<PanelLine> {
        let roots = &self.outline.root;
        let mut slots = HashMap::new();
        let mut buckets: Vec<(&str, Vec<usize>)> = vec![(PINNED, Vec::new())];
        for index in self.outline.tree.rows() {
            let root = roots[index];
            if self.pinned.contains(&root) {
                buckets[0].1.push(index);
                continue;
            }
            let cheat = &self.cheats[root];
            let id = cheat.shown.groups.first().map_or(cheat.category.as_str(), |(id, _)| id);
            let at = *slots.entry(id).or_insert_with(|| {
                buckets.push((id, Vec::new()));
                buckets.len() - 1
            });
            buckets[at].1.push(index);
        }
        let mut lines = Vec::new();
        for (id, rows) in buckets {
            let Some(&first) = rows.first() else { continue };
            lines.push(PanelLine::Section { id: id.into(), first: roots[first] });
            let mut open = vec![(id, Vec::new())];
            for index in rows {
                let groups = &self.cheats[roots[index]].shown.groups;
                let path = if id == PINNED { &[] } else { groups.get(1..).unwrap_or_default() };
                let kept = open[1..].iter().zip(path).take_while(|((prev, _), (id, _))| prev == id).count();
                close(&mut open, kept + 1, &mut lines);
                for (level, (id, name)) in path.iter().enumerate().skip(kept) {
                    open.push((id, Vec::new()));
                    lines.push(PanelLine::Group { id: id.clone(), name: name.clone(), level: level + 1 });
                }
                if self.unsupported(index) {
                    open[path.len()].1.push(index);
                } else {
                    lines.push(PanelLine::Row { index, level: path.len() });
                }
            }
            close(&mut open, 0, &mut lines);
        }
        lines
    }
}

fn close(open: &mut Vec<(&str, Vec<usize>)>, keep: usize, lines: &mut Vec<PanelLine>) {
    while open.len() > keep {
        let (id, rows) = open.pop().unwrap();
        if !rows.is_empty() {
            lines.push(PanelLine::Unsupported { id: format!("{id}/unsupported"), level: open.len(), rows });
        }
    }
}
