//! Effective places before a screen's search, filters, selection or comparison.

use std::rc::Rc;

use model::Map;

use super::{PinRef, Place, listing::Haystacks, state::Saved};

/// Keep one snapshot per content change, shared by all readers.
#[derive(Clone)]
pub struct Content {
    map: Rc<Map>,
    saved: Rc<Saved>,
    haystacks: Rc<Haystacks>,
}

impl Content {
    /// `haystacks`: the search index of this copy of `map`, which its other readers share.
    pub fn new(map: Rc<Map>, saved: Rc<Saved>, haystacks: Rc<Haystacks>) -> Self {
        Self { map, saved: saved.effective(), haystacks }
    }

    pub fn map(&self) -> &Rc<Map> {
        &self.map
    }

    pub fn saved(&self) -> &Rc<Saved> {
        &self.saved
    }

    /// Made at the first search, whoever makes it, and never again for this copy.
    pub(crate) fn haystacks(&self) -> &Rc<Haystacks> {
        &self.haystacks
    }

    pub(crate) fn pins(&self) -> impl Iterator<Item = (Place, PinRef<'_>)> {
        let source = self.map.pins.iter().enumerate().filter(|(_, pin)| !self.saved.hides(&pin.id));
        let source = source.map(|(i, pin)| (Place::Map(i), PinRef::Map(pin)));
        source.chain(self.saved.pins().map(|pin| (Place::Mine(pin.id.clone()), PinRef::Mine(pin))))
    }

    pub(crate) fn resolve(&self, place: &Place) -> Option<PinRef<'_>> {
        let pin = place.resolve(&self.map, &self.saved)?;
        if matches!(pin, PinRef::Map(pin) if self.saved.hides(&pin.id)) {
            return None;
        }
        Some(pin)
    }
}
