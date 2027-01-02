use std::{
    cell::OnceCell,
    collections::{HashMap, HashSet},
};

use client::library::tables::{Row, Section};
use model::Ref;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(super) enum Id {
    Heading(Section),
    Local(Ref),
    Plugin(Ref),
}

impl Id {
    pub fn of(row: &Row) -> Self {
        match row {
            Row::Heading(group) => Self::Heading(group.id.clone()),
            Row::Table(table) => Self::Local(table.id.clone()),
            Row::Plugin(entry) => Self::Plugin(entry.id.clone()),
        }
    }
    pub fn table(&self) -> Option<&Ref> {
        match self {
            Self::Local(id) | Self::Plugin(id) => Some(id),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Selection {
    ids: Vec<Id>,
    positions: HashMap<Id, usize>,
    headings: Vec<usize>,
    first: usize,
    all_selected: OnceCell<bool>,
    count: OnceCell<gpui_kit::SharedString>,
    pub caption: OnceCell<gpui_kit::SharedString>,
    pub focus: Option<Id>,
    anchor: Option<Id>,
    pub picked: Vec<Id>,
    selected: HashSet<Id>,
}

impl Selection {
    fn changed(&mut self) {
        self.all_selected.take();
        self.count.take();
        self.caption.take();
    }

    pub fn replace(&mut self, ids: Vec<Id>, valid: impl Fn(&Id) -> bool) {
        let previous = self.position();
        self.changed();
        self.headings.clear();
        self.positions.clear();
        let mut heading = 0;
        for (at, id) in ids.iter().enumerate() {
            if matches!(id, Id::Heading(_)) {
                heading = at;
            }
            self.headings.push(heading);
            self.positions.insert(id.clone(), at);
        }
        self.first = ids.iter().position(|id| id.table().is_some()).unwrap_or(0);
        self.ids = ids;
        self.picked.retain(&valid);
        self.selected.retain(|id| valid(id));
        if self.focus.as_ref().is_none_or(|id| !valid(id)) {
            self.focus = previous.and_then(|at| self.ids.get(at.min(self.ids.len().saturating_sub(1)))).or_else(|| self.first()).cloned();
        }
        if self.anchor.as_ref().is_some_and(|id| !valid(id)) {
            self.anchor = None;
        }
    }
    pub fn first(&self) -> Option<&Id> {
        self.ids.get(self.first)
    }
    pub fn position(&self) -> Option<usize> {
        self.positions.get(self.focus.as_ref()?).copied()
    }
    pub fn active(&self) -> Option<&Id> {
        self.position().map(|at| &self.ids[at]).or_else(|| self.first())
    }
    pub fn section(&self, at: usize) -> Option<&Section> {
        match &self.ids[self.headings[at]] {
            Id::Heading(group) => Some(group),
            _ => None,
        }
    }
    pub fn heading(&self, group: &Section) -> Option<usize> {
        self.positions.get(&Id::Heading(group.clone())).copied()
    }
    pub fn all_selected(&self, local: &[Ref], plugins: &[Ref]) -> bool {
        *self.all_selected.get_or_init(|| {
            self.picked.len() == local.len() + plugins.len()
                && local.iter().all(|id| self.selected(&Id::Local(id.clone())))
                && plugins.iter().all(|id| self.selected(&Id::Plugin(id.clone())))
        })
    }
    pub fn count(&self) -> gpui_kit::SharedString {
        self.count.get_or_init(|| self.picked.len().to_string().into()).clone()
    }
    pub fn selected(&self, id: &Id) -> bool {
        self.selected.contains(id)
    }
    pub fn clear(&mut self) {
        self.changed();
        self.picked.clear();
        self.selected.clear();
        self.anchor = None;
    }
    pub fn all(&mut self, ids: impl Iterator<Item = Id>) {
        self.clear();
        self.picked.extend(ids);
        self.selected.extend(self.picked.iter().cloned());
    }
    pub fn select(&mut self, id: Id, range: bool) {
        self.changed();
        let start = self.anchor.as_ref().or(self.focus.as_ref()).and_then(|id| self.positions.get(id)).copied();
        if range && let (Some(start), Some(&end)) = (start, self.positions.get(&id)) {
            self.clear();
            self.anchor = Some(self.ids[start].clone());
            for i in 0..=start.abs_diff(end) {
                let id = &self.ids[if start > end { start - i } else { start + i }];
                if id.table().is_some() {
                    self.picked.push(id.clone());
                    self.selected.insert(id.clone());
                }
            }
        } else if id.table().is_some() {
            self.anchor = Some(id.clone());
            if self.selected.remove(&id) {
                self.picked.retain(|p| p != &id);
            } else {
                self.selected.insert(id.clone());
                self.picked.push(id.clone());
            }
        }
        self.focus = Some(id);
    }
    pub fn navigate(&mut self, key: &str, shift: bool) -> bool {
        if self.ids.is_empty() {
            return false;
        }
        let at = self.position().unwrap_or(0);
        let last = self.ids.len() - 1;
        let next = match key {
            "down" => (at + 1).min(last),
            "up" => at.saturating_sub(1),
            "home" => 0,
            "end" => last,
            "pagedown" => (at + 10).min(last),
            "pageup" => at.saturating_sub(10),
            _ => return false,
        };
        if shift {
            self.select(self.ids[next].clone(), true);
        } else {
            self.focus = Some(self.ids[next].clone());
            self.anchor = self.focus.clone();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn table(n: usize) -> Id {
        Id::Local(Ref::parse(&format!("test:{n}")).unwrap())
    }
    fn group() -> Id {
        Id::Heading(Section::Named)
    }
    #[test]
    fn shift_walks_both_directions_across_groups_and_keeps_the_first_pick() {
        let mut s = Selection::default();
        s.replace(vec![table(1), group(), table(2), table(3)], |_| true);
        s.navigate("end", false);
        s.navigate("home", true);
        assert_eq!(s.picked, [table(3), table(2), table(1)]);
        s.navigate("down", true);
        assert_eq!(s.picked, [table(3), table(2)]);
        assert_eq!(s.focus, Some(group()));
    }
    #[test]
    fn sorting_filtering_and_folding_do_not_retarget_or_forget_hidden_picks() {
        let mut s = Selection::default();
        s.replace(vec![table(1), table(2)], |_| true);
        s.select(table(2), false);
        s.select(table(1), false);
        s.replace(vec![group()], |_| true);
        assert_eq!(s.position(), None);
        s.replace(vec![table(2), table(1)], |_| true);
        assert_eq!(s.position(), Some(1));
        assert_eq!(s.picked, [table(2), table(1)]);
        s.replace(vec![table(1)], |id| id != &table(2));
        assert_eq!(s.picked, [table(1)]);
    }

    #[test]
    fn enter_uses_a_visible_candidate_while_the_hidden_focus_can_still_return() {
        let mut s = Selection::default();
        s.replace(vec![group(), table(1), table(2)], |_| true);
        assert!(s.navigate("down", false));
        s.replace(vec![group(), table(1)], |_| true);
        assert_eq!(s.active(), Some(&table(1)));
        assert_eq!(s.focus, Some(table(2)));
        s.replace(vec![], |_| true);
        assert!(s.active().is_none());
        assert!(!s.navigate("up", false));
        s.replace(vec![group(), table(2), table(1)], |_| true);
        assert_eq!(s.active(), Some(&table(2)));
    }

    #[test]
    fn folding_uses_the_right_heading_after_promotion_and_reordering() {
        let mut s = Selection::default();
        let ordinary = Id::Heading(Section::Group(None));
        s.replace(vec![group(), table(1), table(2), table(3), table(4), ordinary.clone(), table(5)], |_| true);
        assert_eq!(s.section(4), Some(&Section::Named));
        s.navigate("end", false);
        let section = s.section(s.position().unwrap()).unwrap().clone();
        assert_eq!(section, Section::Group(None));
        assert_eq!(s.heading(&section), Some(5));
        s.focus = Some(ordinary.clone());
        s.replace(vec![ordinary, group(), table(1)], |_| true);
        assert_eq!(s.position(), Some(0));
        assert_eq!(s.section(0), Some(&section));
        assert_eq!(s.heading(&section), Some(0));
    }

    #[test]
    fn the_header_checks_identity_not_the_count_and_includes_folded_pack_choices() {
        let mut s = Selection::default();
        let plugin = Ref::parse("pack:three").unwrap();
        let local = Ref::parse("test:1").unwrap();
        let (locals, plugins) = (std::slice::from_ref(&local), std::slice::from_ref(&plugin));
        s.replace(vec![group(), table(1), table(2)], |_| true);
        s.select(table(1), false);
        s.select(table(2), false);
        s.replace(vec![group(), table(1)], |_| true);
        assert!(!s.all_selected(locals, plugins));
        s.all([table(1), Id::Plugin(plugin.clone())].into_iter());
        assert!(s.all_selected(locals, plugins));
        s.select(table(1), false);
        assert!(!s.all_selected(locals, plugins));
        assert_eq!(s.picked, [Id::Plugin(plugin)]);
        s.clear();
        assert_eq!(s.active(), Some(&table(1)));
        assert!(s.picked.is_empty());
    }
}
