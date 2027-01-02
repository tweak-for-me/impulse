//! Who stands where: what each part's switch says, the order in each place, and the one part that takes a place whole.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use model::{
    Failure, SourceId,
    extensions::{Slot, qualified},
    market::Part,
};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use super::{Event, Plugins};
use crate::storage::Stored;

/// The places with an order of the user's.
const ORDERED: [Slot; 5] = [Slot::Panel, Slot::Dock, Slot::Status, Slot::Settings, Slot::Tables];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Layout {
    hidden: BTreeSet<String>,
    selected: BTreeMap<Slot, String>,
    /// The ids of each place the user ordered, Impulse's own among them.
    places: BTreeMap<Slot, Vec<String>>,
    /// The parts that showed at least once.
    shown: BTreeSet<String>,
    /// What older builds kept for all places at once; it becomes each one's.
    #[serde(skip_serializing)]
    order: Vec<String>,
}

/// One part in a place, or what Impulse itself has there.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// A part's key, or the UI's own id for Impulse's.
    pub id: String,
    /// `None` for Impulse's own.
    pub part: Option<(SourceId, Part)>,
    /// It shows there: switched on, its plugin running. Impulse's own always does, but where one part takes the place.
    pub on: bool,
}

impl Layout {
    fn upgrade(&mut self) {
        let order = std::mem::take(&mut self.order);
        for slot in ORDERED {
            self.places.entry(slot).or_insert_with(|| order.clone());
        }
    }

    fn chosen(&self, slot: Slot, key: &str) -> bool {
        if slot.replacement() { self.selected.get(&slot).is_some_and(|id| id == key) } else { !self.hidden.contains(key) }
    }

    fn choose(&mut self, slot: Slot, key: String, on: bool) {
        match (slot.replacement(), on) {
            (true, true) => self.selected.extend([(slot, key)]),
            (true, false) => self.selected.retain(|at, id| *at != slot || *id != key),
            (false, true) => self.hidden.retain(|id| *id != key),
            (false, false) => self.hidden.extend([key]),
        }
    }

    /// Those the user ordered first, in that order; the rest stays as it was.
    fn arrange<T>(&self, slot: Slot, rows: &mut [T], key: impl Fn(&T) -> &str) {
        let Some(order) = self.places.get(&place(slot)) else { return };
        let at: HashMap<_, _> = order.iter().enumerate().map(|(at, id)| (id.as_str(), at)).collect();
        rows.sort_by_key(|row| at.get(key(row)).copied().unwrap_or(usize::MAX));
    }
}

/// The slot whose order `slot` shares: a page's results stand among its panels.
fn place(slot: Slot) -> Slot {
    if slot == Slot::Info { Slot::Panel } else { slot }
}

/// Whether the contribution `key` is the plugin's.
fn belongs(key: &str, id: &SourceId) -> bool {
    key.split_once('/').is_some_and(|(owner, _)| owner == id.as_str())
}

impl Plugins {
    /// Read on a worker, never by the UI.
    pub(super) fn load_layout(&self) -> &RwLock<Stored<Layout>> {
        self.layout.get_or_init(|| {
            let mut layout = Stored::<Layout>::load(self.paths.plugin_layout());
            if !layout.order.is_empty() {
                layout.get_mut().upgrade();
            }
            RwLock::new(layout)
        })
    }

    /// Whether the part `id` of `source` may show in `slot`: switched on, or picked where one part takes the place.
    pub fn chosen(&self, source: &SourceId, slot: Slot, id: &str) -> bool {
        self.layout.get().map_or(!slot.replacement(), |layout| layout.read().chosen(slot, &qualified(source, id)))
    }

    /// Switches a part on or off; where one part takes the place, on picks it over the one there (blocking).
    pub fn choose(&self, source: &SourceId, slot: Slot, id: &str, on: bool) -> Result<(), Failure> {
        self.edit_layout(|layout| layout.choose(slot, qualified(source, id), on))
    }

    /// Gives `slot` back to what Impulse has there (blocking).
    pub fn choose_own(&self, slot: Slot) -> Result<(), Failure> {
        self.edit_layout(|layout| layout.selected.retain(|at, _| *at != slot))
    }

