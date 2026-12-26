//! What a pack changes of the map, as DETAILS lists it: what it adds, hides and stands in for, and its files.

use std::rc::Rc;

use model::Map;

use crate::map::state::{Link, Pack};

pub struct Changes {
    /// Its own categories: each one's name, groups and pins.
    pub categories: Vec<(String, usize, usize)>,
    /// What it adds to the map's categories: its groups there, then the map's groups it puts pins in.
    pub added: Vec<Added>,
    /// The map's pins, by index: those it hides, and those its copies stand in for.
    pub hidden: Vec<usize>,
    pub moved: Vec<usize>,
    pub icons: usize,
    pub media: usize,
}

pub struct Added {
    pub category: String,
    pub group: String,
    pub pins: usize,
    /// The pack's own group.
    pub new: bool,
}

impl Pack {
    pub fn changes(&self, map: &Map) -> Changes {
        let layer = &self.layer;
        let own = |id: &Rc<str>| Link::Own(id.to_string());
        let pins_in = |group: &Link| layer.pins.iter().filter(|pin| pin.group.as_ref() == Some(group)).count();
        let categories = (layer.categories.iter())
            .map(|category| {
                let groups: Vec<Link> =
                    layer.groups.iter().filter(|group| group.category == own(&category.id)).map(|group| own(&group.id)).collect();
                (category.name.clone(), groups.len(), groups.iter().map(pins_in).sum())
            })
            .collect();
        let mut added: Vec<Added> = (layer.groups.iter())
            .filter_map(|group| {
                let Link::Map(category) = &group.category else { return None };
                let category = map.categories.iter().find(|each| each.id == *category)?.name.clone();
                Some(Added { category, group: group.name.clone(), pins: pins_in(&own(&group.id)), new: true })
            })
            .collect();
        for category in &map.categories {
            for group in &category.groups {
                let pins = pins_in(&Link::Map(group.id.clone()));
                if pins > 0 {
                    added.push(Added { category: category.name.clone(), group: group.name.clone(), pins, new: false });
                }
            }
        }
        let index = |id: &str| map.pins.iter().position(|pin| pin.id == id);
        let mut moved: Vec<usize> = Vec::new();
        for at in layer.pins.iter().filter_map(|pin| index(pin.stands_for()?)) {
            if !moved.contains(&at) {
                moved.push(at);
            }
        }
        let hidden = (0..map.pins.len()).filter(|at| self.hidden.contains(&map.pins[*at].id) && !moved.contains(at)).collect();
        let media = self.media().iter().filter(|(_, icon)| !icon).count();
        Changes { categories, added, hidden, moved, icons: layer.icons.len(), media }
    }
}
