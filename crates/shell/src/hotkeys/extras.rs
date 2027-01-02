use std::{collections::HashMap, sync::Arc};

use client::bindings::Target;
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{Context, EventEmitter, SharedString};
use model::{Key, Trigger};

use super::{Hotkeys, key_text};
use crate::input::Bound;

/// A press-only app shortcut. Only its qualified id is kept between generations.
pub struct ExtraKey {
    pub id: String,
    pub label: SharedString,
    pub generation: u64,
}

pub struct ExtraPressed {
    pub id: String,
    pub generation: u64,
}

impl EventEmitter<ExtraPressed> for Hotkeys {}

pub(super) struct Row {
    pub label: SharedString,
    pub text: SharedString,
    generation: u64,
}

impl Hotkeys {
    /// Replaces the active rows in display order, without editing the user's bindings.
    pub fn set_extras(&mut self, rows: Vec<ExtraKey>, cx: &mut Context<Self>) {
        if rows.len() == self.extras.len()
            && rows.iter().zip(self.store.extras()).all(|(row, id)| {
                let old = &self.extras[id];
                row.id == id.as_ref() && row.generation == old.generation && row.label == old.label
            })
        {
            return;
        }
        let mut ids = Vec::with_capacity(rows.len());
        let mut extras = HashMap::with_capacity(rows.len());
        for ExtraKey { id, label, generation } in rows {
            let id: Arc<str> = id.into();
            extras.insert(id.clone(), Row { label, generation, text: SharedString::default() });
            ids.push(id);
        }
        if let Some(Target::Extra(id)) = self.active_cap()
            && extras.get(id).is_none_or(|row| row.generation != self.extras[id].generation)
        {
            self.cancel(cx);
        }
        self.extras = extras;
        self.store.set_extras(ids);
        self.bind_extras(cx);
        self.relate(cx);
    }

    pub(super) fn available(&self, target: &Target) -> bool {
        !matches!(target, Target::Extra(id) if !self.extras.contains_key(id))
    }

    pub(super) fn bind_extras(&mut self, cx: &mut Context<Self>) {
        if self.extras.is_empty() && self.extra_presses.is_none() {
            return;
        }
        let (send, mut pressed) = mpsc::unbounded();
        let mut bound = Vec::new();
        for id in self.store.extras() {
            let row = self.extras.get_mut(id).expect("registered shortcut");
            let key = self.store.extra(id);
            row.text = key_text(key);
            let Some(key) = key else { continue };
            bound.push(shortcut(key, id.clone(), row.generation, send.clone()));
        }
        // Replacing this receiver discards queued presses of the old bindings, never a native release.
        self.extra_presses = (!bound.is_empty()).then(|| {
            cx.spawn(async move |hotkeys, cx| {
                while let Some((id, generation)) = pressed.next().await {
                    let sent = hotkeys.update(cx, |hotkeys, cx| {
                        if hotkeys.input.read(cx).app_keys_enabled()
                            && hotkeys.extras.get(&id).is_some_and(|row| row.generation == generation)
                        {
                            cx.emit(ExtraPressed { id: id.to_string(), generation });
                        }
                    });
                    if sent.is_err() {
                        break;
                    }
                }
            })
        });
        self.input.update(cx, |input, cx| input.bind_extras(bound, cx));
    }
}

fn shortcut(key: Key, id: Arc<str>, generation: u64, send: mpsc::UnboundedSender<(Arc<str>, u64)>) -> Bound {
    let press = Arc::new(move || {
        let _ = send.unbounded_send((id.clone(), generation));
    });
    Bound::hud(Trigger::of(key), press, None)
}

#[cfg(test)]
mod tests {
    use model::Chord;

    use super::*;
    use crate::input::Scope;

    #[test]
    fn a_press_carries_the_generation_that_bound_it() {
        let (send, mut pressed) = mpsc::unbounded();
        let key = Key::from_chord(Chord::from_vks(&[0x11, 0x58, 5]).unwrap()).unwrap();
        let id: Arc<str> = "plugin-a/open".into();
        let old = shortcut(key, id.clone(), 1, send.clone());
        let new = shortcut(key, id.clone(), 2, send);
        assert!(old.scope == Scope::Hud && old.release.is_none());
        assert_eq!(old.trigger, Trigger::of(key));
        (old.action)();
        (new.action)();
        assert_eq!(pressed.try_recv().unwrap(), (id.clone(), 1));
        assert_eq!(pressed.try_recv().unwrap(), (id, 2));
        assert!(pressed.try_recv().is_err());
    }
}
