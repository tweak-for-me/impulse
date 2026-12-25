//! RESTORE: My map put back as one of its own exports holds it.

use anyhow::Result;
use model::Map;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::map::state::{
    Pack, PackFile, Saved,
    records::{Record, ids_on, stamp, tombstone},
};

impl Saved {
    /// My map as `offer`, one of its own exports, holds it: its categories, groups, pins and hidden pins, the rest
    /// deleted; My icons and views only added back, as an export leaves out icons not worn and views unless asked.
    /// Found only added, when `progress`.
    pub fn restore(&mut self, map: &Map, offer: &PackFile, progress: bool) -> Result<()> {
        let Pack { layer, hidden, views, .. } = Pack::parse(&offer.json)?;
        self.add_views(views);
        let own: HashSet<String> = layer.pins.iter().map(|pin| pin.id.to_string()).collect();
        let mine = self.mine.get_mut();
        mine.slots.take();
        retire(&mut mine.categories, &layer.categories);
        retire(&mut mine.groups, &layer.groups);
        retire(&mut mine.pins, &layer.pins);
        put(&mut mine.categories, layer.categories, |_, _| {});
        put(&mut mine.groups, layer.groups, |_, _| {});
        put(&mut mine.icons, layer.icons, |_, _| {});
        // A file has no account ids: a later import must still find the pin.
        put(&mut mine.pins, layer.pins, |kept, pin| pin.account.clone_from(&kept.account));
        let shown: Vec<String> = ids_on(&self.progress.hidden).filter(|id| !hidden.contains(*id)).cloned().collect();
        for id in &shown {
            self.set_hidden(id, false);
        }
        for id in &hidden {
            self.set_hidden(id, true);
        }
        if let Some(found) = offer.found.as_ref().filter(|_| progress) {
            self.add_found(map, found, |id| own.contains(id).then(|| id.to_owned()));
        }
        Ok(())
    }
}

/// What `file` lacks of `kept`, deleted.
pub(in crate::map::state) fn retire<T: Record>(kept: &mut [T], file: &[T]) {
    let wanted: HashSet<&str> = file.iter().map(Record::id).collect();
    kept.iter_mut().filter(|record| !record.deleted() && !wanted.contains(record.id())).for_each(tombstone);
}

/// `file`'s records as it holds them, stamped past what they replace; one unchanged since keeps its stamp. `keep`
/// takes from the record replaced what a file leaves out.
fn put<T: Record>(kept: &mut Vec<T>, file: Vec<T>, keep: impl Fn(&T, &mut T)) {
    let at: HashMap<String, usize> = kept.iter().enumerate().map(|(at, record)| (record.id().to_owned(), at)).collect();
    for mut record in file {
        match at.get(record.id()) {
            Some(&at) if !kept[at].deleted() && kept[at].updated() == record.updated() => {}
            Some(&at) => {
                keep(&kept[at], &mut record);
                record.mark(stamp(kept[at].updated().max(record.updated())), false);
                kept[at] = record;
            }
            None => {
                record.mark(stamp(record.updated()), false);
                kept.push(record);
            }
        }
    }
}
