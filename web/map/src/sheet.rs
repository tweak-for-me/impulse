use std::{collections::HashSet, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Toggle,
    Press,
    Number,
    Slider,
    Choice,
    Readout,
}

pub struct Item {
    pub kind: Kind,
    pub name: Arc<str>,
    search: String,
}

pub fn fixture(count: usize) -> Vec<Item> {
    use Kind::*;
    let sample = [
        (Toggle, "Aurora shield"),
        (Press, "Nova pulse"),
        (Number, "Helix fuel"),
        (Slider, "Orion speed"),
        (Choice, "Vega route"),
        (Readout, "Atlas signal"),
    ];
    (0..count)
        .map(|id| {
            let (kind, label) = sample[id % sample.len()];
            let name = format!("{label} · {:04}", id + 1);
            Item { kind, search: name.to_ascii_lowercase(), name: name.into() }
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Line {
    Section(usize),
    Group(usize),
    Item(usize),
}

pub struct Outline {
    pub lines: Rc<[Line]>,
    pub tabs: Rc<[usize]>,
    pub matches: usize,
}

impl Outline {
    pub fn new(items: &[Item], query: &str, folded: &HashSet<Line>) -> Self {
        const SECTION: usize = 100;
        const GROUP: usize = 20;
        let query = query.trim().to_ascii_lowercase();
        let mut lines = Vec::new();
        let mut tabs = Vec::new();
        let mut matches = 0;
        let mut section = None;
        let mut group = None;
        for (id, item) in items.iter().enumerate() {
            if !item.search.contains(&query) {
                continue;
            }
            matches += 1;
            let parent = Line::Section(id / SECTION);
            if section != Some(parent) {
                section = Some(parent);
                tabs.push(lines.len());
                lines.push(parent);
            }
            if folded.contains(&parent) {
                continue;
            }
            let child = Line::Group(id / GROUP);
            if group != Some(child) {
                group = Some(child);
                tabs.push(lines.len());
                lines.push(child);
            }
            if !folded.contains(&child) {
                if item.kind != Kind::Readout {
                    tabs.push(lines.len());
                }
                lines.push(Line::Item(id));
            }
        }
        Self { lines: lines.into(), tabs: tabs.into(), matches }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Line::{Group, Item, Section};

    #[test]
    fn search_keeps_the_item_identity_and_only_its_ancestors() {
        let data = fixture(2000);
        assert!(data[1999].name.ends_with("2000"));
        let result = Outline::new(&data, " 2000 ", &HashSet::new());
        assert_eq!(&*result.lines, &[Section(19), Group(99), Item(1999)]);
        assert_eq!(&*result.tabs, &[0, 1, 2]);
        assert_eq!(result.matches, 1);
        assert!(Outline::new(&data, "absent", &HashSet::new()).lines.is_empty());
    }

    #[test]
    fn both_folds_preserve_totals_and_readouts_have_no_tab_stop() {
        let result = Outline::new(&fixture(2000), "ATLAS", &HashSet::from([Section(0), Group(5)]));
        assert_eq!(result.matches, 333);
        assert_eq!(&result.lines[..5], &[Section(0), Section(1), Group(5), Group(6), Item(125)]);
        assert_eq!(result.tabs.len(), 20 + 95);
        assert!(result.tabs.iter().all(|&i| !matches!(result.lines[i], Item(_))));
    }
}
