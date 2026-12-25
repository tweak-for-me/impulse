//! My map as a pack to share, or to put it back as it was.

use model::Ref;
use rustc_hash::FxHashSet as HashSet;

use super::{FORMAT, Pack, PackCounts, PackFound, PackInfo, Wire};
use crate::{
    map::state::{
        IconRef, Preset, Saved, SavedView, UserPin,
        records::{ids_on, live},
    },
    storage,
};

/// What an export shares besides My map.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackShare {
    pub progress: bool,
    pub views: bool,
}

/// My map as a pack, ready to be written.
pub struct Export {
    pub about: PackInfo,
    pub counts: PackCounts,
    pub(crate) json: Vec<u8>,
    pub(crate) found: Option<Vec<u8>>,
    pub(crate) media: Vec<String>,
}

impl Saved {
    /// My map as last exported.
    pub fn exported(&self) -> Option<&PackInfo> {
        self.mine.pack.as_ref()
    }

    /// My map as a pack of `about`'s words, of `map` named `title`: the id of its last export, else a new one, one
    /// revision on; its progress too when `progress`, the user's views when `views`. A look at it: `reserve` takes the
    /// revision.
    pub fn export(&self, map: &Ref, title: &str, about: PackInfo, PackShare { progress, views }: PackShare) -> Export {
        let last = self.exported();
        let id = last.map_or_else(storage::random_hex::<16>, |last| last.id.clone());
        let about = PackInfo { id, revision: last.map_or(1, |last| last.revision + 1), ..about };
        let groups = live(&self.mine.groups);
        let worn = groups.clone().filter_map(|group| group.icon.as_ref()).chain(self.my_pins().filter_map(|pin| pin.icon.as_ref()));
        let worn: HashSet<&str> = worn.filter_map(|icon| if let IconRef::Own(id) = icon { Some(&**id) } else { None }).collect();
        let layer = Preset {
            categories: live(&self.mine.categories).cloned().collect(),
            groups: groups.cloned().collect(),
            icons: self.my_icons().filter(|icon| worn.contains(&*icon.id)).cloned().collect(),
            pins: self.my_pins().cloned().map(|pin| UserPin { account: None, ..pin }).collect(),
            ..Preset::default()
        };
        let hidden = ids_on(&self.progress.hidden).cloned().collect();
        let views = if views { self.views().iter().map(SavedView::shared).collect() } else { Vec::new() };
        let pack = Pack { about, map: map.to_string(), title: title.to_owned(), layer, hidden, views, ..Pack::default() };
        let found = progress.then(|| {
            let mine: HashSet<&str> = self.my_pins().map(|pin| &*pin.id).collect();
            let pins = ids_on(&self.progress.mine).filter(|id| mine.contains(id.as_str())).cloned().collect();
            PackFound { map: ids_on(&self.progress.found).cloned().collect(), pins }
        });
        let json = serde_json::to_vec(&Wire { format: FORMAT, pack: &pack }).expect("a pack is JSON");
        let found = found.map(|found| serde_json::to_vec(&found).expect("found pins are JSON"));
        let media = pack.media().into_iter().map(|(name, _)| name.to_owned()).collect();
        Export { counts: pack.counts(), about: pack.about, json, found, media }
    }

    /// `export`, whose revision is taken, written or not: two exports never share one.
    pub fn reserve(&mut self, map: &Ref, title: &str, about: PackInfo, share: PackShare) -> Export {
        let export = self.export(map, title, about, share);
        self.mine.get_mut().pack = Some(export.about.clone());
        export
    }
}