    /// Every part of the installed plugins that are on in `slot`, and `own`, the UI's ids of what Impulse has there, in the
    /// order they show. Nothing is read: it is made from the last overview.
    pub fn place(&self, slot: Slot, own: &[&str]) -> Vec<Placed> {
        let live: BTreeSet<_> = self.active().iter().map(|active| active.id.as_str().to_owned()).collect();
        let mut rows: Vec<_> = own.iter().map(|id| Placed { id: (*id).to_owned(), part: None, on: true }).collect();
        for row in self.overview().iter().flat_map(|overview| &overview.plugins).filter(|row| row.plugin.enabled) {
            let source = &row.plugin.id;
            let here = |part: &&Part| part.place.slot().is_some_and(|at| place(at) == place(slot));
            rows.extend(row.plugin.parts.iter().filter(here).map(|part| Placed {
                id: qualified(source, &part.id),
                on: live.contains(source.as_str()) && self.chosen(source, slot, &part.id),
                part: Some((source.clone(), part.clone())),
            }));
        }
        if slot.replacement() && rows.iter().any(|row| row.part.is_some() && row.on) {
            rows.iter_mut().filter(|row| row.part.is_none()).for_each(|row| row.on = false);
        }
        self.arrange(slot, &mut rows, |row| &row.id);
        rows
    }

    /// Keeps `ids`, all that [`Self::place`] gave, as the order of `slot` (blocking).
    pub fn reorder(&self, slot: Slot, mut ids: Vec<String>) -> Result<(), Failure> {
        self.edit_layout(|layout| {
            let order = layout.places.entry(place(slot)).or_default();
            // A plugin that is off now comes back where it was among the rest.
            let gone: Vec<_> = order.iter().filter(|id| !ids.contains(id)).cloned().collect();
            ids.extend(gone);
            *order = ids;
        })
    }

    /// Sorts a host's own rows as the user ordered them; those never moved keep the host's order after them.
    pub fn arrange<T>(&self, slot: Slot, rows: &mut [T], key: impl Fn(&T) -> &str) {
        if let Some(layout) = self.layout.get() {
            layout.read().arrange(slot, rows, key);
        }
    }

    /// Remembers that the part `id` showed (blocking the first time): until then the app offers to show where it is.
    pub fn note_shown(&self, source: &SourceId, id: &str) {
        let key = qualified(source, id);
        if self.load_layout().read().shown.contains(&key) {
            return;
        }
        let _order = self.order.lock();
        if let Err(e) = self.save_layout(|layout| layout.shown.extend([key])) {
            log::warn!("plugins: a part shown not kept: {e}");
        }
    }

    pub fn was_shown(&self, source: &SourceId, id: &str) -> bool {
        self.layout.get().is_some_and(|layout| layout.read().shown.contains(&qualified(source, id)))
    }

    /// Installed again, it replaces nothing before the user says so, and its parts are new to them.
    pub(super) fn vacate(&self, id: &SourceId) {
        let kept = |layout: &Layout| layout.selected.values().chain(&layout.shown).any(|key| belongs(key, id));
        let held = kept(&self.load_layout().read());
        let clear = |layout: &mut Layout| {
            layout.selected.retain(|_, key| !belongs(key, id));
            layout.shown.retain(|key| !belongs(key, id));
        };
        if held && let Err(e) = self.save_layout(clear) {
            log::warn!("{}: its place not cleared: {e}", id.as_str());
        }
    }

    fn edit_layout(&self, edit: impl FnOnce(&mut Layout)) -> Result<(), Failure> {
        let _order = self.order.lock();
        self.save_layout(edit)?;
        self.tell(Event::Active);
        Ok(())
    }

    /// Under `order`: each writes the whole layout.
    fn save_layout(&self, edit: impl FnOnce(&mut Layout)) -> Result<(), Failure> {
        let layout = self.load_layout();
        let mut next = layout.read().clone();
        next.try_edit(edit)?;
        *layout.write() = next;
        Ok(())
    }
}
